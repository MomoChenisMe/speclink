// 從看板把工作交給 agent。要做什麼、交給誰由 panelRules.ts 決定；欄位的意義見 apps/herd/core/src 的 work.rs 與 flockbell.rs。
import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { changeStage, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { agents, type AgentsHandle, type SendError, type SkillMissing, type Start, type StartError } from "./agents";
import type { Board } from "./board";
import type { HerdState, Row } from "./herdState";
import type { useLauncher } from "./launcher";
import { isBusy, type About, type NewPlan, type Plan, type StepWork, type WorkRules } from "./panelRules";

type Translate = (key: string) => string;
type SendPlan = Extract<Plan, { kind: "send" }>;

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
  /** 開好滿 3 秒，已經看過它有沒有一開就結束。 */
  checked: boolean;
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

/** 交給 agent 寫的那一刀；開好之前 `address` 是 null。 */
interface GivenCut {
  cut: string;
  address: string | null;
}

const keyOf = (project: string, { change, discussion }: About) => JSON.stringify([project, change, discussion]);

export function useWork(
  { projects, connection, reading }: HerdState,
  { modelsSaved }: AgentsHandle,
  { watch, explain }: Pick<ReturnType<typeof useLauncher>, "watch" | "explain">,
) {
  const { t } = useI18n();
  const [openings, setOpenings] = useState<Opening[]>([]);
  /** 剛送出下一步的 agent。 */
  const [sent, setSent] = useState<string[]>([]);
  /** 以專案為鍵；停下來的留著，讓使用者看原因。 */
  const [batches, setBatches] = useState<Record<string, Batch | undefined>>({});
  /** 每場討論正在寫的是哪一刀；沒有在寫，或交出去的是整場討論時沒有。 */
  const [cuts, setCuts] = useState<Record<string, GivenCut | undefined>>({});
  const setCut = (key: string, given?: GivenCut) => setCuts((all) => ({ ...all, [key]: given }));
  /** 已經按下的。畫面還沒更新時，使用者可能又按了一次。 */
  const held = useRef(new Set<string>());
  /** 左欄是最新的。斷線時清單是空的，不能拿來判斷什麼不見了。 */
  const isLive = connection.state === "connected" && !reading;
  const rowOf = (address: string | null) => projects.flatMap(({ rows }) => rows).find((row) => row.address === address);
  /** 左欄認得出是 agent 了；登入的 shell 載入完之前還是一般終端機。剛起來還沒回報狀態時再等一下，不急著說看不出來。 */
  const hasArrived = ({ address, checked }: Opening) => {
    const row = rowOf(address);
    return row !== undefined && row.agent !== "terminal" && (row.state !== null || checked);
  };

  useEffect(() => {
    // 出現了，或已經結束的，才能再開一次。
    const over = openings.filter((one) => one.checked && (hasArrived(one) || (isLive && !rowOf(one.address))));
    if (over.length === 0) return;
    for (const { key } of over) held.current.delete(key);
    setOpenings((all) => all.filter((one) => !over.includes(one)));
  });
  useEffect(() => {
    if (!isLive) return;
    // 它停下來或結束之後就不再算數：同一個 agent 再開始寫時，不一定是同一刀。
    for (const [key, given] of Object.entries(cuts)) {
      if (!given?.address || openings.some(({ address }) => address === given.address)) continue;
      const row = rowOf(given.address);
      // agent 結束而終端機還在時，那一列變成一般終端機。
      const isOn = row && row.agent !== "terminal" && (row.state === null || isBusy(row) || sent.includes(row.address));
      if (!isOn) setCut(key);
    }
  });
  useEffect(() => {
    if (!isLive) return;
    // 移出清單的專案不再開後面的：隔很久再加回來時，不能自己接著開。
    for (const [project, batch] of Object.entries(batches)) {
      if (batch && !batch.stopped && !projects.some(({ path }) => path === project)) stopAll(project, "byUser");
    }
  });

  /** 開一個做這件事的 agent，主區不換；`cut` 是只寫這一刀。回傳它的編號；沒有開起來時說明原因，回傳 null。 */
  const start = async (project: string, { agent, text, folder, work }: NewPlan, cut?: string): Promise<string | null> => {
    const key = keyOf(project, work);
    if (held.current.has(key)) return null;
    held.current.add(key);
    setOpenings((all) => [...all, { key, project, work, address: null, checked: false }]);
    if (cut) setCut(key, { cut, address: null });
    const update = (change: Partial<Opening>) =>
      setOpenings((all) => all.map((one) => (one.key === key ? { ...one, ...change } : one)));
    const wanted: Start = { agent, prompt: text, folder, work };
    try {
      await modelsSaved();
      const address = await agents.start(project, wanted);
      update({ address });
      if (cut) setCut(key, { cut, address });
      void watch(address, wanted).then(() => update({ checked: true }));
      return address;
    } catch (error) {
      held.current.delete(key);
      setOpenings((all) => all.filter((one) => one.key !== key));
      if (cut) setCut(key);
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
  /** 還沒停下來的那一批裡，從 `from` 個之後的。 */
  const queued = (project: string, from: number): StepWork[] => {
    const batch = batches[project];
    return batch && !batch.stopped ? batch.plans.slice(batch.at + from).map(({ work }) => work) : [];
  };

  /** 不再開後面的；已經開的不關。 */
  const stopAll = (project: string, stopped: StopReason) =>
    setBatches((all) => ({ ...all, [project]: all[project] && { ...all[project], stopped } }));

  /** 送給正在做的 agent；`label` 是使用者按的那一項，`cut` 是只寫這一刀。 */
  const send = async (project: string, { address, text, work }: SendPlan, label: string, cut?: string) => {
    const key = keyOf(project, work);
    if (held.current.has(address)) return;
    held.current.add(address);
    setSent((all) => [...all, address]);
    if (cut) setCut(key, { cut, address });
    const release = () => {
      held.current.delete(address);
      setSent((all) => all.filter((one) => one !== address));
    };
    try {
      await invoke<void>("send_work", { project, address, text, work });
      setTimeout(release, STARTS_WITHIN_MS);
    } catch (reason) {
      release();
      if (cut) setCut(key);
      const error = reason as WorkError;
      if (error.kind === "skillMissing") return explain(project, error);
      const why = error.kind === "failed" ? error.reason : error.kind === "blocked" ? "card.waiting" : "work.becameBusy";
      toast.error(t("work.notSent").replace("{address}", address).replace("{step}", label), {
        description: t(why).replace("{address}", address),
      });
    }
  };

  return {
    /** 這個專案裡已經有人要做、左欄還看不到 agent 的：正在開的，與整批裡排著的。 */
    coming: (project: string): StepWork[] => {
      const opening = openings.filter((one) => one.project === project && !hasArrived(one));
      return [...opening.map(({ work }) => work), ...queued(project, 0)];
    },
    /** 正在開的 agent 要做的技能；沒有在開，或已經出現在左欄時是 null。 */
    opening: (project: string, about: About): string | null => {
      const key = keyOf(project, about);
      return openings.find((one) => one.key === key && !hasArrived(one))?.work.skill ?? null;
    },
    /** 排在整批裡，還沒輪到它。 */
    isQueued: (project: string, { change }: About) =>
      change !== undefined && queued(project, 1).some((work) => work.change === change),
    /** 剛送出，還不知道它有沒有開始做。 */
    isSent: (address: string) => sent.includes(address),
    /** 這場討論正在寫哪一刀、交給了誰；沒有在寫，或不知道是哪一刀時是 null。 */
    givenCut: (project: string, discussion: string): GivenCut | null => cuts[keyOf(project, { discussion })] ?? null,
    /** `cut` 是只寫這一刀的提案。 */
    run: (project: string, plan: Plan, label: string, cut?: string) => {
      if (plan.kind === "new") void start(project, plan, cut);
      if (plan.kind === "send") void send(project, plan, label, cut);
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
    stopAll,
    /** 收起停下來的說明。 */
    dismissAll: (project: string) => setBatches((all) => ({ ...all, [project]: undefined })),
    isLive,
    /** 出現過，現在不在左欄。 */
    hasEnded: (address: string) => isLive && !rowOf(address) && !openings.some((one) => one.address === address),
  };
}

export type WorkHandle = ReturnType<typeof useWork>;
