// 開、關 agent 與替專案啟用 Speclink。欄位的意義見 apps/herd/core/src 的 launch.rs、close.rs 與 enable.rs。
import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

import type { Agent, AgentId, Row } from "./herdState";
import { useShowError } from "./showError";
import { colors } from "./terminal/palette";

export interface KnownAgent {
  id: AgentId;
  name: string;
  installed: boolean;
  /** 安裝說明的網址。 */
  install: string;
  /** 技能名稱的前綴，例如 `/speclink-`；沒有技能的是 null。 */
  skills: string | null;
  hidden: boolean;
}

export interface CustomAgent {
  id: string;
  name: string;
  command: string;
}

export interface AgentList {
  agents: KnownAgent[];
  custom: CustomAgent[];
  /** 按「＋」會開的那一個；沒有可以開的時是 null。 */
  default: string | null;
}

/** 一般終端機，和 agent 用同一個動作開。 */
export const TERMINAL = "terminal";

export interface Start {
  /** agent 的代號、自己加的編號或 `TERMINAL`；沒有寫時開預設的。 */
  agent?: string;
  /** 第一個指令。 */
  prompt?: string;
}

export type StartError =
  | { kind: "folderMissing" | "notInstalled" | "notConnected" }
  | { kind: "failed"; reason: string };

export type Closed = { address: string } & (
  | { outcome: "closed"; reopens: boolean }
  | { outcome: "needsConfirm"; children: number }
  | { outcome: "changed" }
  | { outcome: "failed"; reason: string }
);

/** 一個終端機目前畫面的最後幾行；讀不到時是 null。 */
export interface ScreenLines {
  address: string;
  lines: string[] | null;
}

/** 沒有送出的原因；`blocked` 是 agent 在等使用者回答。 */
export type SendError = { kind: "blocked" } | { kind: "failed"; reason: string };

/** 還沒開，不知道每一格的大小；接上畫面時會再告訴核心。 */
const display = () => ({ ...colors(), cell: [1, 1] });

/** `start` 與 `reopen` 失敗時 reject `StartError`，`send` 是 `SendError`，其他的 reject 一行字串。 */
export const agents = {
  start: (project: string, start: Start) =>
    invoke<string>("start_agent", { start: { project, ...start, display: display() } }),
  reopen: (project: string) => invoke<string>("reopen_agent", { project, display: display() }),
  /** `confirmed` 是使用者看過提醒、又按了一次。 */
  close: (rows: Row[], confirmed: boolean) =>
    invoke<Closed[]>("close_agents", {
      terminals: rows.map(({ address, state }) => ({ address, seenState: state })),
      confirmed,
    }),
  cards: (addresses: string[]) => invoke<ScreenLines[]>("read_cards", { addresses }),
  /** 傳一句話。使用者正在那裡打字時，hc 會等他打完，最久一分鐘。 */
  send: (address: string, text: string) => invoke<void>("send_text", { address, text }),
  setDefault: (agent: string) => invoke<AgentList>("set_default_agent", { agent }),
  setHidden: (agent: AgentId, hidden: boolean) => invoke<AgentList>("set_agent_hidden", { agent, hidden }),
  addCustom: (name: string, command: string) => invoke<AgentList>("add_custom_agent", { name, command }),
  removeCustom: (agent: string) => invoke<AgentList>("remove_custom_agent", { agent }),
};

export interface AgentsHandle {
  /** 還沒讀到時是 null。 */
  list: AgentList | null;
  /** `recheck` 時重新找一次裝了哪些 agent。 */
  refresh: (recheck: boolean) => void;
  /** 改設定，並換成改過的清單；失敗時說明原因。回傳有沒有成功。 */
  change: (action: Promise<AgentList>) => Promise<boolean>;
}

/** 選單列得出來的 agent：裝了、沒有隱藏的，加上自己加的。 */
export function offered({ agents: known, custom }: AgentList): (Pick<CustomAgent, "id" | "name"> & { kind: Agent })[] {
  return [
    ...known.filter(({ installed, hidden }) => installed && !hidden).map(({ id, name }) => ({ id, name, kind: id })),
    ...custom.map(({ id, name }) => ({ id, name, kind: "other" as const })),
  ];
}

/** 左欄、專案頁與終端機卡共用的動作，由 App 提供。`project` 是專案的路徑。 */
export interface AgentActions extends AgentsHandle {
  /** 正在哪個專案開 agent；開好之前不能再開別的。 */
  starting: string | null;
  start: (project: string, start?: Start) => void;
  reopen: (project: string) => void;
  /** 使用者關掉了這些；`reopens` 是最後關掉的可以重新打開。`note` 說明沒有關掉的。 */
  closed: (project: string, rows: Row[], reopens: boolean, note?: string) => void;
}

export function useAgents(): AgentsHandle {
  const [list, setList] = useState<AgentList | null>(null);
  const showError = useShowError();
  /** 改過幾次。重讀的回應可能比較晚到，不能蓋掉剛改的。 */
  const changes = useRef(0);
  const change = useCallback(
    (action: Promise<AgentList>) =>
      action.then(
        (next) => {
          changes.current += 1;
          setList(next);
          return true;
        },
        (reason) => {
          showError(reason);
          return false;
        },
      ),
    [showError],
  );
  const refresh = useCallback(
    (recheck: boolean) => {
      const before = changes.current;
      invoke<AgentList>("list_agents", { recheck }).then((next) => {
        if (changes.current === before) setList(next);
      }, showError);
    },
    [showError],
  );
  useEffect(() => refresh(false), [refresh]);
  return { list, refresh, change };
}
