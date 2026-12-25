import { useId, useState } from "react";
import { Button, useI18n } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import type { NewPlan, Plan, SendPlan, StartChoice } from "../panelRules";
import { planText, reasonText, StepButton, StepNote, targetText, type NotePlace } from "./StepButton";

export interface StartWorkProps {
  /** 至少有一種做法。 */
  choices: StartChoice[];
  startIn: StartIn;
  onStart: (plan: Plan, label: string) => void;
  /** 會開哪一種，或會交給誰，寫在哪裡。 */
  note: NotePlace;
}

const canStart = (plan: Plan): plan is NewPlan | SendPlan => plan.kind === "new" || plan.kind === "send";

/** 卡片上的「開工」；有兩種做法、又沒有選好用哪一種時，按下後在原地換成選項。 */
export function StartWork({ choices, startIn, onStart, note }: StartWorkProps) {
  const { t } = useI18n();
  const id = useId();
  /** 換掉的按鈕帶走了焦點，所以取消之後要還給「開工」。 */
  const [asking, setAsking] = useState<"no" | "yes" | "cancelled">("no");
  const usable = choices.map(({ plan }) => plan).find(canStart);
  const refused = choices.find(({ plan }) => plan.kind === "none");
  const why = refused?.plan.kind === "none" && <StepNote id={id}>{reasonText(refused.plan.reason, t)}</StepNote>;
  const whom = note === "always" && usable && <StepNote>{planText(usable, undefined, t)}</StepNote>;

  if (asking === "yes") {
    return (
      <>
        <span role="group" aria-label={t("work.where")} data-choosing="" className="flex flex-wrap gap-1.5">
          {choices.map(({ where, plan }) => {
            const label = t(`work.in.${where}`);
            return (
              <StepButton
                key={where}
                disabled={!canStart(plan)}
                aria-describedby={plan.kind === "none" ? id : undefined}
                autoFocus={plan === usable}
                onClick={() => onStart(plan, label)}
              >
                {label}
              </StepButton>
            );
          })}
          <Button type="button" variant="ghost" size="sm" onClick={() => setAsking("cancelled")}>
            {t("common.cancel")}
          </Button>
        </span>
        {whom}
        {why}
      </>
    );
  }
  // 只有一種做法時不用問；設定選好的那一種現在不能做時，要問能做的。
  const wanted = choices.length === 1 ? usable : choices.find(({ where, plan }) => where === startIn && canStart(plan))?.plan;
  const label = t("work.start");
  const target = note === "tooltip" && usable ? targetText(usable, t) : undefined;
  return (
    <>
      <StepButton
        plan={usable}
        disabled={!usable}
        target={target}
        aria-describedby={usable ? undefined : id}
        autoFocus={asking === "cancelled"}
        onClick={() => (wanted ? onStart(wanted, label) : setAsking("yes"))}
      >
        {label}
      </StepButton>
      {usable ? whom : why}
    </>
  );
}
