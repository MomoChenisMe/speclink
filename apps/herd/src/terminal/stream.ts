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
  const queue: { command: string; args: Record<string, unknown> }[] = [];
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
  const send = (command: string, args: Record<string, unknown>) => {
    if (closed) return;
    queue.push({ command, args });
    void drain();
  };
  const waiting = (command: string) => {
    const last = queue[queue.length - 1];
    return last?.command === command ? last.args : null;
  };
  const sendBytes = (command: string, bytes: Uint8Array) => {
    const before = waiting(command);
    if (before) before.bytes = (before.bytes as number[]).concat(Array.from(bytes));
    else send(command, { bytes: Array.from(bytes) });
  };

  return {
    input: (bytes) => sendBytes("terminal_input", bytes),
    reply: (bytes) => sendBytes("terminal_reply", bytes),
    resize: (cols, rows) => send("terminal_resize", { cols, rows }),
    focus: (focused) => send("terminal_focus", { focused }),
    facts: (display) => send("terminal_facts", { display }),
    ack: (bytes) => {
      const before = waiting("terminal_ack");
      if (before) before.bytes = (before.bytes as number) + bytes;
      else send("terminal_ack", { bytes });
    },
    close: () => {
      send("terminal_close", {});
      closed = true;
    },
  };
}
