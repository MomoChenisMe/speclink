// 從看板把工作交給 agent。要做什麼、交給誰由 panelRules.ts 決定；欄位的意義見 apps/herd/core/src 的 work.rs 與 flockbell.rs。
import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { changeStage, useI18n, type ChangeItem } from "@speclink/ui";
import { toast } from "sonner";

import { agents, type AgentsHandle, type SendError, type SkillMissing, type Start, type StartError } from "./agents";
import type { Board } from "./board";
import type { HerdState, Row } from "./herdState";
import type { useLauncher } from "./launcher";
import {
  changeAgents,
  discussionAgents,
  isBusy,
  isFree,
  isTest,
  type About,
  type DiscussionBrief,
  type NewPlan,
  type Plan,
  type Reason,
  type SendPlan,
  type StepWork,
  type WorkRules,
} from "./panelRules";

type Translate = (key: string) => string;

/** 沒有送給現有的 agent 的原因；`busy` 是它開始做別的事了。 */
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

/** 標記了變更或討論：左欄要寫出它做到哪裡，所以跟著它的專案。 */
export const isFollowed = (row: Row) => isMarked(row) || (row.agent !== "terminal" && row.work.discussion !== null);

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

/** 終端機旁邊看的那一個。 */
export type WorkItem<Talk = DiscussionBrief> = { change: ChangeItem; discussion?: never } | { change?: never; discussion: Talk };

/** 一項工作現在誰在做，與能交出去的步驟。 */
export function stepsFor(rules: WorkRules, { change, discussion }: WorkItem, rows: Row[]) {
  const agents = change ? changeAgents(change, rows) : discussionAgents(discussion, rows);
  const steps = change ? rules.steps(change) : rules.discussion(discussion);
  const plan = steps.next?.plan;
  const target = plan?.kind === "busy" || plan?.kind === "send" ? plan.address : null;
  const about: About = change ? { change: change.name } : { discussion: discussion.slug };
  /** 只寫一個時寫誰：下一步會送給的那一個，其次是最早開的。下一步可能要交給還沒在做的，那一個不算。 */
  const worker: Row | undefined = agents.find(({ address }) => address === target) ?? agents[0];
  return {
    about,
    agents,
    steps,
    start: change ? rules.start(change) : null,
    worker,
  };
}

/** `doer` 手上的做完之後接什麼，是介面字典的鍵；封存之後，和提案都寫好的討論，沒有下一步，是 null。 */
export function nextAfter(rules: WorkRules, { change, discussion }: WorkItem, doer: Row): string | null {
  const { skill } = doer.work;
  const proposes = discussion !== undefined && rules.discussion(discussion).next !== null;
  // 提案寫好之後，由使用者決定什麼時候開工；停下來時討論還有提案要寫的，先寫完。
  if (skill === "speclink-propose") return proposes && isFree(doer) ? "step.propose" : "work.start";
  if (!change) return proposes ? "step.propose" : null;
  const next = rules.after(change, skill);
  if (next === "apply" && changeStage(change) === "proposed") return "work.start";
  return next && `step.${next}`;
}

/** 送出後過這麼久它還沒開始做，就可以再按一次。 */
const STARTS_WITHIN_MS = 5000;
/** 新開的 agent 要先啟動，過這麼久還沒開始做才當成停下來。 */
const BEGINS_WITHIN_MS = 30000;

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

/** 剛送出的一步。 */
type Sent = Pick<SendPlan, "address" | "work" | "isUnmarked"> & { project: string };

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

/** 只做技能的一部分：提案的一刀，或手冊的一頁（檔名）。`page` 是 null 時寫整份手冊。 */
type Part = { cut: string; page?: never } | { cut?: never; page: string | null };

/** 交給 agent 寫的那一部分，寫完或停下來就不再記得；開好之前 `address` 是 null。 */
type Given = Part & {
  /** 同一件事只記最近一次。 */
  key: string;
  project: string;
  address: string | null;
  /** 新開的、還沒看過它開始做：這時閒著不是停下來。 */
  isNew: boolean;
};

/** 在寫手冊的 agent。`page` 是哪一頁的檔名；整份都寫，或不知道是哪一頁時是 null。 */
type ManualWriter = Pick<Given, "page" | "address">;

/** 開一個 agent 的結果。`error` 是沒有開起來的原因；同一件事已經在開時，兩個都沒有。 */
export interface Opened {
  address: string | null;
  error?: StartError;
}

/** 同一個變更同時只開一個 agent 來做；代測的不算在做它，每一項各開一個。 */
const keyOf = (project: string, { change, discussion, check }: StepWork) =>
  JSON.stringify([project, change, discussion, isTest({ check }) ? check : null]);

/** 同一頁手冊同時只開一個 agent 來寫。 */
const pageKey = (project: string, page: string | null) => JSON.stringify([project, "manual", page]);

/** 沒有送給 `address` 的原因，不含缺少技能的。 */
function whyUnsent(error: Exclude<WorkError, SkillMissing>, address: string, t: Translate): string {
  const why = error.kind === "failed" ? error.reason : error.kind === "blocked" ? "card.waiting" : "work.becameBusy";
  return t(why).replace("{address}", address);
}

export function useWork(
  { projects, connection, reading }: HerdState,
  { choicesSaved }: AgentsHandle,
  { watch, explain }: Pick<ReturnType<typeof useLauncher>, "watch" | "explain">,
) {
  const { t } = useI18n();
  const [openings, setOpenings] = useState<Opening[]>([]);
  /** 剛送出的，還不知道收到的 agent 有沒有開始做。 */
  const [sent, setSent] = useState<Sent[]>([]);
  const isSent = (address: string) => sent.some((one) => one.address === address);
  /** 以專案為鍵；停下來的留著，讓使用者看原因。 */
  const [batches, setBatches] = useState<Record<string, Batch | undefined>>({});
  /** 正在寫的提案與手冊；交出去的是整場討論時沒有。 */
  const [given, setGiven] = useState<Given[]>([]);
  const forget = (key: string) => setGiven((all) => all.filter((one) => one.key !== key));
  const remember = (next: Given) => setGiven((all) => [...all.filter(({ key }) => key !== next.key), next]);
  /** 已經按下的。畫面還沒更新時，使用者可能又按了一次。 */
  const held = useRef(new Set<string>());
  /** 開過幾個沒有對象的。 */
  const unnamed = useRef(0);
  const isConnected = connection.state === "connected";
  /** 左欄是最新的。斷線時清單是空的，不能拿來判斷什麼不見了。 */
  const isLive = isConnected && !reading;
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
  /** 交給它的還沒開始，或還在做。 */
  const isOn = ({ address, isNew }: Given) => {
    if (!address || openings.some((one) => one.address === address)) return true;
    const row = rowOf(address);
    // agent 結束而終端機還在時，那一列變成一般終端機。
    if (row === undefined || row.agent === "terminal") return false;
    return row.state === null || isBusy(row) || isSent(address) || (isNew && row.state === "idle");
  };
  /** 開始做了，或等太久了：之後閒著就是停下來。 */
  const settle = (begun: (one: Given) => boolean) =>
    setGiven((all) => all.map((one) => (one.isNew && begun(one) ? { ...one, isNew: false } : one)));
  useEffect(() => {
    if (!isLive) return;
    // 它停下來或結束之後就不再算數：同一個 agent 再開始寫時，不一定是同一刀或同一頁。
    const over = given.filter((one) => !isOn(one));
    if (over.length > 0) setGiven((all) => all.filter((one) => !over.includes(one)));
    const hasBegun = ({ address }: Given) => {
      const row = rowOf(address);
      return row !== undefined && isBusy(row);
    };
    if (given.some((one) => one.isNew && hasBegun(one))) settle(hasBegun);
  });
  useEffect(() => {
    if (!isLive) return;
    // 移出清單的專案不再開後面的：隔很久再加回來時，不能自己接著開。
    for (const [project, batch] of Object.entries(batches)) {
      if (batch && !batch.stopped && !projects.some(({ path }) => path === project)) stopAll(project, "byUser");
    }
  });

  /** 開一個做這件事的 agent，主區不換；`part` 是只寫其中一部分。 */
  const launch = async (project: string, { agent, text, folder, work }: NewPlan, part?: Part): Promise<Opened> => {
    // 用在整個專案的技能可以同時做好幾個，不算同一件事；手冊的同一頁才算。
    const isNamed = work.change !== undefined || work.discussion !== undefined;
    const isPage = part?.page !== undefined;
    const key = isNamed ? keyOf(project, work) : isPage ? pageKey(project, part.page) : `${project} ${++unnamed.current}`;
    if (held.current.has(key)) return { address: null };
    held.current.add(key);
    setOpenings((all) => [...all, { key, project, work, address: null, checked: false }]);
    const give = (address: string | null) => part && remember({ ...part, key, project, address, isNew: true });
    give(null);
    const update = (change: Partial<Opening>) =>
      setOpenings((all) => all.map((one) => (one.key === key ? { ...one, ...change } : one)));
    const wanted: Start = { agent, prompt: text, folder, work };
    try {
      await choicesSaved();
      const address = await agents.start(project, wanted);
      update({ address });
      give(address);
      if (part) setTimeout(() => settle((one) => one.address === address), BEGINS_WITHIN_MS);
      void watch(address, wanted).then(() => update({ checked: true }));
      return { address };
    } catch (error) {
      held.current.delete(key);
      setOpenings((all) => all.filter((one) => one.key !== key));
      if (part) forget(key);
      return { address: null, error: error as StartError };
    }
  };
  /** 沒有開起來時說明原因；回傳有沒有開起來。 */
  const report = (project: string) => ({ address, error }: Opened) => {
    if (error) explain(project, error);
    return address !== null;
  };

  /** 開整批裡輪到的那一個。 */
  const open = async (project: string, batch: Batch): Promise<Opened> => {
    setBatches((all) => ({ ...all, [project]: batch }));
    const opened = await launch(project, batch.plans[batch.at]);
    const { address } = opened;
    const next: Batch = address ? { ...batch, address } : { ...batch, stopped: "notOpened" };
    // 開的時候使用者可能按了「停止」。
    setBatches((all) => (all[project] === batch ? { ...all, [project]: next } : all));
    return opened;
  };
  const launchAll = (project: string, plans: NewPlan[]) => open(project, { plans, at: 0, address: null, stopped: null });
  /** 還沒停下來的那一批裡，從 `from` 個之後的。 */
  const queued = (project: string, from: number): StepWork[] => {
    const batch = batches[project];
    return batch && !batch.stopped ? batch.plans.slice(batch.at + from).map(({ work }) => work) : [];
  };

  /** 剛送給還沒標記的 agent、標籤還沒出現的。 */
  const unseen = (project: string) =>
    sent.filter((one) => {
      const row = rowOf(one.address);
      return one.project === project && one.isUnmarked && !(row && isFollowed(row));
    });

  /** 不再開後面的；已經開的不關。 */
  const stopAll = (project: string, stopped: StopReason) =>
    setBatches((all) => ({ ...all, [project]: all[project] && { ...all[project], stopped } }));

  /** 送給現有的 agent；回傳沒有送出的原因。`cut` 是只寫這一刀。 */
  const deliver = async (project: string, { address, text, work, isUnmarked }: SendPlan, cut?: string): Promise<WorkError | null> => {
    const key = keyOf(project, work);
    held.current.add(address);
    setSent((all) => [...all, { address, project, work, isUnmarked }]);
    if (cut) remember({ cut, key, project, address, isNew: false });
    const release = () => {
      held.current.delete(address);
      setSent((all) => all.filter((one) => one.address !== address));
    };
    try {
      await invoke<void>("send_work", { project, address, text, work });
      setTimeout(release, STARTS_WITHIN_MS);
      return null;
    } catch (reason) {
      release();
      if (cut) forget(key);
      return reason as WorkError;
    }
  };
  /** `label` 是使用者按的那一項，`cut` 是只寫這一刀。回傳有沒有送出。 */
  const send = async (project: string, plan: SendPlan, label: string, cut?: string): Promise<boolean> => {
    // 剛送出的還沒開始，連按兩次不必說明。
    if (held.current.has(plan.address)) return false;
    const error = await deliver(project, plan, cut);
    if (!error) return true;
    if (error.kind === "skillMissing") {
      explain(project, error);
    } else {
      const title = t("work.notSent").replace("{address}", plan.address).replace("{step}", label);
      toast.error(title, { description: whyUnsent(error, plan.address, t) });
    }
    return false;
  };

  return {
    /** 這個專案裡已經有人要做、左欄還看不出是誰的：正在開的、剛送出的，與整批裡排著的。 */
    coming: (project: string): StepWork[] => {
      const opening = openings.filter((one) => one.project === project && !hasArrived(one));
      return [...[...opening, ...unseen(project)].map(({ work }) => work), ...queued(project, 0)];
    },
    /** 有人要做這一個了，左欄還看不出是誰：正在開、剛送出，或排在整批裡還沒輪到。都不是時是 null。 */
    pending: (project: string, about: About): Reason | null => {
      const key = keyOf(project, about);
      const opening = openings.find((one) => one.key === key && !hasArrived(one));
      if (opening) return { key: opening.work.skill?.startsWith("apply") ? "work.starting" : "work.opening" };
      const taker = unseen(project).find(({ work }) => keyOf(project, work) === key);
      if (taker) return { key: "work.justSent", name: taker.address };
      const { change } = about;
      return change !== undefined && queued(project, 1).some((work) => work.change === change) ? { key: "work.queued" } : null;
    },
    /** 正在開處理這一項手動任務的 agent，左欄還看不到它。`check` 是標籤的值。 */
    isOpeningFor: (project: string, check: string) =>
      openings.some((one) => one.project === project && one.work.check === check && !hasArrived(one)),
    /** 剛送出，還不知道它有沒有開始做。 */
    isSent,
    /** 剛開好或剛送出：這時閒著是還沒開始做，不是做完了。 */
    isStarting: (address: string) => isSent(address) || openings.some((one) => one.address === address),
    /** 這場討論正在寫哪一刀、交給了誰；沒有在寫，或不知道是哪一刀時是 null。 */
    givenCut: (project: string, discussion: string) => {
      const key = keyOf(project, { discussion });
      return given.find((one): one is Given & { cut: string } => one.cut !== undefined && one.key === key) ?? null;
    },
    /** 這個專案裡正在寫手冊的。 */
    manualWriters: (project: string): ManualWriter[] => {
      const known = given.filter((one) => one.project === project && one.page !== undefined);
      const { rows = [] } = projects.find(({ path }) => path === project) ?? {};
      const others = rows.filter(
        (row) => row.agent !== "terminal" && row.work.skill === "speclink-manual" && isBusy(row) && !known.some(({ address }) => address === row.address),
      );
      return [...known, ...others.map(({ address }) => ({ page: null, address }))];
    },
    /** 開一個寫手冊的 agent，`page` 是 null 時寫整份；回傳沒有開起來的原因。 */
    writeManual: async (project: string, page: string | null, plan: NewPlan): Promise<StartError | null> =>
      (await launch(project, plan, { page })).error ?? null,
    /** `cut` 是只寫這一刀的提案。沒有做到時說明原因，並回傳 false。 */
    run: async (project: string, plan: Plan, label: string, cut?: string): Promise<boolean> => {
      if (plan.kind === "new") return launch(project, plan, cut ? { cut } : undefined).then(report(project));
      return plan.kind === "send" && send(project, plan, label, cut);
    },
    /** 和 `run` 相同，但由呼叫端說明沒有做到的原因。 */
    launch,
    explain,
    batch: (project: string): Batch | null => batches[project] ?? null,
    startAll: (project: string, plans: NewPlan[]) => void launchAll(project, plans).then(report(project)),
    /** 和 `startAll` 相同，但由呼叫端說明第一個沒有開起來的原因。 */
    launchAll,
    /** 輪到的建好了，開下一個；`isTaken` 是已經有 agent 在做的，跳過。 */
    startNext: (project: string, isTaken: (change: string) => boolean) => {
      const batch = batches[project]!;
      const at = batch.plans.findIndex(({ work }, index) => index > batch.at && !isTaken(work.change!));
      if (at < 0) setBatches((all) => ({ ...all, [project]: undefined }));
      else void open(project, { ...batch, at, address: null }).then(report(project));
    },
    stopAll,
    /** 收起停下來的說明。 */
    dismissAll: (project: string) => setBatches((all) => ({ ...all, [project]: undefined })),
    isConnected,
    isLive,
    /** 出現過，現在不在左欄。 */
    hasEnded: (address: string) => isLive && !rowOf(address) && !openings.some((one) => one.address === address),
  };
}

export type WorkHandle = ReturnType<typeof useWork>;
