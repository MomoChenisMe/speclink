import { JSDOM } from "jsdom";

// vitest 的 jsdom 環境沒有 localStorage，外觀的選擇要用；補法和 apps/desktop/vitest.setup.ts 相同。
const { localStorage: storage } = new JSDOM("", { url: "http://localhost:3000/" }).window;
Object.defineProperty(globalThis, "localStorage", { configurable: true, value: storage });

// jsdom 未實作 Pointer Capture、scrollIntoView 與 ResizeObserver，Radix 的選單、對話框與
// 勾選框會直接呼叫；操作失敗的提示（sonner）與 xterm.js 會問 matchMedia，xterm.js 還會要畫布。
// 缺一即拋錯——環境缺口，補 no-op stub。
const proto = window.Element.prototype as unknown as Record<string, unknown>;
proto.hasPointerCapture ??= () => false;
proto.setPointerCapture ??= () => {};
proto.releasePointerCapture ??= () => {};
proto.scrollIntoView ??= () => {};

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
} as unknown as typeof ResizeObserver;

window.matchMedia ??= (media) =>
  ({
    media,
    matches: false,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
  }) as unknown as MediaQueryList;

window.HTMLCanvasElement.prototype.getContext = () => null;

// 終端機要等字型載入；jsdom 沒有字型。
(document as { fonts?: unknown }).fonts ??= { load: async () => [] };

// jsdom 的 Blob 不能直接讀出內容。
window.Blob.prototype.arrayBuffer ??= function (this: Blob) {
  return new Promise((resolve) => {
    const reader = new FileReader();
    reader.onload = () => resolve(reader.result as ArrayBuffer);
    reader.readAsArrayBuffer(this);
  });
};

// jsdom 未實作 Range 的版面量測，專案設定的文字編輯器打開時會直接呼叫。
Range.prototype.getClientRects ??= () => Object.assign([], { item: () => null }) as unknown as DOMRectList;
Range.prototype.getBoundingClientRect ??= () => new DOMRect(0, 0, 0, 0);
