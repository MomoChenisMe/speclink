// 程式畫在終端機裡的圖片：Kitty 圖片協定裡 Claude Code 用到的部分，xterm.js 6.0.0 不認得它。
//
// 程式先送一張有編號的 PNG（`ESC _ G … ESC \\`），再把 U+10EEEE 寫在要顯示的格子裡：後面接的兩個
// 組合字元是「圖片的第幾列、第幾欄」，文字顏色是圖片的編號。
import type { Terminal } from "@xterm/xterm";

const PLACEHOLDER = "\u{10eeee}";
/** 協定的對照表：第 n 個字代表第 n 列或第 n 欄。後面還有 57 個，那麼大的圖片用不到。 */
const NUMBERS = `
  305 30d 30e 310 312 33d 33e 33f 346 34a 34b 34c 350 351 352 357 35b 363 364 365 366 367 368 369 36a 36b 36c
  36d 36e 36f 483 484 485 486 487 592 593 594 595 597 598 599 59c 59d 59e 59f 5a0 5a1 5a8 5a9 5ab 5ac 5af 5c4
  610 611 612 613 614 615 616 617 657 658 659 65a 65b 65d 65e 6d6 6d7 6d8 6d9 6da 6db 6dc 6df 6e0 6e1 6e2 6e4
  6e7 6e8 6eb 6ec 730 732 733 735 736 73a 73d 73f 740 741 743 745 747 749 74a 7eb 7ec 7ed 7ee 7ef 7f0 7f1 7f3
  816 817 818 819 81b 81c 81d 81e 81f 820 821 822 823 825 826 827 829 82a 82b 82c 82d 951 953 954 f82 f83 f86
  f87 135d 135e 135f 17dd 193a 1a17 1a75 1a76 1a77 1a78 1a79 1a7a 1a7b 1a7c 1b6b 1b6d 1b6e 1b6f 1b70 1b71 1b72
  1b73 1cd0 1cd1 1cd2 1cda 1cdb 1ce0 1dc0 1dc1 1dc3 1dc4 1dc5 1dc6 1dc7 1dc8 1dc9 1dcb 1dcc 1dd1 1dd2 1dd3
  1dd4 1dd5 1dd6 1dd7 1dd8 1dd9 1dda 1ddb 1ddc 1ddd 1dde 1ddf 1de0 1de1 1de2 1de3 1de4 1de5 1de6 1dfe 20d0
  20d1 20d4 20d5 20d6 20d7 20db 20dc 20e1 20e7 20e9 20f0 2cef 2cf0 2cf1 2de0 2de1 2de2 2de3 2de4 2de5 2de6
  2de7 2de8 2de9 2dea 2deb 2dec 2ded 2dee 2def 2df0 2df1 2df2 2df3 2df4 2df5 2df6 2df7 2df8 2df9 2dfa
`
  .trim()
  .split(/\s+/)
  .map((code) => String.fromCodePoint(parseInt(code, 16)));
const NUMBER = `[${NUMBERS.join("")}]`;
const PLACEHOLDERS = new RegExp(`${PLACEHOLDER}(${NUMBER}?)(${NUMBER}?)${NUMBER}?`, "gu");
/** 可能是圖片指令或記號的開頭，要等後面的內容才知道。 */
const UNFINISHED = new RegExp(`(?:\x1b_?|${PLACEHOLDER}${NUMBER}?)$`, "u");

/**
 * 終端機的格子裡改放空白，後面接兩個看不見的字元（U+E0100 起的 240 個）記下列與欄。
 * 直接放 U+10EEEE 的話，沒有字型有它，會畫出一排方框。
 */
const HIDDEN = 0xe0100;

/** 一張圖片的內容（base64）上限。 */
const MAX_DATA = 16 << 20;
/** 所有圖片的像素上限，超過時先丟最舊的。 */
const MAX_PIXELS = 32 << 20;

interface Picture {
  cols: number;
  rows: number;
  pixels: number;
  hidden?: boolean;
  bitmap?: ImageBitmap;
}

export interface Pictures {
  /** 每次接上終端機時要一個：輸入程式的輸出，回傳要交給 xterm.js 的內容。圖片留著給之後的連線用。 */
  reader: () => (bytes: Uint8Array) => string;
  dispose: () => void;
}

export function showPictures(term: Terminal): Pictures {
  const pictures = new Map<number, Picture>();
  const screen = term.element!.querySelector<HTMLElement>(".xterm-screen")!;
  const canvas = document.createElement("canvas");
  // 疊在文字的畫布上面；那張畫布不透明，而且可能比較晚才加進來。
  canvas.style.cssText = "position: absolute; inset: 0; z-index: 1; width: 100%; height: 100%; pointer-events: none";
  screen.append(canvas);

  const remove = (id: number) => {
    pictures.get(id)?.bitmap?.close();
    pictures.delete(id);
  };

  const add = (id: number, cols: number, rows: number, data: string) => {
    const bytes = decodePng(data);
    if (!bytes) return;
    const size = new DataView(bytes.buffer);
    const pixels = size.getUint32(16) * size.getUint32(20);
    if (pixels > MAX_PIXELS) return;
    remove(id);
    const picture: Picture = { cols, rows, pixels };
    pictures.set(id, picture);
    let total = 0;
    for (const one of pictures.values()) total += one.pixels;
    for (const [oldest, one] of pictures) {
      if (total <= MAX_PIXELS) break;
      total -= one.pixels;
      remove(oldest);
    }
    createImageBitmap(new Blob([bytes], { type: "image/png" })).then(
      (bitmap) => {
        if (pictures.get(id) !== picture) return bitmap.close();
        picture.bitmap = bitmap;
        draw();
      },
      () => {}, // 內容壞掉的圖片維持空白
    );
  };

  const draw = () => {
    const pen = canvas.getContext("2d");
    if (!pen) return;
    const [width, height] = [screen.clientWidth, screen.clientHeight].map((side) =>
      Math.round(side * window.devicePixelRatio),
    );
    if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height });
    pen.clearRect(0, 0, width, height);
    if (pictures.size === 0) return;

    const left = (col: number) => Math.round((col * width) / term.cols);
    const top = (row: number) => Math.round((row * height) / term.rows);
    // 同一張圖片、同一個起點的格子一起畫，格子之間才沒有縫。
    const places = new Map<string, { picture: Picture; x: number; y: number; cells: [number, number][] }>();
    const buffer = term.buffer.active;
    for (let y = 0; y < term.rows; y++) {
      const line = buffer.getLine(buffer.viewportY + y);
      for (let x = 0; line && x < term.cols; x++) {
        const cell = line.getCell(x);
        const [row, col] = Array.from(cell?.getChars().slice(1) ?? "", (char) => char.codePointAt(0)! - HIDDEN);
        if (!cell || !(row >= 0) || !(col >= 0)) continue;
        const id = cell.getFgColor();
        const picture = pictures.get(id);
        if (!picture?.bitmap || picture.hidden) continue;
        const key = [id, x - col, y - row].join();
        const place = places.get(key) ?? { picture, x: x - col, y: y - row, cells: [] };
        place.cells.push([x, y]);
        places.set(key, place);
      }
    }
    for (const { picture, x, y, cells } of places.values()) {
      const bitmap = picture.bitmap!;
      const [boxWidth, boxHeight] = [left(x + picture.cols) - left(x), top(y + picture.rows) - top(y)];
      const scale = Math.min(boxWidth / bitmap.width, boxHeight / bitmap.height);
      const [w, h] = [bitmap.width * scale, bitmap.height * scale];
      pen.save();
      pen.beginPath();
      for (const [col, row] of cells) {
        pen.rect(left(col), top(row), left(col + 1) - left(col), top(row + 1) - top(row));
      }
      pen.clip();
      pen.drawImage(bitmap, left(x) + (boxWidth - w) / 2, top(y) + (boxHeight - h) / 2, w, h);
      pen.restore();
    }
  };
  const rendering = term.onRender(draw);

  const reader = () => {
    const decoder = new TextDecoder("utf-8", { ignoreBOM: true });
    let held = "";
    /** 正在收的圖片指令；null 是一般的輸出。 */
    let command: string | null = null;
    /** 分段送的圖片：第一段的設定與到目前為止的內容。 */
    let upload: { keys: Map<string, string>; data: string } | null = null;

    const run = (body: string) => {
      const [header, data = ""] = body.split(";");
      const keys = new Map(header.split(",").map((pair) => pair.split("=") as [string, string]));
      const id = Number(keys.get("i"));
      const picture = pictures.get(id);
      if (keys.get("a") === "d") {
        // 大寫連內容一起刪；小寫只是收起來，程式重排畫面時會這樣做，再用 a=p 放回來，不重送內容。
        if (keys.get("d") === "I") remove(id);
        if (keys.get("d") === "i" && picture) picture.hidden = true;
        return draw();
      }
      if (keys.get("a") === "p") {
        const [cols, rows] = [Number(keys.get("c")), Number(keys.get("r"))];
        if (picture && cols > 0 && rows > 0) Object.assign(picture, { cols, rows, hidden: false });
        return draw();
      }
      if (keys.has("a")) upload = { keys, data: "" };
      if (!upload) return;
      upload.data += data;
      if (upload.data.length > MAX_DATA) upload = null;
      if (!upload || keys.get("m") === "1") return;
      const done = upload;
      upload = null;
      const first = (key: string) => done.keys.get(key);
      // 只收直接送來的 PNG。輸出不可信，不照它給的路徑去讀檔案。
      if (first("a") !== "T" || first("U") !== "1" || first("f") !== "100" || (first("t") ?? "d") !== "d") return;
      const [target, cols, rows] = ["i", "c", "r"].map((key) => Number(first(key)));
      if (target > 0 && cols > 0 && rows > 0) add(target, cols, rows, done.data);
    };

    return (bytes: Uint8Array) => {
      let text = held + decoder.decode(bytes, { stream: true });
      let out = "";
      held = "";
      while (text) {
        if (command === null) {
          const start = text.indexOf("\x1b_G");
          if (start < 0) {
            held = UNFINISHED.exec(text.slice(-4))?.[0] ?? "";
            out += text.slice(0, text.length - held.length);
            break;
          }
          out += text.slice(0, start);
          text = text.slice(start + 3);
          command = "";
          continue;
        }
        const end = text.indexOf("\x1b");
        command += end < 0 ? text : text.slice(0, end);
        // 太長的不留內容，但要繼續讀到它結束。
        if (command.length > MAX_DATA) command = "a=";
        if (end < 0) break;
        if (end === text.length - 1) {
          held = "\x1b";
          break;
        }
        if (text[end + 1] === "\\") run(command);
        command = null;
        text = text.slice(text[end + 1] === "\\" ? end + 2 : end);
      }
      return out.replace(PLACEHOLDERS, (_, row: string, col: string) => {
        const place = [row, col].map((number) => NUMBERS.indexOf(number));
        return place.includes(-1) ? " " : ` ${String.fromCodePoint(...place.map((number) => HIDDEN + number))}`;
      });
    };
  };

  return {
    reader,
    dispose: () => {
      rendering.dispose();
      canvas.remove();
      for (const id of [...pictures.keys()]) remove(id);
    },
  };
}

/** 內容是 PNG 時回傳位元組。先看檔頭，才不會為了一張聲稱很大的圖片配置記憶體。 */
function decodePng(data: string): Uint8Array<ArrayBuffer> | null {
  let text: string;
  try {
    text = atob(data);
  } catch {
    return null;
  }
  if (text.length < 24 || !text.startsWith("\x89PNG\r\n\x1a\n")) return null;
  return Uint8Array.from(text, (char) => char.charCodeAt(0));
}
