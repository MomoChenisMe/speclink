// 假的後端終端機：記下前端打開了哪些畫面，並由測試送出程式的輸出。前端用的是真正的 xterm.js。
import { act, fireEvent, screen, waitFor } from "@testing-library/react";
import { FitAddon } from "@xterm/addon-fit";
import { Terminal } from "@xterm/xterm";
import { expect, vi } from "vitest";

import type { TerminalEvent, TerminalRequest } from "../terminal/stream";
import { giveSizes } from "./openTerminal";

type Message = ArrayBuffer | TerminalEvent;
interface Opened {
  view: number;
  request: TerminalRequest;
  closed: boolean;
  events: { onmessage: (message: Message) => void };
}

export function fakeTerminals() {
  const size = { cols: 100, rows: 30 };
  giveSizes(size.cols, size.rows);
  vi.spyOn(FitAddon.prototype, "proposeDimensions").mockImplementation(() => ({ ...size }));
  const focused = vi.spyOn(document, "hasFocus").mockReturnValue(true);
  const resized = new Set<() => void>();
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(private readonly changed: () => void) {}
      observe() {
        resized.add(this.changed);
      }
      unobserve() {}
      disconnect() {
        resized.delete(this.changed);
      }
    },
  );
  const terms = vi.spyOn(Terminal.prototype, "open").mock.contexts as Terminal[];

  const opened: Opened[] = [];
  const latest = (address: string) => {
    const found = opened.filter((one) => one.request.address === address);
    return found[found.length - 1];
  };
  const region = (address: string) => screen.getByRole("region", { name: `${address} 的畫面`, hidden: true });
  const termOf = (address: string) => terms.filter((term) => region(address).contains(term.element ?? null))[0];

  return {
    commands: {
      terminal_open: ({ request, events }: Record<string, unknown>) => {
        const view = opened.length + 1;
        opened.push({ view, request, closed: false, events } as Opened);
        return view;
      },
      terminal_close: ({ view }: Record<string, unknown>) => {
        opened[(view as number) - 1].closed = true;
      },
    },
    opened,
    latest,
    termOf,
    region,
    /** 等到這個終端機第 `times` 次接上。 */
    ready: (address: string, times = 1) =>
      waitFor(() => expect(opened.filter((one) => one.request.address === address)).toHaveLength(times)),
    /** 程式輸出這段內容。 */
    print: async (address: string, text: string) => {
      const bytes = new TextEncoder().encode(text);
      await act(async () => {
        latest(address).events.onmessage(bytes.buffer as ArrayBuffer);
        await new Promise<void>((done) => termOf(address).write("", done));
      });
    },
    emit: (address: string, event: TerminalEvent) => act(async () => latest(address).events.onmessage(event)),
    /** 終端機裡的全部文字。 */
    text: (address: string) => {
      const buffer = termOf(address).buffer.active;
      const lines = Array.from({ length: buffer.length }, (_, line) => buffer.getLine(line)?.translateToString(true));
      return lines.join("\n").trimEnd();
    },
    /** 主區的大小改變。 */
    resizeTo: (cols: number, rows: number) =>
      act(async () => {
        Object.assign(size, { cols, rows });
        resized.forEach((changed) => changed());
        await new Promise((done) => requestAnimationFrame(done));
      }),
    /** 使用者切到別的 app，或切回來。 */
    windowFocus: (now: boolean) =>
      act(async () => {
        focused.mockReturnValue(now);
        fireEvent(window, new Event(now ? "focus" : "blur"));
      }),
  };
}

/** 送給程式的文字，全部接在一起。 */
export const typed = (calls: { bytes?: unknown }[]) =>
  new TextDecoder().decode(Uint8Array.from(calls.flatMap((call) => call.bytes as number[])));
