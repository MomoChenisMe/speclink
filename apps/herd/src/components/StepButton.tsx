import { useId, type ComponentProps } from "react";
import { Button } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Plan, ReadyPlan, Reason } from "../panelRules";

type Translate = (key: string) => string;

/** 不能做的原因；`t` 找不到的字照原樣。 */
export function reasonText({ key, name, agents }: Reason, t: Translate) {
  const text = t(key).replace(/\{(name|address)\}/, name ?? "");
  if (!agents) return text;
  const [agent, picked] = agents.map((one) => t(`agent.${one}`));
  return text.replace("{agent}", agent).replace("{picked}", picked);
}

/** 會交給誰；`address` 是 undefined 時開新的。 */
export const recipientText = (address: string | undefined, t: Translate) =>
  address === undefined ? t("work.openNew") : t("work.sendTo").replace("{address}", address);

/** 會交給誰，或為什麼不能做；`justSent` 是剛收到一件事、還沒開始的 agent。 */
export function planText(plan: ReadyPlan, justSent: string | undefined, t: Translate) {
  if (plan.kind === "none") return reasonText(plan.reason, t);
  if (justSent) return t("work.justSent").replace("{address}", justSent);
  return recipientText(plan.kind === "send" ? plan.address : undefined, t);
}

export interface StepButtonProps extends ComponentProps<typeof Button> {
  /** 會照它開新的 agent 時，畫出是哪一種。 */
  plan?: Plan;
  /** 會交給誰，寫在滑鼠提示與無障礙說明裡；寫在按鈕旁邊時不給。 */
  target?: string;
}

/** 卡片上把工作交出去的按鈕。 */
export function StepButton({ plan, target, children, ...props }: StepButtonProps) {
  const id = useId();
  return (
    <>
      <Button
        type="button"
        variant="secondary"
        size="sm"
        className="gap-1.5"
        {...props}
        {...(target && { title: target, "aria-describedby": id })}
      >
        {plan?.kind === "new" && (
          <>
            <AgentIcon agent={plan.agent} />{" "}
          </>
        )}
        {children}
      </Button>
      {target && (
        <span id={id} hidden>
          {target}
        </span>
      )}
    </>
  );
}

/** 會交給誰的說法寫在哪裡：按鈕旁邊，或按鈕的滑鼠提示與無障礙說明。 */
export type NotePlace = "beside" | "tooltip";

/** 滑鼠提示裡會交給誰；要開新的時寫出是哪一種。 */
export const targetText = (plan: ReadyPlan, t: Translate) =>
  plan.kind === "new" ? t("picker.new").replace("{agent}", t(`agent.${plan.agent}`)) : planText(plan, undefined, t);

/** 按鈕旁邊的說明。 */
export const StepNote = ({ id, children }: { id?: string; children: string }) => (
  <span id={id} className="text-muted-foreground">
    {children}
  </span>
);
