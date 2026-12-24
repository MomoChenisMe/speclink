// 一個終端機畫面和後端（apps/herd/core 的 stream）的往來。
import { Channel, invoke } from "@tauri-apps/api/core";

/** 視窗的顏色與每一格的像素大小，核心用它回答程式的查詢。 */
export interface Display {
  bg: string;
  fg: string;
  cursor: string;
  cell: [number, number];
}

export interface TerminalRequest {
  address: string;
  cols: number;
  rows: number;
  display: Display;
  /** 使用者正在操作這個畫面；不是的話，接上時不改終端機的大小。 */
  active: boolean;
}

export type TerminalEvent =
  /** 終端機現在的大小；`leads` 是大小由這個畫面決定。 */
  | { kind: "size"; cols: number; rows: number; leads: boolean }
  /** 別的視窗改了大小，要重新接上才正確。 */
  | { kind: "stale" }
  | { kind: "end"; reason: "ended" }
  | { kind: "end"; reason: "lost" }
  | { kind: "end"; reason: "failed"; message: string };

export interface Stream {
  /** 使用者的輸入。 */
  input: (bytes: Uint8Array) => void;
  /** 終端機自動產生的回覆，不算人在打字。 */
  reply: (bytes: Uint8Array) => void;
  resize: (cols: number, rows: number) => void;
  focus: (focused: boolean) => void;
  facts: (display: Display) => void;
  /** 畫完了這麼多位元組，後端可以再送。 */
  ack: (bytes: number) => void;
  close: () => void;
}

/** 送給後端的一個呼叫。 */
type Call =
  | { command: "terminal_input" | "terminal_reply"; args: { bytes: number[] } }
  | { command: "terminal_ack"; args: { bytes: number } }
  | { command: "terminal_resize"; args: { cols: number; rows: number } }
  | { command: "terminal_focus"; args: { focused: boolean } }
  | { command: "terminal_facts"; args: { display: Display } }
  | { command: "terminal_close"; args: Record<string, never> };

/** 接上一個終端機。輸出與事件依發生的順序交給 `onOutput` 與 `onEvent`。 */
export function openStream(
  request: TerminalRequest,
  onOutput: (bytes: Uint8Array) => void,
  onEvent: (event: TerminalEvent) => void,
): Stream {
  let closed = false;
  const events = new Channel<ArrayBuffer | TerminalEvent>((message) => {
    if (closed) return;
    if ("kind" in message) onEvent(message);
    else onOutput(new Uint8Array(message));
  });
  const opened = invoke<number>("terminal_open", { request, events });
  opened.catch((reason) => {
    if (!closed) onEvent({ kind: "end", reason: "failed", message: String(reason) });
  });

  // 同一時間只有一個呼叫在途，順序才固定；等待時，相鄰的輸入併成一個。
  const queue: Call[] = [];
  let sending = false;
  const drain = async () => {
    if (sending) return;
    sending = true;
    try {
      const view = await opened;
      for (let next = queue.shift(); next; next = queue.shift()) {
        // 被拒收只會是連線已經結束，那件事另外從 onEvent 說。
        await invoke(next.command, { view, ...next.args }).catch(() => {});
      }
    } catch {
      queue.length = 0; // 沒有打開，上面已經說過原因
    } finally {
      sending = false;
    }
  };
  const send = (call: Call) => {
    if (closed) return;
    const last = queue[queue.length - 1];
    if (last?.command === "terminal_ack" && call.command === "terminal_ack") {
      last.args.bytes += call.args.bytes;
    } else if (
      (last?.command === "terminal_input" && call.command === "terminal_input") ||
      (last?.command === "terminal_reply" && call.command === "terminal_reply")
    ) {
      last.args.bytes = last.args.bytes.concat(call.args.bytes);
    } else {
      queue.push(call);
      void drain();
    }
  };

  return {
    input: (bytes) => send({ command: "terminal_input", args: { bytes: Array.from(bytes) } }),
    reply: (bytes) => send({ command: "terminal_reply", args: { bytes: Array.from(bytes) } }),
    resize: (cols, rows) => send({ command: "terminal_resize", args: { cols, rows } }),
    focus: (focused) => send({ command: "terminal_focus", args: { focused } }),
    facts: (display) => send({ command: "terminal_facts", args: { display } }),
    ack: (bytes) => send({ command: "terminal_ack", args: { bytes } }),
    close: () => {
      send({ command: "terminal_close", args: {} });
      closed = true;
    },
  };
}
