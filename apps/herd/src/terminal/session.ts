// 一個終端機畫面：xterm.js，加上和核心之間的連線。不含 React，畫面元件是 TerminalView。
import { FitAddon } from "@xterm/addon-fit";
import { WebLinksAddon } from "@xterm/addon-web-links";
import { WebglAddon } from "@xterm/addon-webgl";
import { Terminal } from "@xterm/xterm";

import { isDialogOpen } from "../dialogFocus";
import { shareGlyphs } from "./glyphs";
import { fixIme } from "./ime";
import { commandHeld, takeKeys } from "./keys";
import { colors, currentScheme, onSchemeChange, PALETTE } from "./palette";
import { takePaste, type Paste } from "./paste";
import { showPictures } from "./pictures";
import { openStream, type Display, type Stream } from "./stream";
import { pixelMouse, takeWheel } from "./wheel";

const FONT_SIZE = 14;
// 字型沒有的符號，用電腦上已安裝的字型補；提示字元的圖示通常在後面兩套裡。
const FONT_FAMILY = '"JetBrains Mono", "Symbols Nerd Font Mono", "MesloLGS NF", ui-monospace, "SF Mono", Menlo, "PingFang TC", monospace';
const FONT_WAIT_MS = 1500;
const RETRY_MS = 2000;

/** `reconnecting` 是連線中斷、正在重試；`failed` 附原因。 */
export type Phase = { kind: "live" } | { kind: "reconnecting" } | { kind: "failed"; message: string };

export interface SessionEvents {
  onPhase: (phase: Phase) => void;
  /** 圖片沒有貼成，附原因；不影響打字。 */
  onProblem: (reason: string) => void;
  /** 使用者要打開畫面上的網址。 */
  onOpenUrl: (url: string) => void;
  /** 裡面的程式結束了。 */
  onEnded: () => void;
}

export interface Session {
  /** `shown` 是主區正在顯示它；`active` 是正在顯示，而且使用者正在操作這個視窗。 */
  update: (shown: boolean, active: boolean) => void;
  focus: () => void;
  pasteFile: Paste["pasteFile"];
  pasteText: Paste["pasteText"];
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

/**
 * 用顯示卡繪製；拿不到或中途失去時，xterm.js 會改用一般繪製，內容不變。
 * `space` 調整字距，螢幕的縮放倍率改變後要再呼叫一次；`leaveGlyphs` 離開共用的字形貼圖，關掉終端機之前要呼叫。
 */
function drawWithGpu(term: Terminal, onCellChange: () => void): { space: () => void; leaveGlyphs: () => void } {
  let drawing = false;
  let leaveGlyphs = () => {};
  const space = () => {
    // 它把字寬捨去成整數像素，字會擠在一起；捨去超過一半時補回一個像素。
    const pen = drawing ? document.createElement("canvas").getContext("2d") : null;
    if (!pen) return;
    pen.font = `500 ${FONT_SIZE}px ${FONT_FAMILY}`;
    const width = pen.measureText("W").width * window.devicePixelRatio;
    term.options.letterSpacing = Math.round(width) - Math.floor(width);
  };
  try {
    const gpu = new WebglAddon();
    gpu.onContextLoss(() => {
      leaveGlyphs();
      gpu.dispose();
      drawing = false;
      term.options.letterSpacing = 0;
      onCellChange();
    });
    term.loadAddon(gpu);
    drawing = true;
    space();
    leaveGlyphs = shareGlyphs(term, gpu);
  } catch {
    // 沒有 WebGL2。
  }
  return { space, leaveGlyphs };
}

/** 視窗移到縮放倍率不同的螢幕時呼叫 `listener`。回傳停止的函式。 */
function onScaleChange(listener: () => void): () => void {
  let query: MediaQueryList;
  const watch = () => {
    // 條件是「還在這個倍率」，所以每次改變後都要換成新的倍率重新聽。
    query = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
    query.addEventListener("change", changed, { once: true });
  };
  const changed = () => {
    watch();
    listener();
  };
  watch();
  return () => query.removeEventListener("change", changed);
}

/** 在 `host` 裡打開終端機。第一次顯示時才接上。 */
export function startSession(host: HTMLElement, address: string, inputLabel: string, events: SessionEvents): Session {
  let gone = false;
  let shown = false;
  let active = false;
  let view: (Omit<Session, "update"> & { update: () => void }) | undefined;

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
    const { space, leaveGlyphs } = drawWithGpu(term, () => onCellChange());

    let stream: Stream;
    let phase: Phase = { kind: "live" };
    let retry: ReturnType<typeof setTimeout> | undefined;
    /** 每一格的像素大小。 */
    let cell: [number, number] = [1, 1];
    /** 字的大小可能變了，還沒重新量。 */
    let unmeasured = false;
    /** 上一次告訴核心的顏色與格子大小。 */
    let told: Display;
    /** xterm.js 正在處理程式的輸出，這時送出的是它自動產生的回覆。 */
    let parsing = false;

    const enter = (next: Phase) => {
      if (next.kind !== phase.kind) events.onPhase(next);
      phase = next;
    };

    const display = (): Display => ({ ...colors(), cell });
    const tellDisplay = () => {
      told = display();
      stream.facts(told);
    };
    /** 量每一格的大小。沒顯示時量不到，回傳 false。 */
    const measure = () => {
      const screen = host.querySelector(".xterm-screen");
      if (!screen?.clientWidth) return false;
      const side = (size: number, count: number) => Math.round((size * window.devicePixelRatio) / count);
      cell = [side(screen.clientWidth, term.cols), side(screen.clientHeight, term.rows)];
      return true;
    };
    /** 字的大小可能變了：重新填滿，畫完之後再量，那時畫面的寬度和欄數才是同一組。沒顯示時等切回來。 */
    const onCellChange = () => {
      refit();
      unmeasured = true;
      term.refresh(0, term.rows - 1);
    };
    term.onRender(() => {
      if (!unmeasured || !measure()) return;
      unmeasured = false;
      if (String(cell) !== String(told.cell)) tellDisplay();
    });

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
          // 使用者剛按過鍵時，xterm.js 會立刻處理下一次寫入，之後的才排隊；先用空的一次用掉。
          term.write("");
          // 夾在前後的兩個回呼之間，就是 xterm.js 處理這一段的時候。
          term.write("", () => (parsing = true));
          term.write(read(bytes), () => {
            parsing = false;
            mine.ack(bytes.length);
          });
        },
        (event) => {
          if (event.kind === "size") {
            // 接上的途中使用者切回這個畫面：這是切回來之前的大小，他的大小已經送出了。
            const outdated = first && active;
            if (first) begin();
            // 大小由這裡決定時已經是對的；別人決定時照它的大小顯示，等前面的輸出畫完再改。
            if (!event.leads && !outdated) term.write("", () => !gone && term.resize(event.cols, event.rows));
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

    const paste = takePaste(term, host, { address, isLive: () => phase.kind === "live", onProblem: events.onProblem });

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

    const stopScale = onScaleChange(() => {
      // xterm.js 也在聽同一個變化，等它量好新的字寬。
      requestAnimationFrame(() => {
        if (gone) return;
        space();
        onCellChange();
      });
    });

    if (active) fit();
    unmeasured = !measure();
    connect();

    /** 對話框開著時不拿走它的焦點：打到一半的字會被選起來，接著打就蓋掉了。 */
    const focus = () => {
      if (!isDialogOpen()) term.focus();
    };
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
        if (phase.kind === "failed") {
          stream.close(); // 上一次可能還在試
          connect();
        }
        term.refresh(0, term.rows - 1);
        focus();
      }
      // 用快捷鍵離開時沒有點任何地方，不放開的話會繼續收到按鍵。
      if (!shown && wasShown) term.blur();
      wasShown = shown;
    };
    update();

    view = {
      update,
      focus,
      pasteFile: paste.pasteFile,
      pasteText: paste.pasteText,
      dispose: () => {
        clearTimeout(retry);
        cancelAnimationFrame(frame);
        resized.disconnect();
        stopScheme();
        stopScale();
        paste.stop();
        stopIme();
        pictures.dispose();
        stream.close();
        leaveGlyphs();
        term.dispose();
      },
    };
  };

  function openLink(event: MouseEvent, url: string) {
    if (commandHeld(event)) events.onOpenUrl(url);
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
    pasteFile: (path) => (view ? view.pasteFile(path) : "terminal.dropOffline"),
    pasteText: (text) => (view ? view.pasteText(text) : "side.send.offline"),
    dispose: () => {
      gone = true;
      view?.dispose();
    },
  };
}
