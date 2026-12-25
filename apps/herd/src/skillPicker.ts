// 技能跳窗的資料與送出。技能、對象與會送出的文字由 panelRules.ts 決定；掃技能的欄位見 apps/herd/core/src/skills.rs。
import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useI18n } from "@speclink/ui";

import { startProblem, type StartError } from "./agents";
import type { AgentId, Project, Row } from "./herdState";
import type { useLauncher } from "./launcher";
import type { About, FoundSkill, NewPlan, Order } from "./panelRules";
import type { SpeclinkStatus } from "./speclink";
import type { WorkHandle } from "./work";

/** 打開時先選好的內容。 */
export interface Preset {
  skill?: string;
  targets?: About[];
  /** 搭配這個 agent 在做的，不看 `targets`。 */
  agent?: Row;
}

/** 對話框關閉後焦點要回到的地方。開著的期間可能換成別的時給函式，關閉時才問。 */
export type Opener = Element | null | (() => Element | null);

/** 打開技能跳窗。`opener` 由打開的地方說：Safari 點按鈕不會給它焦點。 */
export type OpenSkills = (preset: Preset, opener: Opener) => void;

/** 打開著的技能跳窗。 */
export interface PickerRequest extends Preset {
  project: string;
  /** 把焦點還給打開它的地方。 */
  restoreFocus: () => void;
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

/** 開了之後要由使用者說明的技能。 */
const NEEDS_USER = ["discuss", "improve"];

/** 要輪流開的：各自要建 worktree，前一個建好才開下一個。不到兩個時不必等。 */
export function inTurns(plans: NewPlan[]): NewPlan[] {
  const some = plans.filter(({ work }) => work.skill === "apply-with-worktree");
  return some.length > 1 ? some : [];
}

/** 開新的 agent 會做的事；`follow` 是主區換到它的終端機，`own` 是使用者自己的技能。 */
export type Outgoing = { kind: "open"; plans: NewPlan[]; follow: boolean } | { kind: "own"; agent: AgentId; text: string };

/** 沒有放進輸入區，或沒有全部開起來。 */
export interface Refusal {
  title: string;
  /** 原因；缺少技能時由 `missing` 說明。 */
  reason?: string;
  missing?: AgentId;
  /** 還沒開的，從沒有開起來的那一個算起。 */
  left: NewPlan[];
}

export type Launcher = Pick<ReturnType<typeof useLauncher>, "launchAndEnter" | "enter">;

/** 照跳窗裡選好的開新的 agent。都開好時回傳 null。 */
export function useDeliver({ path }: Project, work: WorkHandle, launcher: Launcher) {
  const { t } = useI18n();

  const refused = (error: StartError, title: string, left: NewPlan[] = []): Refusal =>
    error.kind === "skillMissing" ? { title, missing: error.agent, left } : { title, reason: t(startProblem(error)), left };
  const notOpened = (error: StartError | undefined, { work }: NewPlan, left: NewPlan[]): Refusal => {
    const name = work.change ?? work.discussion;
    const title = name ? t("all.stopped.notOpened").replace("{name}", name) : t("start.gone");
    return refused(error ?? { kind: "failed", reason: "work.opening" }, title, left);
  };

  return async (out: Outgoing): Promise<Refusal | null> => {
    if (out.kind === "own") {
      const error = await launcher.launchAndEnter(path, { agent: out.agent, prompt: out.text });
      return error && refused(error, t("start.gone"));
    }
    const turns = inTurns(out.plans);
    const atOnce = out.plans.filter((plan) => !turns.includes(plan));
    for (const [index, plan] of atOnce.entries()) {
      const { address, error } = await work.launch(path, plan);
      if (!address) return notOpened(error, plan, [...atOnce.slice(index), ...turns]);
      if (out.follow) launcher.enter(path, address);
    }
    if (turns.length === 0) return null;
    // 只等第一個開好，之後由看板上的說明接手。
    const { address, error } = await work.launchAll(path, turns);
    if (address) return null;
    work.dismissAll(path);
    return notOpened(error, turns[0], turns);
  };
}

/** `order` 換成按下「開新的」要做的事。 */
export const outgoingOf = (order: Extract<Order, { kind: "open" }>, skill: string): Outgoing => ({ ...order, follow: NEEDS_USER.includes(skill) });
