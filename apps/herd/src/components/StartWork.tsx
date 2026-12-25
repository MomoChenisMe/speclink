import { useId, useState } from "react";
import { Button, useI18n } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import type { Plan, StartChoice } from "../panelRules";
import { HiddenNote, reasonText, StepButton, StepNote, targetText, type NotePlace } from "./StepButton";

export interface StartWorkProps {
  /** 至少有一種做法。 */
  choices: StartChoice[];
  startIn: StartIn;
  onStart: (plan: Plan, label: string) => void;
  /** 會開哪一種寫在哪裡。 */
  note: NotePlace;
}

/** 卡片上的「開工」；有兩種做法、又沒有選好用哪一種時，按下後在原地換成選項。 */
export function StartWork({ choices, startIn, onStart, note }: StartWorkProps) {
  const { t } = useI18n();
  const id = useId();
  /** 換掉的按鈕帶走了焦點，所以取消之後要還給「開工」。 */
  const [asking, setAsking] = useState<"no" | "yes" | "cancelled">("no");
  const usable = choices.find(({ plan }) => plan.kind === "new");
  const refused = choices.find(({ plan }) => plan.kind === "none");
  const why = refused?.plan.kind === "none" && <StepNote id={id}>{reasonText(refused.plan.reason, t)}</StepNote>;

  if (asking === "yes") {
    return (
      <>
        <span role="group" aria-label={t("work.where")} data-choosing="" className="flex flex-wrap gap-1.5">
          {choices.map(({ where, plan }) => {
            const label = t(`work.in.${where}`);
            return (
              <StepButton
                key={where}
                disabled={plan.kind !== "new"}
                aria-describedby={plan.kind === "none" ? id : undefined}
                autoFocus={plan === usable?.plan}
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
        {why}
      </>
    );
  }
  // 只有一種做法時不用問；設定選好的那一種現在不能做時，要問能做的。
  const wanted = choices.length === 1 ? usable : choices.find(({ where, plan }) => where === startIn && plan.kind === "new");
  const label = t("work.start");
  const target = note === "tooltip" && usable?.plan.kind === "new" ? targetText(usable.plan, t) : undefined;
  return (
    <>
      <StepButton
        plan={usable?.plan}
        disabled={!usable}
        title={target}
        aria-describedby={target || !usable ? id : undefined}
        autoFocus={asking === "cancelled"}
        onClick={() => (wanted ? onStart(wanted.plan, label) : setAsking("yes"))}
      >
        {label}
      </StepButton>
      {target && <HiddenNote id={id}>{target}</HiddenNote>}
      {!usable && why}
    </>
  );
}
