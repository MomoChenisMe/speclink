import type { Terminal } from "@xterm/xterm";

/**
 * 程式自己處理滑鼠時，滾輪每移動一列就回報一次。xterm.js 每個事件最多回報一次，
 * 而且把觸控板的距離打折，捲動會跟不上手指。
 */
export function takeWheel(term: Terminal): void {
  const ours = new WeakSet<Event>();
  let travel = 0;
  term.attachCustomWheelEventHandler((event) => {
    const { deltaY, deltaMode } = event;
    if (ours.has(event) || term.modes.mouseTrackingMode === "none" || deltaY === 0 || event.shiftKey) return true;
    // 距離的單位是像素、列或頁。
    const row =
      deltaMode === WheelEvent.DOM_DELTA_PIXEL ? rowHeight(term)
      : deltaMode === WheelEvent.DOM_DELTA_LINE ? 1
      : 1 / term.rows;
    if (Math.sign(deltaY) !== Math.sign(travel)) travel = 0;
    travel += deltaY / row;
    const rows = Math.trunc(travel);
    travel -= rows;
    // 每一列各當成一個滾輪事件交回 xterm.js，由它照程式要的格式回報。以「列」為單位時它不打折。
    // 一次最多一個畫面，再多也看不到。
    for (let sent = 0; sent < Math.min(Math.abs(rows), term.rows); sent++) {
      const one = new WheelEvent("wheel", {
        deltaY: Math.sign(rows),
        deltaMode: WheelEvent.DOM_DELTA_LINE,
        clientX: event.clientX,
        clientY: event.clientY,
        ctrlKey: event.ctrlKey,
        altKey: event.altKey,
        bubbles: true,
        cancelable: true,
      });
      ours.add(one);
      term.element?.dispatchEvent(one);
    }
    event.preventDefault();
    return false;
  });
}

const screenOf = (term: Terminal) => term.element?.querySelector(".xterm-screen");

function rowHeight(term: Terminal): number {
  return (screenOf(term)?.clientHeight ?? 0) / term.rows || 17;
}

/**
 * 程式要求以像素回報滑鼠時，xterm.js 給的是畫面上的像素；程式卻用我們告訴核心的格子大小換算是哪一格。
 * `place` 把回報換成同一把尺，點選才不會偏移。
 */
export function pixelMouse(term: Terminal): { place: (report: string, cell: [number, number]) => string } {
  let inPixels = false;
  // 1006 以格子回報，1016 以像素回報，後來的取代先前的。
  term.parser.registerCsiHandler({ prefix: "?", final: "h" }, (modes) => {
    for (const mode of modes) if (mode === 1006 || mode === 1016) inPixels = mode === 1016;
    return false;
  });
  term.parser.registerCsiHandler({ prefix: "?", final: "l" }, (modes) => {
    if (modes.includes(1006) || modes.includes(1016)) inPixels = false;
    return false;
  });
  term.parser.registerEscHandler({ final: "c" }, () => {
    inPixels = false;
    return false;
  });
  return {
    place(report, [width, height]) {
      const screen = screenOf(term);
      const found = inPixels && screen?.clientWidth ? /^\x1b\[<(\d+);(\d+);(\d+)([Mm])$/.exec(report) : null;
      if (!found || !screen) return report;
      const scale = (pixel: string, shown: number, told: number) =>
        Math.min(told - 1, Math.floor(((Number(pixel) + 0.5) / shown) * told));
      const x = scale(found[2], screen.clientWidth, term.cols * width);
      const y = scale(found[3], screen.clientHeight, term.rows * height);
      return `\x1b[<${found[1]};${x};${y}${found[4]}`;
    },
  };
}
