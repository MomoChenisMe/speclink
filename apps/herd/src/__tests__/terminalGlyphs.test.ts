import type { WebglAddon } from "@xterm/addon-webgl";
import type { Terminal } from "@xterm/xterm";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { shareGlyphs } from "../terminal/glyphs";

const FAMILY = '"JetBrains Mono", monospace';
const OTHER = '"JetBrains Mono", monospace, monospace';

type Listener = (page: HTMLCanvasElement) => void;

function fakeEvent() {
  const listeners = new Set<Listener>();
  return {
    on: (listener: Listener) => {
      listeners.add(listener);
      return { dispose: () => listeners.delete(listener) };
    },
    tell: (page: HTMLCanvasElement) => listeners.forEach((listener) => listener(page)),
  };
}

const leaves: (() => void)[] = [];

/** 一個用顯示卡繪製的終端機，已經加入共用。 */
function join() {
  const added = fakeEvent();
  const removed = fakeEvent();
  let family = FAMILY;
  /** 換過的字型清單，依先後順序。 */
  const changes: string[] = [];
  const modes = { synchronizedOutputMode: false };
  const term = {
    modes,
    options: {
      get fontFamily() {
        return family;
      },
      set fontFamily(next: string) {
        // xterm.js 只在內容真的不同時才重畫。
        if (next !== family) changes.push(next);
        family = next;
      },
    },
  };
  const gpu = { onAddTextureAtlasCanvas: added.on, onRemoveTextureAtlasCanvas: removed.on };
  const leave = shareGlyphs(term as unknown as Terminal, gpu as unknown as WebglAddon);
  leaves.push(leave);
  return { changes, modes, leave, family: () => family, added: added.tell, removed: removed.tell };
}

type Joined = ReturnType<typeof join>;

/** 共用的貼圖多了 `count` 頁；和真的外掛一樣，每個終端機都回報同一頁。 */
function addPages(count: number, ...terms: Joined[]) {
  for (let page = 0; page < count; page++) {
    const canvas = document.createElement("canvas");
    for (const term of terms) term.added(canvas);
  }
}

/** 跑到下一個工作。 */
const nextTask = () => vi.advanceTimersByTime(0);

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  for (const leave of leaves.splice(0)) leave();
  vi.useRealTimers();
});

describe("換一份新的貼圖", () => {
  it("7 頁不換；第 8 頁時全部的終端機在下一個工作一起換", () => {
    const [one, two] = [join(), join()];
    addPages(7, one, two);
    nextTask();
    expect([one.family(), two.family()]).toEqual([FAMILY, FAMILY]);

    addPages(1, one, two);
    // 這時還在畫那一格，換了會清掉畫到一半的內容。
    expect([one.family(), two.family()]).toEqual([FAMILY, FAMILY]);
    nextTask();
    expect([one.family(), two.family()]).toEqual([OTHER, OTHER]);
  });

  it("只有一個終端機回報時，其他的也一起換", () => {
    const [one, two] = [join(), join()];
    addPages(8, one);
    nextTask();
    expect([one.family(), two.family()]).toEqual([OTHER, OTHER]);
  });

  it("再滿 8 頁時換回原本的寫法", () => {
    const [one, two] = [join(), join()];
    addPages(8, one, two);
    nextTask();
    addPages(7, one, two);
    nextTask();
    expect(one.family()).toBe(OTHER);
    addPages(1, one, two);
    nextTask();
    expect([one.changes, two.changes]).toEqual([[OTHER, FAMILY], [OTHER, FAMILY]]);
  });

  it("之後才加入的終端機用目前的寫法，之後也一起換", () => {
    const one = join();
    addPages(8, one);
    nextTask();
    const late = join();
    expect(late.family()).toBe(OTHER);
    addPages(8, one, late);
    nextTask();
    expect([one.family(), late.family()]).toEqual([FAMILY, FAMILY]);
  });

  it("還是發生合併時立刻換，不等到 8 頁", () => {
    const [one, two] = [join(), join()];
    addPages(2, one, two);
    one.removed(document.createElement("canvas"));
    nextTask();
    expect([one.family(), two.family()]).toEqual([OTHER, OTHER]);
  });
});

describe("程式正在同步輸出", () => {
  it("途中不換，全部結束之後才換", () => {
    const [one, two] = [join(), join()];
    one.modes.synchronizedOutputMode = two.modes.synchronizedOutputMode = true;
    addPages(8, one, two);
    vi.advanceTimersByTime(100);
    one.modes.synchronizedOutputMode = false;
    vi.advanceTimersByTime(100);
    expect([one.changes, two.changes]).toEqual([[], []]);

    two.modes.synchronizedOutputMode = false;
    vi.advanceTimersByTime(16);
    expect([one.changes, two.changes]).toEqual([[OTHER], [OTHER]]);
  });

  it("一直不結束：約 0.3 秒後照樣換", () => {
    const one = join();
    one.modes.synchronizedOutputMode = true;
    addPages(8, one);
    vi.advanceTimersByTime(300);
    expect(one.changes).toEqual([]);
    vi.advanceTimersByTime(50);
    expect(one.changes).toEqual([OTHER]);
  });

  it("等待期間又多了頁、又發生合併：不重複排，也不重新等", () => {
    const one = join();
    one.modes.synchronizedOutputMode = true;
    addPages(8, one);
    for (let waited = 0; waited < 300; waited += 50) {
      addPages(1, one);
      one.removed(document.createElement("canvas"));
      vi.advanceTimersByTime(50);
      expect(vi.getTimerCount()).toBe(1);
    }
    vi.advanceTimersByTime(50);
    expect(one.changes).toEqual([OTHER]);
    vi.advanceTimersByTime(1000);
    expect(one.changes).toEqual([OTHER]);
  });
});

describe("離開", () => {
  it("離開的終端機不再被更改，已經排好的也不會動到它；其他的照常換", () => {
    const [gone, stays] = [join(), join()];
    addPages(8, gone, stays);
    gone.leave();
    nextTask();
    addPages(8, gone, stays);
    nextTask();
    expect(gone.changes).toEqual([]);
    expect(stays.changes).toEqual([OTHER, FAMILY]);
  });

  it("離開的終端機回報的頁不算", () => {
    const [gone, stays] = [join(), join()];
    gone.leave();
    addPages(8, gone);
    gone.removed(document.createElement("canvas"));
    nextTask();
    expect(stays.changes).toEqual([]);
  });

  it("最後一個離開後重新計數；重複離開不影響後來的", () => {
    const last = join();
    addPages(8, last);
    last.leave();
    const next = join();
    nextTask();
    expect(next.changes).toEqual([]);

    addPages(7, next);
    last.leave();
    nextTask();
    expect(next.changes).toEqual([]);
    addPages(1, next);
    nextTask();
    expect(next.changes).toHaveLength(1);
  });
});
