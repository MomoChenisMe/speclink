// 從看板把工作交給 agent。要做什麼、交給誰由 panelRules.ts 決定；欄位的意義見 apps/herd/core/src 的 work.rs 與 flockbell.rs。
import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { changeStage, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { agents, type AgentsHandle, type SendError, type SkillMissing, type Start, type StartError } from "./agents";
import { setStartIn as saveStartIn, type StartIn } from "./appSettings";
import type { Board } from "./board";
import type { HerdState, Row } from "./herdState";
import type { useLauncher } from "./launcher";
import type { Plan, StepWork, WorkRules } from "./panelRules";
import { useShowError } from "./showError";

type Translate = (key: string) => string;
export type NewPlan = Extract<Plan, { kind: "new" }>;
type SendPlan = Extract<Plan, { kind: "send" }>;
/** 哪個變更或討論。 */
export type About = Omit<StepWork, "skill">;

/** 下一步沒有送出的原因；`busy` 是它開始做別的事了。 */
type WorkError = SendError | SkillMissing | { kind: "busy" };

/** 卡片上的那一顆下一步，與算出它時變更的樣子。 */
interface OfferedStep {
  address: string;
  change: string;
  stage: string;
  completed: number;
  total: number;
  label: string;
  text: string;
}

/** 這個專案每張卡片上的下一步，取代上一次給的；flockbell 會顯示它。 */
export const offerSteps = (project: string, steps: OfferedStep[]) => invoke<void>("offer_steps", { project, steps });

/** 一般終端機不算 agent，它的標籤不代表在做事。 */
export const isMarked = ({ agent, work }: Row) => agent !== "terminal" && work.change !== null;

/** 標記了變更的 agent 各自的下一步。在忙的也算，flockbell 等它閒下來才顯示。 */
export function stepsToOffer({ changes }: Board, rows: Row[], rules: WorkRules, t: Translate): OfferedStep[] {
  return rows.filter(isMarked).flatMap(({ address, work }) => {
    const change = changes.find(({ name }) => name === work.change);
    const next = change && rules.steps(change).next;
    if (!next || (next.plan.kind !== "send" && next.plan.kind !== "busy")) return [];
    const { plan } = next;
    // 同一個變更有好幾個 agent 在做時，只有會收到的那一個有。
    if (plan.address !== address || plan.text === null) return [];
    const { completedTasks: completed, totalTasks: total } = change;
    const label = t(`step.${next.skill}`);
    return [{ address, change: change.name, stage: changeStage(change), completed, total, label, text: plan.text }];
  });
}

/** 送出後過這麼久它還沒開始做，就可以再按一次。 */
const STARTS_WITHIN_MS = 5000;

/** 正在開的 agent。 */
interface Opening {
  key: string;
  project: string;
  work: StepWork;
  /** 還沒開好時是 null。 */
  address: string | null;
}

/** 整批開工停下來的原因：使用者按了「停止」、輪到的沒有開起來、還沒建好就結束了、等太久。 */
type StopReason = "byUser" | "notOpened" | "ended" | "late";

/** 整批開工：一個一個開，前一個建好 worktree 才開下一個。 */
export interface Batch {
  plans: NewPlan[];
  /** 輪到第幾個，從 0 開始。 */
  at: number;
  /** 輪到的那個 agent；還沒開好時是 null。 */
  address: string | null;
  stopped: StopReason | null;
}

const keyOf = (project: string, { change, discussion }: About) => JSON.stringify([project, change, discussion]);

export function useWork(
  { projects, connection, reading }: HerdState,
  { modelsSaved }: AgentsHandle,
  { watch, explain }: Pick<ReturnType<typeof useLauncher>, "watch" | "explain">,
  saved: StartIn,
) {
  const { t } = useI18n();
  const showError = useShowError();
  const [startIn, setStartIn] = useState(saved);
  const [openings, setOpenings] = useState<Opening[]>([]);
  /** 剛送出下一步的 agent。 */
  const [sent, setSent] = useState<string[]>([]);
  /** 以專案為鍵；停下來的留著，讓使用者看原因。 */
  const [batches, setBatches] = useState<Record<string, Batch | undefined>>({});
  /** 已經按下的。畫面還沒更新時，使用者可能又按了一次。 */
  const held = useRef(new Set<string>());
  const isListed = (address: string | null) =>
    projects.some(({ rows }) => rows.some((row) => row.address === address));

  /** 開一個做這件事的 agent，主區不換。回傳它的編號；沒有開起來時說明原因，回傳 null。 */
  const start = async (project: string, { agent, text, folder, work }: NewPlan): Promise<string | null> => {
    const key = keyOf(project, work);
    if (held.current.has(key)) return null;
    held.current.add(key);
    setOpenings((all) => [...all, { key, project, work, address: null }]);
    const release = () => {
      held.current.delete(key);
      setOpenings((all) => all.filter((one) => one.key !== key));
    };
    const wanted: Start = { agent, prompt: text, folder, work };
    try {
      await modelsSaved();
      const address = await agents.start(project, wanted);
      setOpenings((all) => all.map((one) => (one.key === key ? { ...one, address } : one)));
      void watch(address, wanted).then(release);
      return address;
    } catch (error) {
      release();
      explain(project, error as StartError);
      return null;
    }
  };

  /** 開整批裡輪到的那一個。 */
  const open = async (project: string, batch: Batch) => {
    setBatches((all) => ({ ...all, [project]: batch }));
    const address = await start(project, batch.plans[batch.at]);
    const next: Batch = address ? { ...batch, address } : { ...batch, stopped: "notOpened" };
    // 開的時候使用者可能按了「停止」。
    setBatches((all) => (all[project] === batch ? { ...all, [project]: next } : all));
  };
  /** 還沒停下來的那一批裡，從 `from` 個之後的變更。 */
  const queued = (project: string, from: number) => {
    const batch = batches[project];
    return batch && !batch.stopped ? batch.plans.slice(batch.at + from).flatMap(({ work }) => work.change ?? []) : [];
  };

  /** 送給正在做的 agent；`label` 是使用者按的那一項。 */
  const send = async (project: string, { address, text, work }: SendPlan, label: string) => {
    if (held.current.has(address)) return;
    held.current.add(address);
    setSent((all) => [...all, address]);
    const release = () => {
      held.current.delete(address);
      setSent((all) => all.filter((one) => one !== address));
    };
    try {
      await invoke<void>("send_work", { project, address, text, work });
      setTimeout(release, STARTS_WITHIN_MS);
    } catch (reason) {
      release();
      const error = reason as WorkError;
      if (error.kind === "skillMissing") return explain(project, error);
      const why = error.kind === "failed" ? error.reason : error.kind === "blocked" ? "card.waiting" : "work.becameBusy";
      toast.error(t("work.notSent").replace("{address}", address).replace("{step}", label), {
        description: t(why).replace("{address}", address),
      });
    }
  };

  return {
    startIn,
    chooseStartIn: async (value: StartIn) => {
      setStartIn(value);
      try {
        await saveStartIn(value);
      } catch (reason) {
        setStartIn((now) => (now === value ? startIn : now));
        showError(reason);
      }
    },
    /** 這個專案裡正在開 agent 來做的變更，和整批裡排著的，不能再開工一次。 */
    starting: (project: string): ReadonlySet<string> => {
      const here = openings.filter((one) => one.project === project);
      return new Set([...here.flatMap(({ work }) => work.change ?? []), ...queued(project, 0)]);
    },
    /** 正在開的 agent 要做的技能；沒有在開，或已經出現在清單上時是 null。 */
    opening: (project: string, about: About): string | null => {
      const key = keyOf(project, about);
      return openings.find((one) => one.key === key && !isListed(one.address))?.work.skill ?? null;
    },
    /** 排在整批裡，還沒輪到它。 */
    isQueued: (project: string, { change }: About) => change !== undefined && queued(project, 1).includes(change),
    /** 剛送出，還不知道它有沒有開始做。 */
    isSent: (address: string) => sent.includes(address),
    run: (project: string, plan: Plan, label: string) => {
      if (plan.kind === "new") void start(project, plan);
      if (plan.kind === "send") void send(project, plan, label);
    },
    batch: (project: string): Batch | null => batches[project] ?? null,
    startAll: (project: string, plans: NewPlan[]) => void open(project, { plans, at: 0, address: null, stopped: null }),
    /** 輪到的建好了，開下一個；`isTaken` 是已經有 agent 在做的，跳過。 */
    startNext: (project: string, isTaken: (change: string) => boolean) => {
      const batch = batches[project]!;
      const at = batch.plans.findIndex(({ work }, index) => index > batch.at && !isTaken(work.change!));
      if (at < 0) setBatches((all) => ({ ...all, [project]: undefined }));
      else void open(project, { ...batch, at, address: null });
    },
    /** 不再開後面的；已經開的不關。 */
    stopAll: (project: string, stopped: StopReason) =>
      setBatches((all) => ({ ...all, [project]: all[project] && { ...all[project], stopped } })),
    /** 收起停下來的說明。 */
    dismissAll: (project: string) => setBatches((all) => ({ ...all, [project]: undefined })),
    /** 出現過，現在不在清單上。斷線時清單是空的，不算。 */
    hasEnded: (address: string) =>
      connection.state === "connected" &&
      !reading &&
      !isListed(address) &&
      !openings.some((one) => one.address === address),
  };
}

export type WorkHandle = ReturnType<typeof useWork>;
