import { useId, useRef, type ReactNode } from "react";
import { WandSparkles } from "lucide-react";
import { DropdownMenuItem, DropdownMenuSeparator, MenuNote, useI18n } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import type { Project } from "../herdState";
import { busyReason, isBusy, type About, type Plan, type StartChoice, type Steps } from "../panelRules";
import type { WorkHandle } from "../work";
import { CardMenu } from "./CardMenu";
import { StartWork } from "./StartWork";
import { HiddenNote, planText, reasonText, StepButton, StepNote, targetText, type NotePlace } from "./StepButton";

/** 選單裡的說法和左欄的技能名稱不同的。 */
const IN_MENU: Record<string, string> = {
  "apply-with-worktree": "step.inWorktree",
  "archive+commit": "step.archive+commit",
  discuss: "step.discuss",
};

export interface NextStepProps {
  project: Project;
  work: WorkHandle;
  startIn: StartIn;
  /** 這張卡片是哪個變更或討論。 */
  about: About;
  steps: Steps;
  /** 開工的做法；不能開工時沒有。 */
  start?: StartChoice[] | null;
  /** 沒有 agent 在做時，停下來的原因。 */
  waiting?: ReactNode;
  /**
   * 用這張卡片打開技能跳窗；`button` 是「⋯」，關閉後焦點回到它。沒有給時不畫「⋯」，
   * `steps` 仍然要給全部的，才知道有沒有 agent 剛收到選單裡的一步。
   */
  onSkills?: (button: HTMLElement | null) => void;
  /** 選單裡技能以外的項目。 */
  children?: ReactNode;
  /** 該收到的 agent 在忙時，停用的按鈕寫什麼，與為什麼還不能按；沒有給時只寫它停下來之後才有。 */
  whenBusy?: { label: string; reason?: string };
  /** 按下之後做什麼；沒有給時直接交出去。 */
  onRun?: (plan: Plan, label: string) => void;
  /** 會交給誰寫在哪裡；不能按的原因與在等什麼一律寫在旁邊。 */
  note?: NotePlace;
}

/** 卡片上建議的那一顆、會交給誰，以及放其他技能的「⋯」。 */
export function NextStep({
  project,
  work,
  startIn,
  about,
  steps: { next, others },
  start,
  waiting,
  onSkills,
  children,
  whenBusy,
  onRun,
  note = "beside",
}: NextStepProps) {
  const { path, rows } = project;
  const { t } = useI18n();
  const id = useId();
  const menuButton = useRef<HTMLButtonElement>(null);
  const opening = work.opening(path, about);
  /** 正在開，或排著等開工時的說明；這時不能再開別的來做它。 */
  const pending =
    opening !== null
      ? t(opening.startsWith("apply") ? "work.starting" : "work.opening")
      : work.isQueued(path, about) && t("work.queued");

  /** 剛收到一步、還沒開始的 agent；這時也不能開別的來做它。 */
  const justSent = [next, ...others]
    .flatMap((action) => (action?.plan.kind === "send" ? [action.plan.address] : []))
    .find(work.isSent);

  const rowOf = (address: string) => rows.find((row) => row.address === address);
  /** 會交給誰，或為什麼不能做。 */
  const whereText = (plan: Plan) => {
    if (plan.kind === "busy") return reasonText(busyReason({ address: plan.address, state: rowOf(plan.address)?.state ?? null }), t);
    return (plan.kind === "new" && pending) || planText(plan, justSent, t);
  };
  const canRun = ({ kind }: Plan) => !justSent && (kind === "send" || (kind === "new" && !pending));
  const run = onRun ?? ((plan: Plan, label: string) => work.run(path, plan, label));

  const main = () => {
    if (pending) {
      return (
        <StepButton disabled aria-busy={opening !== null}>
          {pending}
        </StepButton>
      );
    }
    // 做法不同了就重新問。
    if (start) return <StartWork key={start.length} choices={start} startIn={startIn} onStart={run} note={note} />;
    if (!next) return null;
    const { plan } = next;
    if (plan.kind === "busy") {
      if (whenBusy) {
        return (
          <>
            <StepButton disabled aria-describedby={id}>
              {whenBusy.label}
            </StepButton>
            <StepNote id={id}>{whenBusy.reason ?? whereText(plan)}</StepNote>
          </>
        );
      }
      const row = rowOf(plan.address);
      // 停下來之後就會有下一步的，不必說它在做什麼。
      return <StepNote>{row && isBusy(row) ? t("work.later") : whereText(plan)}</StepNote>;
    }
    const label = t(`step.${next.skill}`);
    const target = note === "tooltip" && canRun(plan) ? targetText(plan, t) : undefined;
    return (
      <>
        <StepButton
          plan={plan}
          disabled={!canRun(plan)}
          title={target}
          aria-describedby={target || plan.kind === "none" ? id : undefined}
          onClick={() => run(plan, label)}
        >
          {label}
        </StepButton>
        {target ? <HiddenNote id={id}>{target}</HiddenNote> : <StepNote id={id}>{whereText(plan)}</StepNote>}
      </>
    );
  };

  const step = main();
  if (!step && !waiting && !onSkills) return null;
  return (
    <div className="flex flex-col gap-1.5 text-xs">
      {step && waiting}
      <div className="group/step flex items-center gap-2">
        <div className="flex min-h-6 min-w-0 flex-1 flex-wrap items-center gap-x-2 gap-y-1">{step ?? waiting}</div>
        {onSkills && (
          // 開工的三個選項要放得進一行，選的時候先收起選單。
          <span className="flex group-has-data-choosing/step:hidden">
            <CardMenu name={(about.change ?? about.discussion)!} buttonRef={menuButton}>
              {others.map(({ skill, plan }) => {
                const label = t(IN_MENU[skill] ?? `skill.speclink-${skill}`);
                return (
                  <DropdownMenuItem key={skill} disabled={!canRun(plan)} onSelect={() => run(plan, label)}>
                    <span className="shrink-0">{label}</span>
                    <MenuNote className="max-w-52 pl-3 text-right">{whereText(plan)}</MenuNote>
                  </DropdownMenuItem>
                );
              })}
              {others.length > 0 && <DropdownMenuSeparator />}
              <DropdownMenuItem onSelect={() => onSkills(menuButton.current)}>
                <WandSparkles />
                <span>{t("picker.more")}</span>
              </DropdownMenuItem>
              {children}
            </CardMenu>
          </span>
        )}
      </div>
    </div>
  );
}
