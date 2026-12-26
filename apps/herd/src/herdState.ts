// 後端（apps/herd/core）送來的狀態，與前端能呼叫的動作。欄位的意義見各型別在 Rust 的定義。
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export interface Connection {
  state: "connected" | "notInstalled" | "notRunning" | "incompatible" | "unsupportedPlatform";
  version: string | null;
}

/** 認得的 agent。 */
export type AgentId = "claude" | "codex" | "pi" | "antigravity";

export type Agent = AgentId | "other" | "terminal";

/** 一般終端機執行的、有圖示的程式；怎麼認見 apps/herd/core/src/tools.rs。 */
export type Tool =
  | "node"
  | "npm"
  | "pnpm"
  | "bun"
  | "vite"
  | "vitest"
  | "typescript"
  | "rust"
  | "python"
  | "go"
  | "postgresql"
  | "redis"
  | "docker"
  | "git";

/** 標籤上寫的、正在做的東西。 */
export interface Work {
  change: string | null;
  discussion: string | null;
  skill: string | null;
  /** `speclink` 指令最後一次碰到的變更。 */
  focus: string | null;
  /** 在處理哪一項手動任務，寫法見 apps/herd/core/src/rows.rs。 */
  check: string | null;
}

/** `speclink` 是標籤上的變更或討論。 */
export type Name = { kind: "speclink" | "text"; text: string };

export type Step = { kind: "skill"; skill: string } | { kind: "text"; text: string };

export interface Branch {
  name: string;
  /** 還沒推送的提交數；分支沒有對應的遠端分支時是 null。 */
  ahead: number | null;
}

export interface Row {
  address: string;
  agent: Agent;
  program: string;
  /** 只有一般終端機、而且認得出來時才有。 */
  tool?: Tool;
  name: Name;
  step: Step | null;
  state: "blocked" | "working" | "done" | "error" | "idle" | null;
  waiting: "permission" | "question" | "auth" | null;
  seen: boolean;
  folder: string;
  created: number;
  /** 關閉它時會一起結束的終端機數量。 */
  children: number;
  /** 開它的終端機編號。那一個不一定在同一個專案的列裡，不在時 `depth` 是 0。 */
  parent: string | null;
  /** 在第幾層，0 是最外層。 */
  depth: number;
  /** 工作資料夾在 worktree 裡。 */
  inWorktree: boolean;
  /** 目前的資料夾不在它所屬的專案裡；這時 `work` 是空的。 */
  away?: true;
  work: Work;
}

export interface Project {
  path: string;
  /** 給人看的路徑：家目錄寫成 `~`。 */
  shortPath: string;
  name: string;
  missing: boolean;
  branch: Branch | null;
  /** 有剛關掉、可以重新打開的 agent。 */
  reopens: boolean;
  rows: Row[];
}

export interface Found {
  path: string;
  /** 給人看的路徑：家目錄寫成 `~`。 */
  shortPath: string;
  name: string;
  /** 裡面有幾個終端機，包括 agent 的。 */
  terminals: number;
  /** 其中有幾個是 agent。 */
  agents: number;
  speclink: boolean;
  /** Speclink Desktop 開過。 */
  desktop: boolean;
}

/** 還在執行、不屬於清單上任何專案的終端機。 */
export interface Unlisted {
  address: string;
  /** 給人看的路徑：家目錄寫成 `~`。 */
  folder: string;
}

export interface HerdState {
  connection: Connection;
  projects: Project[];
  found: Found[];
  unlisted: Unlisted[];
  notice: { kind: "projectsReset"; backup: string } | null;
  reading: boolean;
}

export interface Added {
  outcome: "added" | "alreadyListed";
  path: string;
}

/** 請 agent 停下來的結果；`unknown` 是看不出來。 */
export type Interrupted = "stopped" | "exited" | "stillWorking" | "unknown";

/** 中斷之後要說明的事，介面字典的鍵；停下來了就沒有。 */
export const INTERRUPT_NOTE: Partial<Record<Interrupted, string>> = {
  stillWorking: "terminal.stillWorking",
  unknown: "terminal.interruptUnknown",
};

/** 失敗時 reject 一行字串：介面字典的鍵，或系統與 hc 的原文；用 t() 顯示。 */
export const herd = {
  addProject: (path: string) => invoke<Added>("add_project", { path }),
  /** `index` 是它在清單上原本的位置。 */
  removeProject: (path: string) => invoke<{ index: number }>("remove_project", { path }),
  /** 只能放回這次打開之後移出的。 */
  restoreProject: (path: string, index: number) => invoke<void>("restore_project", { path, index }),
  startCore: () => invoke<void>("start_core"),
  openFolder: (path: string) => invoke<void>("open_folder", { path }),
  interrupt: (address: string) => invoke<Interrupted>("terminal_interrupt", { address }),
  /** 存到終端機旁邊，回傳檔案的路徑。 */
  putImage: (address: string, bytes: Uint8Array) =>
    invoke<string>("terminal_put_image", bytes, { headers: { terminal: address } }),
  /** 把剛拖進來的圖片存到終端機旁邊，回傳存好的檔案路徑。 */
  dropImage: (address: string, path: string) => invoke<string>("drop_image", { address, path }),
  /** 使用者看到了它做完的結果。 */
  markSeen: (address: string) => invoke<void>("mark_seen", { address }),
  /** 使用者正在看的終端機；沒有在看任何一個時是 null。 */
  setWatching: (address: string | null) => invoke<void>("set_watching", { address }),
  openUrl: (url: string) => invoke<void>("open_url", { url }),
  /** 使用者取消時是 null。 */
  pickFolder: () => invoke<string | null>("pick_folder"),
};

/** 沒有收下的一個檔案或資料夾；`reason` 是介面字典的鍵，或系統與 hc 的原文。 */
export interface Refused {
  path: string;
  reason: string;
}

/** 本來就在清單上，不算失敗。 */
export const ALREADY_LISTED = "add.alreadyListed";

/** 一個一個加入專案，有一個失敗時其他的照樣加；回傳沒有加入的。 */
export async function addProjects(paths: string[]): Promise<Refused[]> {
  const left: Refused[] = [];
  for (const path of paths) {
    try {
      const added = await herd.addProject(path);
      if (added.outcome === "alreadyListed") left.push({ path: added.path, reason: ALREADY_LISTED });
    } catch (reason) {
      left.push({ path, reason: String(reason) });
    }
  }
  return left;
}

/** 依開啟的先後。清單上的是左欄由上到下，子終端機在開它的那個底下，兩者的順序不同。 */
export const byCreated = (rows: Row[]): Row[] => [...rows].sort((a, b) => a.created - b.created);

/** 停下來等使用者處理：在等回答，或出錯了。 */
export const needsUser = ({ state }: Row) => state === "blocked" || state === "error";

/** 有好幾個 agent 在做同一件事、只能挑一個時挑哪一個：在等使用者的，都沒有在等時是最早開的。 */
export const waitingOrFirst = (agents: Row[]): Row | undefined => agents.find(({ state }) => state === "blocked") ?? agents[0];

/** 左欄上排在 `after` 之後、下一個在等使用者的，到底後從頭繼續。 */
export function nextWaiting(projects: Project[], after: string | null) {
  const rows = projects.flatMap(({ path, rows }) => rows.map((row) => ({ project: path, row })));
  // 找不到時是 -1，就從第一列開始。
  const from = rows.findIndex(({ row }) => row.address === after) + 1;
  return [...rows.slice(from), ...rows.slice(0, from)].find(({ row }) => row.state === "blocked");
}

/** 目前的狀態；還不知道連不連得上時是 null。 */
export const useHerdState = () => useBackendState<HerdState>("herd-state", "herd_state");

/** 後端的一份狀態：用 `command` 取第一份，之後每次變化從 `event` 收到一整份。還沒讀到時是 null。 */
export function useBackendState<T>(event: string, command: string): T | null {
  const [state, setState] = useState<T | null>(null);
  useEffect(() => {
    let live = true;
    let received = false;
    // 先聽再取：反過來的話，兩者之間的變化會漏掉。
    const listening = listen<T>(event, ({ payload }) => {
      received = true;
      if (live) setState(payload);
    });
    void listening
      .then(() => invoke<T>(command))
      .then((initial) => {
        // 已經收到事件時，這一份比較舊。
        if (live && !received) setState(initial);
      });
    return () => {
      live = false;
      void listening.then((stop) => stop());
    };
  }, [event, command]);
  return state;
}
