import type { WebglAddon } from "@xterm/addon-webgl";
import type { Terminal } from "@xterm/xterm";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { shareGlyphs } from "../terminal/glyphs";
import { fakeEvent } from "./fakeEvent";

const FAMILY = '"JetBrains Mono", monospace';
const OTHER = '"JetBrains Mono", monospace, monospace';

type Joined = ReturnType<typeof join>;
const joined: { added: (page: HTMLCanvasElement) => void; leave: () => void }[] = [];

/**
 * 一個用顯示卡繪製的終端機，已經加入共用。和 xterm.js 一樣在下一格才畫，同步輸出時不畫；沒顯示的不畫。
 * 選取文字造成的重畫不通知，畫到一半時要求的重畫也不通知。
 */
function join(shown = true) {
  const added = fakeEvent<HTMLCanvasElement>();
  const removed = fakeEvent<HTMLCanvasElement>();
  const rendered = fakeEvent<void>();
  const selected = fakeEvent<void>();
  let family = FAMILY;
  let pending = false;
  let quiet = true;
  let fresh = 0;
  let warm: ReturnType<typeof setTimeout> | undefined;
  /** 換過的字型清單，依先後順序。 */
  const changes: string[] = [];
  /** 換與畫的先後順序。 */
  const log: ("換" | "畫")[] = [];

  const draw = () => {
    pending = false;
    if (term.modes.synchronizedOutputMode) return;
    log.push("畫");
    // 每個終端機都回報同一頁。
    for (; fresh > 0; fresh--) {
      const page = document.createElement("canvas");
      for (const one of joined) one.added(page);
    }
    one.whileDrawing();
    one.whileDrawing = () => {};
    if (!quiet) rendered.tell();
    quiet = true;
  };
  const redraw = () => {
    if (!shown || pending || term.modes.synchronizedOutputMode) return;
    pending = true;
    requestAnimationFrame(draw);
  };
  const refresh = () => {
    quiet = false;
    redraw();
  };
  const term = {
    rows: 24,
    modes: { synchronizedOutputMode: false },
    onRender: rendered.on,
    onSelectionChange: selected.on,
    refresh,
    options: {
      get fontFamily() {
        return family;
      },
      set fontFamily(next: string) {
        // xterm.js 只在內容真的不同時才重畫。
        if (next === family) return;
        family = next;
        changes.push(next);
        log.push("換");
        fresh += one.needs;
        if (one.needs > 15) one.whileDrawing = one.merge;
        clearTimeout(warm);
        warm = setTimeout(one.warmUp, 50);
        refresh();
      },
    },
  };
  const gpu = { onAddTextureAtlasCanvas: added.on, onRemoveTextureAtlasCanvas: removed.on };
  const one = {
    changes,
    log,
    family: () => family,
    added: added.tell,
    /** 程式輸出，畫出來時多用 `count` 頁。 */
    output: (count = 0) => {
      fresh += count;
      refresh();
    },
    refresh,
    show: (on: boolean) => {
      shown = on;
    },
    /** 貼圖用完而合併，少了一頁。 */
    merge: () => removed.tell(document.createElement("canvas")),
    /** 用滑鼠選取文字：拖曳時就重畫，多用很多頁而合併；放開才通知選取改變。 */
    select: () => {
      one.whileDrawing = one.merge;
      redraw();
      frames();
      selected.tell();
    },
    /** 換過之後，外掛趁空檔先畫好常用的字；這時沒有輸出，也不會重畫。 */
    warmUp: () => {},
    sync: (on: boolean) => {
      term.modes.synchronizedOutputMode = on;
      if (!on) refresh();
    },
    /** 下一次畫到一半時做的事。 */
    whileDrawing: () => {},
    /** 這個畫面本身要用幾頁，換完之後會重新用掉；超過 15 頁就放不下，重畫時會合併。 */
    needs: 0,
    leave: () => {},
  };
  const leave = shareGlyphs(term as unknown as Terminal, gpu as unknown as WebglAddon);
  one.leave = () => {
    clearTimeout(warm);
    leave();
  };
  joined.push(one);
  return one;
}

/** 跑完接下來的 `count` 格。 */
function frames(count = 1) {
  for (let frame = 0; frame < count; frame++) vi.advanceTimersToNextFrame();
}

/** 每 100 毫秒做一次 `step`，共 `ms` 毫秒。 */
function every100(ms: number, step: () => void) {
  for (let passed = 0; passed < ms; passed += 100) {
    step();
    vi.advanceTimersByTime(100);
  }
}

/** 換完一次：畫完一格，下一格換。 */
function fill(term: Joined) {
  term.output(8);
  frames(2);
}

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  for (const { leave } of joined.splice(0)) leave();
  expect(vi.getTimerCount()).toBe(0);
  vi.useRealTimers();
});

describe("換一份新的貼圖", () => {
  it("7 頁不換；第 8 頁時等這一格畫完，下一格全部的終端機一起換，並在同一格重畫", () => {
    const [one, hidden] = [join(), join(false)];
    one.output(7);
    frames(3);
    expect([one.changes, hidden.changes]).toEqual([[], []]);

    one.output(1);
    frames();
    // 這一格正在畫，換了會清掉畫到一半的內容。
    expect([one.changes, hidden.changes]).toEqual([[], []]);
    one.log.length = 0;
    frames();
    expect([one.family(), hidden.family()]).toEqual([OTHER, OTHER]);
    expect(one.log).toEqual(["換", "畫"]);
  });

  it("再滿 8 頁時換回原本的寫法", () => {
    const [one, hidden] = [join(), join(false)];
    fill(one);
    one.output(7);
    frames(3);
    expect(one.family()).toBe(OTHER);
    one.output(1);
    frames(2);
    expect([one.changes, hidden.changes]).toEqual([[OTHER, FAMILY], [OTHER, FAMILY]]);
  });

  it("之後才加入的終端機用目前的寫法，之後也一起換", () => {
    const one = join();
    fill(one);
    const late = join(false);
    expect(late.family()).toBe(OTHER);
    fill(one);
    expect([one.family(), late.family()]).toEqual([FAMILY, FAMILY]);
  });

  it("還是發生合併時下一格就換，不等到 8 頁", () => {
    const [one, hidden] = [join(), join(false)];
    one.whileDrawing = one.merge;
    one.output(2);
    frames(2);
    expect([one.family(), hidden.family()]).toEqual([OTHER, OTHER]);
  });

  it("兩個終端機在同一格畫完：只換一次", () => {
    const [one, other] = [join(), join()];
    one.output(8);
    other.output();
    frames(5);
    expect([one.changes, other.changes]).toEqual([[OTHER], [OTHER]]);
  });

  it("選取文字造成合併、之後沒有輸出：另外再畫一次，之後照樣換", () => {
    const one = join();
    one.select();
    frames(3);
    expect(one.changes).toEqual([OTHER]);
    vi.advanceTimersByTime(10_000);
    expect(one.changes).toEqual([OTHER]);
  });

  it("換之前因為新的輸出又畫了一次：重新排，還是先換再畫", () => {
    const one = join();
    // 畫到一半就排好下一次重畫，會排在更換的前面。
    one.whileDrawing = one.refresh;
    one.output(8);
    frames();
    one.log.length = 0;
    one.output();
    frames();
    expect(one.log).toEqual(["畫"]);
    frames(3);
    expect(one.log).toEqual(["畫", "換", "畫"]);
  });
});

describe("程式正在同步輸出", () => {
  it("排好之後才開始：不換；結束的那一格先換再畫，不必再空出一格", () => {
    const one = join();
    one.output(8);
    frames();
    one.sync(true);
    frames(30);
    expect(one.changes).toEqual([]);

    one.log.length = 0;
    one.sync(false);
    frames();
    expect(one.log).toEqual(["換", "畫"]);
  });

  it("途中切到別的終端機：由顯示中的那一個換；原來的結束後不再換一次", () => {
    const [one, other] = [join(), join(false)];
    one.output(8);
    frames();
    one.sync(true);
    one.show(false);
    other.show(true);
    other.refresh();
    frames(2);
    expect(other.log).toEqual(["畫", "換", "畫"]);

    one.sync(false);
    frames(5);
    expect(other.changes).toEqual([OTHER]);
  });

  it("沒顯示的終端機停在同步輸出途中，不影響更換", () => {
    const [one, hidden] = [join(), join(false)];
    hidden.sync(true);
    fill(one);
    expect([one.family(), hidden.family()]).toEqual([OTHER, OTHER]);
  });
});

describe("畫面上有幾千種字與顏色的組合", () => {
  /** 畫面本身就要 `needs` 頁，已經換過一次。 */
  function full(needs: number) {
    const one = join();
    one.needs = needs;
    fill(one);
    expect(one.changes).toEqual([OTHER]);
    return one;
  }

  it.each([9, 20])("本身就要 %i 頁：沒有新的輸出就不再換", (needs) => {
    const one = full(needs);
    vi.advanceTimersByTime(10_000);
    expect(one.changes).toEqual([OTHER]);
  });

  it.each([7, 9])("本身就要 %i 頁，換完後外掛又先畫好常用的字而多用一頁：之後有輸出但沒有再多用頁，也不換", (needs) => {
    const one = join();
    one.needs = needs;
    one.warmUp = () => one.added(document.createElement("canvas"));
    fill(one);
    every100(10_000, () => one.output());
    expect(one.changes).toEqual([OTHER]);
  });

  it("本身就要 20 頁，換完後外掛又先畫好常用的字而合併：有新的輸出才再換", () => {
    const one = join();
    one.needs = 20;
    one.warmUp = one.merge;
    fill(one);
    vi.advanceTimersByTime(10_000);
    expect(one.changes).toEqual([OTHER]);
    one.output();
    vi.advanceTimersByTime(10_000);
    expect(one.changes).toEqual([OTHER, FAMILY]);
  });

  it("放得下：有輸出但沒有多用頁，也不換", () => {
    const one = full(9);
    every100(10_000, () => one.output());
    expect(one.changes).toEqual([OTHER]);
  });

  it("本身就要 7 頁，正在等 2 秒時選取文字而合併：不再等，照樣馬上換", () => {
    const one = full(7);
    one.output(2);
    frames();
    one.select();
    vi.advanceTimersByTime(100);
    expect(one.changes).toEqual([OTHER, FAMILY]);
  });

  it("本身只要 4 頁：到 8 頁照樣下一格就換，不等 2 秒", () => {
    const one = full(4);
    one.output(3);
    frames(2);
    expect(one.changes).toEqual([OTHER]);
    one.output(1);
    frames(2);
    expect(one.changes).toEqual([OTHER, FAMILY]);
  });

  it("本身就要 7 頁：真的合併時不等 2 秒，下一格就換", () => {
    const one = full(7);
    one.whileDrawing = one.merge;
    one.output(8);
    frames(2);
    expect(one.changes).toEqual([OTHER, FAMILY]);
  });

  it.each([
    ["快滿了，每次都多用一頁", 5, (one: Joined) => one.output(1)],
    ["快滿了，每次都多用一頁", 7, (one: Joined) => one.output(1)],
    ["放得下，每次都多用一頁", 9, (one: Joined) => one.output(1)],
    [
      "放得下，每次都合併",
      9,
      (one: Joined) => {
        one.whileDrawing = one.merge;
        one.output();
      },
    ],
    ["放不下，每次都多用一頁", 20, (one: Joined) => one.output(1)],
    ["放不下，沒有多用頁", 20, (one: Joined) => one.output()],
  ])("%s（本身要 %i 頁）：2 秒才換一次，停下來後最多再換一次", (_, needs, step) => {
    const one = full(needs);
    const at: number[] = [];
    every100(10_000, () => {
      const before = one.changes.length;
      step(one);
      frames(3);
      if (one.changes.length > before) at.push(Date.now());
    });
    expect(at.length).toBeGreaterThanOrEqual(3);
    for (const [index, time] of at.slice(1).entries()) expect(time - at[index]).toBeGreaterThanOrEqual(2000);

    // 最後幾次輸出也可能畫錯，2 秒後再換一次就好。
    const stopped = one.changes.length;
    vi.advanceTimersByTime(2100);
    const settled = one.changes.length;
    expect(settled - stopped).toBeLessThanOrEqual(1);
    vi.advanceTimersByTime(10_000);
    expect(one.changes).toHaveLength(settled);
  });

  it("很滿的畫面上選取文字而合併、之後沒有輸出：2 秒後換一次", () => {
    const one = full(9);
    one.select();
    vi.advanceTimersByTime(1900);
    expect(one.changes).toHaveLength(1);
    vi.advanceTimersByTime(200);
    expect(one.changes).toHaveLength(2);
  });

  it("離開放不下的畫面：2 秒後換一次，之後照平常的 8 頁才換；中間關掉別的終端機也一樣", () => {
    const one = full(20);
    const hidden = join(false);
    one.needs = 0;
    one.output();
    vi.advanceTimersByTime(1000);
    hidden.leave();
    vi.advanceTimersByTime(900);
    expect(one.changes).toHaveLength(1);
    vi.advanceTimersByTime(200);
    expect(one.changes).toHaveLength(2);

    one.output(7);
    vi.advanceTimersByTime(10_000);
    expect(one.changes).toHaveLength(2);
    fill(one);
    expect(one.changes).toHaveLength(3);
  });

  it.each([
    ["多用兩頁", 9, (one: Joined) => one.output(2)],
    ["多用兩頁", 14, (one: Joined) => one.output(2)],
    ["合併", 9, (one: Joined) => (one.whileDrawing = one.merge) && one.output()],
    ["合併", 14, (one: Joined) => (one.whileDrawing = one.merge) && one.output()],
  ])("離開很滿的畫面 10 秒後才%s（本身要 %i 頁）：不再等 2 秒，之後照平常的 8 頁才換", (_, needs, step) => {
    const one = full(needs);
    one.needs = 0;
    one.output();
    vi.advanceTimersByTime(10_000);
    expect(one.changes).toHaveLength(1);

    step(one);
    vi.advanceTimersByTime(100);
    expect(one.changes).toHaveLength(2);

    one.output(7);
    vi.advanceTimersByTime(10_000);
    expect(one.changes).toHaveLength(2);
    fill(one);
    expect(one.changes).toHaveLength(3);
  });

  it("等的時候切到別的終端機：由顯示中的那一個換", () => {
    const one = full(9);
    one.output(2);
    frames();
    one.show(false);
    const other = join();
    vi.advanceTimersByTime(2100);
    expect([one.changes.length, other.changes.length]).toEqual([2, 2]);
    expect(other.log.slice(-2)).toEqual(["換", "畫"]);
  });
});

describe("離開", () => {
  it("離開的終端機不再被更改，已經排好的也不會動到它；其他的照常換", () => {
    const [gone, stays] = [join(), join()];
    gone.output(8);
    frames();
    gone.leave();
    frames(3);
    // 要等還在的終端機畫完一格，才能在同一格重畫。
    expect(stays.changes).toEqual([]);
    stays.output();
    frames(2);
    fill(stays);
    expect(gone.changes).toEqual([]);
    expect(stays.changes).toEqual([OTHER, FAMILY]);
  });

  it("離開的終端機回報的頁不算", () => {
    const [gone, stays] = [join(), join()];
    gone.leave();
    for (let page = 0; page < 8; page++) gone.added(document.createElement("canvas"));
    gone.merge();
    stays.output();
    frames(3);
    expect(stays.changes).toEqual([]);
  });

  it("很滿的畫面正在等 2 秒時，最後一個離開：不再等", () => {
    const one = join();
    one.needs = 9;
    fill(one);
    one.output(2);
    vi.advanceTimersByTime(100);
    expect(vi.getTimerCount()).toBe(1);
    one.leave();
    expect(vi.getTimerCount()).toBe(0);
  });

  it("最後一個離開後重新計數；重複離開不影響後來的", () => {
    const last = join();
    last.output(8);
    frames();
    last.leave();
    const next = join();
    next.output(7);
    frames(3);
    last.leave();
    next.output();
    frames(3);
    expect(next.changes).toEqual([]);
    next.output(1);
    frames(2);
    expect(next.changes).toEqual([OTHER]);
  });
});
