// 技能跳窗的資料與送出。技能、對象與會送出的文字由 panelRules.ts 決定；掃技能的欄位見 apps/herd/core/src/skills.rs。
import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useI18n } from "@speclink/ui";

import type { SkillMissing, StartError } from "./agents";
import type { AgentId, Project } from "./herdState";
import type { useLauncher } from "./launcher";
import type { About, FoundSkill, NewPlan, Order, SendPlan, StepWork } from "./panelRules";
import type { SpeclinkStatus } from "./speclink";
import { whyUnsent, type WorkError, type WorkHandle } from "./work";

/** 打開時先選好的內容。 */
export interface Preset {
  skill?: string;
  targets?: About[];
}

/** 打開技能跳窗。 */
export interface PickerRequest extends Preset {
  project: string;
  /** 關閉後焦點要回到哪裡。Safari 點按鈕不會給它焦點，所以由打開的地方說。 */
  opener: Element | null;
}

/** 一種 agent 在這個專案能用的技能。 */
export interface SkillScan {
  skills: FoundSkill[];
  /** 找過的位置。 */
  folders: string[];
  /** 讀不懂、沒有列出來的有幾個。 */
  failed: number;
}

/** `problem` 是整個掃不了的原因；這時不知道有沒有哪個技能。 */
export type Scanned = SkillScan & { problem?: string };

/** 這種 agent 的技能；還沒掃完時是 null。同一種只掃一次，`agent` 是 null 時不掃。 */
export function useSkillScan(project: string, agent: AgentId | null): Scanned | null {
  const [scans, setScans] = useState<Partial<Record<AgentId, Scanned>>>({});
  const asked = useRef(new Set<AgentId>());
  useEffect(() => {
    if (agent === null || asked.current.has(agent)) return;
    asked.current.add(agent);
    const show = (scan: Scanned) => setScans((all) => ({ ...all, [agent]: scan }));
    invoke<SkillScan>("read_skills", { project, agent }).then(show, (reason) =>
      show({ skills: [], folders: [], failed: 0, problem: String(reason) }),
    );
  }, [project, agent]);
  return (agent && scans[agent]) ?? null;
}

/** 專案裡有這種 agent 的這個 Speclink 技能；接著做兩個的要兩個都有。看的位置和後端送出前的檢查相同。 */
export function hasSpeclinkSkill({ skills }: SkillScan, { tools }: SpeclinkStatus, agent: AgentId, skill: string): boolean {
  const folder = tools.find(({ id }) => id === agent)?.folder;
  const has = (name: string) => skills.some(({ path }) => path === `${folder}/speclink-${name}`);
  return skill.split("+").every(has);
}

/** 開了之後要由使用者說明的技能，主區換到它的終端機。 */
const NEEDS_USER = ["discuss", "improve"];
export const needsUser = (skill: string) => NEEDS_USER.includes(skill);

/** 按下送出會做的事；`work` 是 null 時是使用者自己的技能。 */
export type Outgoing =
  | { kind: "open"; plans: NewPlan[]; follow: boolean }
  | { kind: "own"; agent: AgentId; text: string }
  | (Pick<SendPlan, "kind" | "address" | "text"> & { work: StepWork | null });

/** 沒有全部送出。 */
export interface Refusal {
  title: string;
  /** 原因；缺少技能時由 `missing` 說明。 */
  reason?: string;
  missing?: AgentId;
  /** 還沒開的，從沒有開起來的那一個算起。 */
  left: NewPlan[];
}

type Launcher = Pick<ReturnType<typeof useLauncher>, "launch">;

/** 送出跳窗裡選好的。都送出時回傳 null。 */
export function useDeliver({ path }: Project, work: WorkHandle, launcher: Launcher) {
  const { t } = useI18n();

  const refused = (error: Exclude<StartError, SkillMissing> | SkillMissing, title: string, left: NewPlan[] = []): Refusal => {
    if (error.kind === "skillMissing") return { title, missing: error.agent, left };
    const key = error.kind === "failed" ? error.reason : error.kind === "notInstalled" ? "install.title" : `start.${error.kind}`;
    return { title, reason: t(key), left };
  };
  const notOpened = (error: StartError | undefined, { work }: NewPlan, left: NewPlan[]): Refusal => {
    const name = work.change ?? work.discussion;
    const title = name ? t("all.stopped.notOpened").replace("{name}", name) : t("start.gone");
    return refused(error ?? { kind: "failed", reason: "work.opening" }, title, left);
  };
  const notSent = (error: WorkError, address: string): Refusal => {
    const title = t("picker.notSent").replace("{address}", address);
    return error.kind === "skillMissing" ? refused(error, title) : { title, reason: whyUnsent(error, address, t), left: [] };
  };

  return async (out: Outgoing): Promise<Refusal | null> => {
    if (out.kind === "send") {
      const error = await work.deliver(path, out);
      return error && notSent(error, out.address);
    }
    if (out.kind === "own") {
      const error = await launcher.launch(path, { agent: out.agent, prompt: out.text });
      return error && refused(error, t("start.gone"));
    }
    const { plans, follow } = out;
    if (follow) {
      const [plan] = plans;
      const { agent, text, folder } = plan;
      const error = await launcher.launch(path, { agent, prompt: text, folder, work: plan.work });
      return error && notOpened(error, plan, plans);
    }
    // 各自要建 worktree 的，前一個建好才開下一個；第一個開好之後，由看板上的說明接手。
    if (plans.length > 1 && plans[0].work.skill === "apply-with-worktree") {
      const { address, error } = await work.launchAll(path, plans);
      if (address) return null;
      work.dismissAll(path);
      return notOpened(error, plans[0], plans);
    }
    for (const [index, plan] of plans.entries()) {
      const { address, error } = await work.launch(path, plan);
      if (!address) return notOpened(error, plan, plans.slice(index));
    }
    return null;
  };
}

/** `order` 換成按下送出要做的事；不能送出時是 null。 */
export const outgoingOf = (order: Order, skill: string): Outgoing | null => {
  if (order.kind === "none") return null;
  return order.kind === "open" ? { ...order, follow: needsUser(skill) } : order;
};
