import type { Terminal } from "@xterm/xterm";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { showPictures } from "../terminal/pictures";
import { openTerminal } from "./openTerminal";

/** 開頭是 PNG 檔頭與寬高的圖片；內容不重要，解碼由替身做。 */
const png = (width: number, height: number, extra = 0) => {
  const bytes = new Uint8Array(24 + extra);
  bytes.set([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52]);
  new DataView(bytes.buffer).setUint32(16, width);
  new DataView(bytes.buffer).setUint32(20, height);
  let text = "";
  for (const byte of bytes) text += String.fromCharCode(byte);
  return btoa(text);
};
const command = (keys: string, data = "") => `\x1b_G${keys}${data && `;${data}`}\x1b\\`;
/** 協定的對照表前幾個：第 0、1、2… 列或欄。 */
const MARKS = ["\u0305", "\u030d", "\u030e", "\u0310", "\u0312", "\u033d"];
/** 圖片第 `row` 列的 `cols` 格，文字顏色是圖片的編號 0x441176。 */
const marks = (row: number, cols: number) =>
  "\x1b[38;2;68;17;118m" +
  MARKS.slice(0, cols).map((col) => `\u{10eeee}${MARKS[row]}${col}`).join("") +
  "\x1b[39m";
const ID = 0x441176;
const upload = (keys = "", data = png(40, 40)) => command(`a=T,U=1,q=2,f=100,i=${ID},c=4,r=2,p=1${keys}`, data);
/** Claude Code 貼上圖片後畫的外框與縮圖：4 欄 2 列。 */
const FRAME = `╭────╮\r\n│${marks(0, 4)}│\r\n│${marks(1, 4)}│\r\n╰────╯`;

let pen: Record<"clearRect" | "save" | "restore" | "beginPath" | "rect" | "clip" | "drawImage", ReturnType<typeof vi.fn>>;
beforeEach(() => {
  const names = ["clearRect", "save", "restore", "beginPath", "rect", "clip", "drawImage"] as const;
  pen = Object.fromEntries(names.map((name) => [name, vi.fn()])) as typeof pen;
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(pen as never);
  vi.stubGlobal("createImageBitmap", async (blob: Blob) => {
    const view = new DataView(await blob.arrayBuffer());
    return { width: view.getUint32(16), height: view.getUint32(20), close() {} };
  });
  return () => vi.unstubAllGlobals();
});

function open() {
  const { term } = openTerminal();
  const pictures = showPictures(term);
  let read = pictures.reader();
  const write = (text: string) => new Promise<void>((done) => term.write(text, done));
  return {
    term,
    /** 程式輸出這段內容，每次送 `size` 個位元組。 */
    async print(text: string, size = Infinity) {
      const bytes = new TextEncoder().encode(text);
      for (let at = 0; at < bytes.length; at += size) await write(read(bytes.slice(at, at + size)));
    },
    reconnect: async () => {
      read = pictures.reader();
      await write("\x1bc");
    },
    /** 最後一次畫的圖片：位置與露出來的格子。 */
    async drawn() {
      await new Promise((done) => setTimeout(done, 40));
      const from = Math.max(...pen.clearRect.mock.invocationCallOrder);
      const since = (name: "rect" | "drawImage") =>
        pen[name].mock.calls.filter((_, call) => pen[name].mock.invocationCallOrder[call] > from);
      return { at: since("drawImage").map(([, ...where]) => where), cells: since("rect") };
    },
  };
}
const lines = (term: Terminal, count: number) =>
  Array.from({ length: count }, (_, y) =>
    Array.from({ length: 6 }, (_, x) => term.buffer.active.getLine(y)?.getCell(x)?.getChars()[0] ?? "").join(""),
  );

describe("顯示 agent 畫的縮圖", () => {
  it("圖片畫在記號標出的格子上，外框不被蓋住也不移位", async () => {
    const { term, print, drawn } = open();
    await print(upload() + FRAME);
    expect(lines(term, 4)).toEqual(["╭────╮", "│    │", "│    │", "╰────╯"]);
    // 每格 10×20：4 欄 2 列是 40×40，從第 1 欄第 1 列開始。
    const { at, cells } = await drawn();
    expect(at).toEqual([[10, 20, 40, 40]]);
    expect(cells).toHaveLength(8);
    expect(cells[0]).toEqual([10, 20, 10, 20]);
    expect(cells[7]).toEqual([40, 40, 10, 20]);
    // 文字的畫布不透明，沒有疊在它上面就看不到圖片。
    expect(term.element!.querySelector<HTMLElement>(".xterm-screen > canvas")!.style.zIndex).toBe("1");
  });

  it("維持圖片的比例，放在格子的中間", async () => {
    const { print, drawn } = open();
    await print(upload("", png(80, 40)) + FRAME);
    expect((await drawn()).at).toEqual([[10, 30, 40, 20]]);
  });

  it("不管輸出切在哪裡，結果都相同", async () => {
    for (const size of [1, 2, 3, 5, 7]) {
      const { term, print, drawn } = open();
      await print(`中文${upload()}\r\n${FRAME}`, size);
      expect(term.buffer.active.getLine(0)?.translateToString(true)).toBe("中文");
      expect(term.buffer.active.getLine(2)?.translateToString(true)).toMatch(/^│ .*│$/u);
      expect((await drawn()).at).toEqual([[10, 40, 40, 40]]);
    }
  });

  it("分成好幾段送的圖片接起來才解碼", async () => {
    const { print, drawn } = open();
    const data = png(40, 40, 300);
    await print(upload(",m=1", data.slice(0, 200)) + command("m=1", data.slice(200, 320)) + command("m=0", data.slice(320)));
    await print(FRAME);
    expect((await drawn()).at).toHaveLength(1);
  });

  it("程式改變圖片佔的格數時，照新的大小畫", async () => {
    const { print, drawn } = open();
    await print(upload("", png(40, 20)) + FRAME);
    await print(command(`a=p,U=1,q=2,i=${ID},c=4,r=1,p=1`));
    await print("x");
    expect((await drawn()).at).toContainEqual([10, 20, 40, 20]);
  });

  it("程式刪掉圖片或蓋掉那些格子後，不再畫它", async () => {
    const { print, drawn } = open();
    await print(upload() + FRAME);
    await print("\x1b[2;2H\x1b[K");
    expect((await drawn()).cells).toHaveLength(4);
    await print(command(`a=d,d=I,i=${ID},q=2`));
    await print("x");
    expect((await drawn()).at).toEqual([]);
  });

  it("程式先把圖片收起來再放回去，不重送內容，圖片還在", async () => {
    const { print, drawn } = open();
    await print(upload() + FRAME);
    // 小寫的 i 只是不顯示，內容要留著；格子上的記號沒有改變。
    await print(command(`a=d,d=i,i=${ID},q=2`));
    expect((await drawn()).at).toEqual([]);
    await print(command(`a=p,U=1,q=2,i=${ID},c=4,r=2,p=1`));
    expect((await drawn()).at).toEqual([[10, 20, 40, 40]]);
  });

  it("沒收到圖片時（送出之後才接上），那些格子是空白", async () => {
    const { term, print, drawn } = open();
    await print(FRAME);
    expect(lines(term, 4)[1]).toBe("│    │");
    expect(pen.drawImage).not.toHaveBeenCalled();
    await print(upload()); // 之後才送到也畫得出來
    expect((await drawn()).at).toHaveLength(1);
  });

  it("重新接上後，先前收到的圖片還在", async () => {
    const { print, reconnect, drawn } = open();
    await print(upload() + "\x1b_Ga=T,U=1,f=100;沒收完");
    await reconnect();
    await print(FRAME);
    expect((await drawn()).at).toHaveLength(1);
  });

  it("不收檔案路徑、不是 PNG 的內容與太大的圖片", async () => {
    const refused = [
      upload(",t=f", btoa("/etc/hosts")),
      upload(",t=t", btoa("/tmp/tty-graphics-protocol")),
      upload("", btoa("GIF89a 不是 PNG 的內容".replace(/[^\x20-\x7e]/g, ".").padEnd(40, "."))),
      upload("", "%%%"),
      upload("", png(60_000, 60_000)),
    ];
    const decode = vi.fn();
    vi.stubGlobal("createImageBitmap", decode);
    const { term, print } = open();
    await print(refused.join("") + FRAME);
    expect(decode).not.toHaveBeenCalled();
    expect(lines(term, 4)[1]).toBe("│    │");
  });

  it("一直不結束的圖片不會把記憶體撐大，結束後照常顯示文字", async () => {
    const decode = vi.fn();
    vi.stubGlobal("createImageBitmap", decode);
    const { term, print } = open();
    await print(`\x1b_Ga=T,U=1,f=100,i=${ID},c=4,r=2;`);
    const piece = "A".repeat(1 << 20);
    for (let sent = 0; sent < 40; sent++) await print(piece);
    await print("\x1b\\好了");
    expect(term.buffer.active.getLine(0)?.translateToString(true)).toBe("好了");
    expect(decode).not.toHaveBeenCalled();
  });

  it("其他輸出原樣交給終端機", async () => {
    const { term, print } = open();
    await print("\x1b[31m紅\x1b[0m e\u0301 \x1b_Xother\x1b\\。", 1);
    expect(term.buffer.active.getLine(0)?.translateToString(true)).toBe("紅 e\u0301 。");
    expect(term.buffer.active.getLine(0)?.getCell(0)?.getFgColor()).toBe(1);
  });
});
