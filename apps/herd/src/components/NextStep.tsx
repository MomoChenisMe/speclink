import { useId, useRef, useState, type ReactNode } from "react";
import { Button, DropdownMenuItem, DropdownMenuSeparator, useI18n } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Project } from "../herdState";
import type { Plan, Reason, StartChoice, Steps } from "../panelRules";
import type { About, WorkHandle } from "../work";
import { CardMenu } from "./CardMenu";

/** 選單裡的說法和左欄的技能名稱不同的。 */
const IN_MENU: Record<string, string> = {
  "apply-with-worktree": "step.inWorktree",
  "archive+commit": "step.archive+commit",
  discuss: "step.discuss",
};

export const reasonText = ({ key, name }: Reason, t: (key: string) => string) => t(key).replace("{name}", name ?? "");

export interface NextStepProps {
  project: Project;
  work: WorkHandle;
  /** 這張卡片是哪個變更或討論。 */
  about: About;
  steps: Steps;
  /** 開工的做法；不能開工時沒有。 */
  start?: StartChoice[] | null;
  /** 沒有 agent 在做時，停下來的原因。 */
  waiting?: ReactNode;
  /** 選單裡技能以外的項目。 */
  children?: ReactNode;
}

/** 卡片上建議的那一顆、會交給誰，以及放其他技能的「⋯」。 */
export function NextStep({ project, work, about, steps: { next, others }, start, waiting, children }: NextStepProps) {
  const { path, rows } = project;
  const { t } = useI18n();
  const id = useId();
  /** 按了「開工」，正在選要在哪裡做。 */
  const [choosing, setChoosing] = useState(false);
  const cancelled = useRef(false);
  const opening = work.opening(path, about);
  /** 正在開，或排著等開工時的說明；這時不能再開別的來做它。 */
  const pending =
    opening !== null
      ? t(opening.startsWith("apply") ? "work.starting" : "work.opening")
      : work.isQueued(path, about) && t("work.queued");

  /** 會交給誰，或為什麼不能做。 */
  const whereText = (plan: Plan) => {
    switch (plan.kind) {
      case "send":
        return t("work.sendTo").replace("{address}", plan.address);
      case "new":
        return pending || t("work.openNew");
      case "none":
        return reasonText(plan.reason, t);
      case "busy": {
        const waits = rows.some(({ address, state }) => address === plan.address && state === "blocked");
        return t(waits ? "work.asking" : "work.busy").replace("{address}", plan.address);
      }
    }
  };
  const canRun = (plan: Plan) => (plan.kind === "new" && !pending) || (plan.kind === "send" && !work.isSent(plan.address));
  const run = (plan: Plan, label: string) => {
    cancelled.current = false;
    setChoosing(false);
    work.run(path, plan, label);
  };
  const close = () => {
    cancelled.current = true;
    setChoosing(false);
  };

  const button = (plan: Plan, label: string, { icon = true, autoFocus = false, onClick = () => run(plan, label) } = {}) => (
    <Button
      type="button"
      variant="secondary"
      size="sm"
      className="gap-1.5"
      disabled={!canRun(plan)}
      aria-describedby={plan.kind === "none" ? id : undefined}
      autoFocus={autoFocus}
      onClick={onClick}
    >
      {icon && plan.kind === "new" && (
        <>
          <AgentIcon agent={plan.agent} />{" "}
        </>
      )}
      {label}
    </Button>
  );
  const note = (text: string) => (
    <span id={id} className="text-muted-foreground">
      {text}
    </span>
  );

  const isChoosing = choosing && !pending && Boolean(start && start.length > 1);
  const main = () => {
    if (pending) {
      return (
        <Button type="button" variant="secondary" size="sm" disabled aria-busy={opening !== null}>
          {pending}
        </Button>
      );
    }
    if (start) {
      const usable = start.find(({ plan }) => canRun(plan));
      // 只有一種做法時不用問；設定選好的那一種現在不能做時，要問能做的。
      const wanted = start.length === 1 ? usable : start.find(({ where, plan }) => where === work.startIn && canRun(plan));
      if (!isChoosing) {
        const { plan } = usable ?? start[0];
        const label = t("work.start");
        return (
          <>
            {button(plan, label, {
              autoFocus: cancelled.current,
              onClick: () => (wanted ? run(wanted.plan, label) : setChoosing(true)),
            })}
            {plan.kind === "none" && note(whereText(plan))}
          </>
        );
      }
      const refused = start.find(({ plan }) => plan.kind === "none");
      return (
        <>
          <span role="group" aria-label={t("work.where")} className="flex flex-wrap gap-1.5">
            {start.map(({ where, plan }) => (
              <span key={where} className="contents">
                {button(plan, t(`work.in.${where}`), { icon: false, autoFocus: plan === usable?.plan })}
              </span>
            ))}
            <Button type="button" variant="ghost" size="sm" onClick={close}>
              {t("common.cancel")}
            </Button>
          </span>
          {refused && note(whereText(refused.plan))}
        </>
      );
    }
    if (!next) return null;
    if (next.plan.kind === "busy") return note(t("work.later"));
    return (
      <>
        {button(next.plan, t(`step.${next.skill}`))}
        {note(whereText(next.plan))}
      </>
    );
  };

  const step = main();
  // 三個選項要放得進一行，選的時候先收起選單。
  const hasMenu = !isChoosing && (others.length > 0 || children);
  if (!step && !waiting && !hasMenu) return null;
  return (
    <div className="flex flex-col gap-1.5 text-xs">
      {step && waiting}
      <div className="flex items-center gap-2">
        <div className="flex min-h-6 min-w-0 flex-1 flex-wrap items-center gap-x-2 gap-y-1">{step ?? waiting}</div>
        {hasMenu && (
          <CardMenu name={(about.change ?? about.discussion)!}>
            {others.map(({ skill, plan }) => {
              const label = t(IN_MENU[skill] ?? `skill.speclink-${skill}`);
              return (
                <DropdownMenuItem key={skill} disabled={!canRun(plan)} onSelect={() => run(plan, label)}>
                  <span className="shrink-0">{label}</span>
                  <span className="ml-auto max-w-52 pl-3 text-right text-xs text-muted-foreground">{whereText(plan)}</span>
                </DropdownMenuItem>
              );
            })}
            {others.length > 0 && children && <DropdownMenuSeparator />}
            {children}
          </CardMenu>
        )}
      </div>
    </div>
  );
}
