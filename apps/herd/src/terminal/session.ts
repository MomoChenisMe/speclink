// 一個終端機畫面：xterm.js，加上和核心之間的連線。不含 React，畫面元件是 TerminalView。
import { FitAddon } from "@xterm/addon-fit";
import { WebLinksAddon } from "@xterm/addon-web-links";
import { WebglAddon } from "@xterm/addon-webgl";
import { Terminal } from "@xterm/xterm";

import { herd } from "../herdState";
import { fixIme } from "./ime";
import { commandHeld, takeKeys } from "./keys";
import { currentScheme, onSchemeChange, PALETTE } from "./palette";
import { showPictures } from "./pictures";
import { openStream, type Display, type Stream } from "./stream";
import { pixelMouse, takeWheel } from "./wheel";

const FONT_SIZE = 14;
// 字型沒有的符號，用電腦上已安裝的字型補；提示字元的圖示通常在後面兩套裡。
const FONT_FAMILY = '"JetBrains Mono", "Symbols Nerd Font Mono", "MesloLGS NF", ui-monospace, "SF Mono", Menlo, "PingFang TC", monospace';
const FONT_WAIT_MS = 1500;
const RETRY_MS = 2000;
/** 和核心存圖片的上限相同。 */
const MAX_IMAGE = 8 * 1024 * 1024;

/** `reconnecting` 是連線中斷、正在重試；`failed` 附原因。 */
export type Phase = { kind: "live" } | { kind: "reconnecting" } | { kind: "failed"; message: string };

export interface SessionEvents {
  onPhase: (phase: Phase) => void;
  /** 某個動作沒有成功，附原因；不影響打字。 */
  onProblem: (reason: string) => void;
  /** 裡面的程式結束了。 */
  onEnded: () => void;
}

export interface Session {
  /** `shown` 是主區正在顯示它；`active` 是正在顯示，而且使用者正在操作這個視窗。 */
  update: (shown: boolean, active: boolean) => void;
  focus: () => void;
  dispose: () => void;
}

let fontReady: Promise<unknown> | undefined;

/** xterm.js 只在打開時量一次字寬，所以字型要先載入；太久就用替代的字型。 */
function loadFont(): Promise<unknown> {
  const load = (weight: number) => document.fonts.load(`${weight} ${FONT_SIZE}px "JetBrains Mono"`);
  fontReady ??= Promise.race([
    Promise.all([400, 500, 700].map(load)).catch(() => {}),
    new Promise((done) => setTimeout(done, FONT_WAIT_MS)),
  ]);
  return fontReady;
}

/** 用顯示卡繪製；拿不到或中途失去時，xterm.js 會改用一般繪製，內容不變。 */
function drawWithGpu(term: Terminal, onCellChange: () => void): void {
  try {
    const gpu = new WebglAddon();
    gpu.onContextLoss(() => {
      gpu.dispose();
      term.options.letterSpacing = 0;
      onCellChange();
    });
    term.loadAddon(gpu);
    // 它把字寬捨去成整數像素，字會擠在一起；捨去超過一半時補回一個像素。
    const pen = document.createElement("canvas").getContext("2d");
    if (pen) {
      pen.font = `500 ${FONT_SIZE}px ${FONT_FAMILY}`;
      const width = pen.measureText("W").width * window.devicePixelRatio;
      term.options.letterSpacing = Math.round(width) - Math.floor(width);
    }
  } catch {
    // 沒有 WebGL2。
  }
}

/** 貼上的文字只留換行與定位字元。留著控制字元的話，貼上的內容可以自己結束貼上，再當成按鍵執行。 */
const withoutControls = (text: string) => text.replace(/[\x00-\x08\x0b\x0c\x0e-\x1f\x7f-\x9f]/g, "");

/** 在 `host` 裡打開終端機。第一次顯示時才接上。 */
export function startSession(host: HTMLElement, address: string, inputLabel: string, events: SessionEvents): Session {
  let gone = false;
  let shown = false;
  let active = false;
  let view: { update: () => void; focus: () => void; dispose: () => void } | undefined;

  const open = () => {
    const term = new Terminal({
      allowProposedApi: true,
      cursorBlink: true,
      fontFamily: FONT_FAMILY,
      fontSize: FONT_SIZE,
      fontWeight: 500,
      fontWeightBold: 700,
      lineHeight: 1,
      linkHandler: { activate: openLink },
      // Option 當成 Alt。
      macOptionIsMeta: true,
      scrollback: 5000,
      theme: PALETTE[currentScheme()],
    });
    const fitting = new FitAddon();
    term.loadAddon(fitting);
    term.loadAddon(new WebLinksAddon(openLink));
    term.open(host);
    term.textarea?.setAttribute("aria-label", inputLabel);
    takeKeys(term);
    takeWheel(term);
    const mouse = pixelMouse(term);
    const stopIme = fixIme(term, host);
    const pictures = showPictures(term);
    drawWithGpu(term, () => {
      refit();
      tellDisplay();
    });

    let stream: Stream;
    let phase: Phase = { kind: "live" };
    let retry: ReturnType<typeof setTimeout> | undefined;
    /** 上一次告訴核心的顏色與格子大小。 */
    let told: Display;
    /** xterm.js 正在處理程式的輸出，這時送出的是它自動產生的回覆。 */
    let parsing = false;

    const enter = (next: Phase) => {
      if (next.kind !== phase.kind) events.onPhase(next);
      phase = next;
    };

    const display = (): Display => {
      const { background: bg, foreground: fg, cursor } = PALETTE[currentScheme()];
      const screen = host.querySelector(".xterm-screen");
      const cell = (size = 0, count: number) => Math.max(1, Math.round((size * window.devicePixelRatio) / count));
      return { bg, fg, cursor, cell: [cell(screen?.clientWidth, term.cols), cell(screen?.clientHeight, term.rows)] };
    };
    const tellDisplay = () => {
      told = display();
      stream.facts(told);
    };

    const fit = () => {
      const size = fitting.proposeDimensions();
      if (size) term.resize(size.cols, size.rows);
    };

    /** 主區或字的大小改變後，重新填滿。 */
    const refit = () => {
      // 沒顯示時量到的是 0；在背景時大小由使用者正在操作的視窗決定。
      if (!active) return;
      const { cols, rows } = term;
      fit();
      if (term.cols !== cols || term.rows !== rows) stream.resize(term.cols, term.rows);
    };

    const connect = () => {
      let first = true;
      told = display();
      const { cols, rows } = term;
      const read = pictures.reader();
      const mine = openStream(
        { address, cols, rows, display: told, active },
        (bytes) => {
          if (first) begin();
          // 夾在前後的兩個回呼之間，就是 xterm.js 處理這一段的時候。
          term.write("", () => (parsing = true));
          term.write(read(bytes), () => {
            parsing = false;
            mine.ack(bytes.length);
          });
        },
        (event) => {
          if (event.kind === "size") {
            if (first) begin();
            // 大小由這裡決定時已經是對的；別人決定時照它的大小顯示，等前面的輸出畫完再改。
            if (!event.leads) term.write("", () => !gone && term.resize(event.cols, event.rows));
            return;
          }
          mine.close();
          if (event.kind === "stale") {
            connect();
          } else if (event.reason === "ended") {
            events.onEnded();
          } else if (event.reason === "lost") {
            enter({ kind: "reconnecting" });
            retry = setTimeout(connect, RETRY_MS);
          } else {
            enter({ kind: "failed", message: event.message });
          }
        },
      );
      const begin = () => {
        first = false;
        // 重新接上時核心會重畫整個畫面，先清空。寫成輸出，才會排在還沒畫完的內容後面。
        term.write("\x1bc");
        enter({ kind: "live" });
      };
      stream = mine;
    };

    // 中斷期間打的字不送，接回後才不會突然出現。
    const send = (bytes: Uint8Array) => {
      if (phase.kind === "live") stream.input(bytes);
    };
    term.onData((text) => {
      // 核心知道哪個視窗取得焦點，由它告訴程式。
      if (text === "\x1b[I" || text === "\x1b[O") return;
      if (parsing && text.startsWith("\x1b")) stream.reply(new TextEncoder().encode(text));
      else send(new TextEncoder().encode(mouse.place(text, told.cell)));
    });
    term.onBinary((text) => send(Uint8Array.from(text, (char) => char.charCodeAt(0))));

    const paste = (text: string) => term.paste(withoutControls(text));
    const pasteImage = async (image: File) => {
      if (phase.kind !== "live") return;
      try {
        if (image.size > MAX_IMAGE) throw "error.imageTooLarge";
        const path = await herd.putImage(address, new Uint8Array(await image.arrayBuffer()));
        if (!gone) paste(path);
      } catch (reason) {
        events.onProblem(String(reason));
      }
    };
    const onPaste = (event: ClipboardEvent) => {
      event.preventDefault();
      event.stopPropagation();
      const text = event.clipboardData?.getData("text/plain");
      if (text) return paste(text);
      const images = Array.from(event.clipboardData?.items ?? []).filter(({ type }) => type.startsWith("image/"));
      const image = images[0]?.getAsFile();
      if (image) void pasteImage(image);
    };
    host.addEventListener("paste", onPaste, true);

    let frame = 0;
    const resized = new ResizeObserver(() => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(refit);
    });
    resized.observe(host);

    const stopScheme = onSchemeChange(() => {
      const theme = PALETTE[currentScheme()];
      if (theme.background === told.bg) return;
      term.options.theme = theme;
      tellDisplay();
    });

    if (active) fit();
    connect();

    let wasShown = false;
    let wasActive = active;
    const update = () => {
      if (active !== wasActive) {
        wasActive = active;
        if (active) {
          fit();
          stream.resize(term.cols, term.rows);
        }
        stream.focus(active);
      }
      if (shown && !wasShown) {
        if (phase.kind === "failed") connect();
        term.refresh(0, term.rows - 1);
        term.focus();
      }
      wasShown = shown;
    };
    update();

    view = {
      update,
      focus: () => term.focus(),
      dispose: () => {
        clearTimeout(retry);
        cancelAnimationFrame(frame);
        resized.disconnect();
        stopScheme();
        stopIme();
        pictures.dispose();
        host.removeEventListener("paste", onPaste, true);
        stream.close();
        term.dispose();
      },
    };
  };

  function openLink(event: MouseEvent, url: string) {
    if (commandHeld(event)) herd.openUrl(url).catch((reason) => events.onProblem(String(reason)));
  }

  let fontLoaded = false;
  // 沒顯示的時候量不到字寬，等到顯示了再打開。
  const openWhenReady = () => {
    if (!view && fontLoaded && shown && !gone) open();
  };
  void loadFont().then(() => {
    fontLoaded = true;
    openWhenReady();
  });

  return {
    update: (nextShown, nextActive) => {
      shown = nextShown;
      active = nextActive;
      view?.update();
      openWhenReady();
    },
    focus: () => view?.focus(),
    dispose: () => {
      gone = true;
      view?.dispose();
    },
  };
}
