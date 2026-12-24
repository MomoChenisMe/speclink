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

export type Doing = { kind: "speclink"; skill: string; name: string } | { kind: "text"; text: string };

export interface Row {
  address: string;
  agent: Agent;
  program: string;
  state: "blocked" | "working" | "done" | "error" | "idle" | null;
  waiting: "permission" | "question" | "auth" | null;
  seen: boolean;
  doing: Doing;
  folder: string;
  created: number;
}

export interface Project {
  path: string;
  name: string;
  missing: boolean;
  rows: Row[];
}

export interface Found {
  path: string;
  name: string;
  terminals: number;
}

export interface HerdState {
  connection: Connection;
  projects: Project[];
  found: Found[];
  notice: { kind: "projectsReset"; backup: string } | null;
  reading: boolean;
}

export interface Added {
  outcome: "added" | "alreadyListed";
  path: string;
}

/** 失敗時 reject 一行字串：介面字典的鍵，或系統與 hc 的原文；用 t() 顯示。 */
export const herd = {
  addProject: (path: string) => invoke<Added>("add_project", { path }),
  removeProject: (path: string) => invoke<void>("remove_project", { path }),
  startCore: () => invoke<void>("start_core"),
  readLastLines: (address: string) => invoke<string>("read_last_lines", { address }),
  openFolder: (path: string) => invoke<void>("open_folder", { path }),
  /** 使用者取消時是 null。 */
  pickFolder: () => invoke<string | null>("pick_folder"),
};

/** 目前的狀態；還不知道連不連得上時是 null。 */
export function useHerdState(): HerdState | null {
  const [state, setState] = useState<HerdState | null>(null);
  useEffect(() => {
    let live = true;
    let received = false;
    // 先聽再取：反過來的話，兩者之間的變化會漏掉。
    const listening = listen<HerdState>("herd-state", (event) => {
      received = true;
      if (live) setState(event.payload);
    });
    void listening
      .then(() => invoke<HerdState>("herd_state"))
      .then((initial) => {
        // 已經收到事件時，這一份比較舊。
        if (live && !received) setState(initial);
      });
    return () => {
      live = false;
      void listening.then((stop) => stop());
    };
  }, []);
  return state;
}
