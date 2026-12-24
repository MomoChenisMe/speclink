import { JSDOM } from "jsdom";

// vitest 的 jsdom 環境沒有 localStorage，外觀的選擇要用；補法和 apps/desktop/vitest.setup.ts 相同。
const { localStorage: storage } = new JSDOM("", { url: "http://localhost:3000/" }).window;
Object.defineProperty(globalThis, "localStorage", { configurable: true, value: storage });

// jsdom 未實作 Pointer Capture、scrollIntoView 與 ResizeObserver，Radix 的選單、對話框與
// 勾選框會直接呼叫；操作失敗的提示（sonner）會問 matchMedia。缺一即拋錯——環境缺口，補 no-op stub。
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
  ({ media, matches: false, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList;
