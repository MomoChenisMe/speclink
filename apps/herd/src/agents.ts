// 開、關、重新打開 agent，讀它的畫面與傳一句話給它。欄位的意義見 apps/herd/core/src 的 launch.rs、close.rs、
// lib.rs（`CardLines`）與 link.rs（`SendError`）。
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import type { Agent, AgentId, Row } from "./herdState";
import { useModels, type ModelChoice, type ModelsHandle } from "./models";
import type { StepWork } from "./panelRules";
import { useShowError } from "./showError";
import { colors } from "./terminal/palette";

/** 支援的 agent；名稱在介面字典的 `agent.<id>`。 */
export interface KnownAgent extends ModelChoice {
  id: AgentId;
  installed: boolean;
  /** 安裝說明的網址。 */
  install: string;
  /** 技能名稱的前綴，例如 `/speclink-`；沒有技能的是 null。 */
  skills: string | null;
  hidden: boolean;
  /** 接受的思考程度，由低到高。 */
  efforts: string[];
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
  /** 在哪裡開；沒有寫時是專案的主資料夾。 */
  folder?: string;
  /** 交給它的工作，開的時候就貼上標籤。 */
  work?: StepWork;
}

/** 專案裡沒有這種 agent 的 Speclink 技能。 */
export type SkillMissing = { kind: "skillMissing"; agent: AgentId };

export type StartError =
  | { kind: "folderMissing" | "notInstalled" | "notConnected" }
  | SkillMissing
  | { kind: "failed"; reason: string };

/** 沒有開起來的原因，介面字典的鍵或原文；缺少技能的要另外說明怎麼裝。 */
export const startProblem = (error: Exclude<StartError, SkillMissing>) =>
  error.kind === "failed" ? error.reason : error.kind === "notInstalled" ? "install.title" : `start.${error.kind}`;

export type Closed = { address: string } & (
  | { outcome: "closed"; reopens: boolean }
  | { outcome: "needsConfirm"; children: number }
  | { outcome: "changed" }
  | { outcome: "failed"; reason: string }
);

/** 一個終端機目前畫面的最後幾行；讀不到時是 null。 */
export interface CardLines {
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
  /** 剛開好的是不是一開就以錯誤結束了；3 秒後才回答。 */
  failedToStart: (address: string) => invoke<boolean>("failed_to_start", { address }),
  /** `confirmed` 是使用者看過提醒、又按了一次。 */
  close: (rows: Row[], confirmed: boolean) =>
    invoke<Closed[]>("close_agents", {
      terminals: rows.map(({ address, state }) => ({ address, seenState: state })),
      confirmed,
    }),
  cards: (addresses: string[]) => invoke<CardLines[]>("read_cards", { addresses }),
  /** 傳一句話。使用者正在那裡打字時，hc 會等他打完，最久一分鐘。 */
  send: (address: string, text: string) => invoke<void>("send_text", { address, text }),
  setDefault: (agent: string) => invoke<AgentList>("set_default_agent", { agent }),
  setHidden: (agent: AgentId, hidden: boolean) => invoke<AgentList>("set_agent_hidden", { agent, hidden }),
  setModel: (agent: AgentId, choice: ModelChoice) => invoke<AgentList>("set_agent_model", { agent, ...choice }),
  addCustom: (name: string, command: string) => invoke<AgentList>("add_custom_agent", { name, command }),
  removeCustom: (agent: string) => invoke<AgentList>("remove_custom_agent", { agent }),
};

export interface AgentsHandle extends ModelsHandle {
  /** 還沒讀到時是 null。 */
  list: AgentList | null;
  /** `recheck` 時重新找一次裝了哪些 agent。 */
  refresh: (recheck: boolean) => void;
  /** 改設定，並換成改過的清單；失敗時說明原因。前面改的都存好才開始。回傳有沒有成功。 */
  change: (action: () => Promise<AgentList>) => Promise<boolean>;
  /** 換預設的；沒有存好時說明原因，並恢復成原本的。 */
  setDefault: (agent: string) => void;
  /** 換這種 agent 的模型與思考程度，之後開的都用它；沒有存好時 reject 原因，並恢復成原本的。 */
  setModel: (agent: AgentId, choice: ModelChoice) => Promise<void>;
  /** 等改過的都存好，或確定存不起來。 */
  choicesSaved: () => Promise<void>;
}

/** 使用者沒有說用哪一種時：預設的，其次是裝了、沒有隱藏的，都沒有時是第一個。 */
export const pickAgent = <One extends KnownAgent>(some: One[], usual: string | null): One | undefined =>
  some.find(({ id }) => id === usual) ?? some.find(({ installed, hidden }) => installed && !hidden) ?? some[0];

/** 選單列得出來的 agent：裝了、沒有隱藏的，加上自己加的。 */
export function offered(
  { agents: known, custom }: AgentList,
  t: (key: string) => string,
): (Pick<CustomAgent, "id" | "name"> & { kind: Agent })[] {
  return [
    ...known
      .filter(({ installed, hidden }) => installed && !hidden)
      .map(({ id }) => ({ id, name: t(`agent.${id}`), kind: id })),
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
  const saving = useRef<Promise<void>>(Promise.resolve());
  /** 一次存一個：一起送出的話先後不一定，最後留下的可能不是最後改的。 */
  const save = useCallback((action: () => Promise<AgentList>) => {
    const saved = saving.current.then(action).then((next) => {
      changes.current += 1;
      setList(next);
    });
    saving.current = saved.catch(() => {});
    return saved;
  }, []);
  const change = useCallback(
    (action: () => Promise<AgentList>) =>
      save(action).then(
        () => true,
        (reason) => {
          showError(reason);
          return false;
        },
      ),
    [save, showError],
  );
  /** 選了、還沒存好的。先當成目前的選擇，才能接著選另一項。 */
  const [picked, setPicked] = useState<Partial<Record<AgentId, ModelChoice>>>({});
  const [usual, setUsual] = useState<Pick<AgentList, "default"> | null>(null);
  const setDefault = useCallback(
    (agent: string) => {
      const choice = { default: agent };
      setUsual(choice);
      void change(() => agents.setDefault(agent)).then(() => setUsual((now) => (now === choice ? null : now)));
    },
    [change],
  );
  const setModel = useCallback(
    (agent: AgentId, choice: ModelChoice) => {
      setPicked((all) => ({ ...all, [agent]: choice }));
      return save(() => agents.setModel(agent, choice)).finally(() =>
        setPicked((all) => (all[agent] === choice ? { ...all, [agent]: undefined } : all)),
      );
    },
    [save],
  );
  const choicesSaved = useCallback(() => saving.current, []);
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
  const shown = useMemo(
    () => list && { ...list, ...usual, agents: list.agents.map((agent) => ({ ...agent, ...picked[agent.id] })) },
    [list, usual, picked],
  );
  return { list: shown, refresh, change, setDefault, setModel, choicesSaved, ...useModels() };
}

/** 有人打開了指到某個 agent 的網址。 */
export function useAskedAgent(onAsk: (address: string) => void) {
  useEffect(() => {
    let live = true;
    const ask = (address: string | null) => {
      if (live && address) onAsk(address);
    };
    const listening = listen<string>("open-agent", ({ payload }) => {
      ask(payload);
      // 後端也記了同一個，領走才不會留到下次。
      void invoke("asked_agent");
    });
    // app 就是被那個網址打開的時候，事件比這裡開始聽還早。
    void listening.then(() => invoke<string | null>("asked_agent")).then(ask);
    return () => {
      live = false;
      void listening.then((stop) => stop());
    };
  }, [onAsk]);
}
