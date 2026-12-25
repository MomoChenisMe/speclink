import type { ComponentProps } from "react";
import { Button } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Plan, ReadyPlan, Reason } from "../panelRules";

type Translate = (key: string) => string;

/** 不能做的原因；`t` 找不到的字照原樣。 */
export const reasonText = ({ key, name }: Reason, t: Translate) => t(key).replace(/\{(name|address)\}/, name ?? "");

/** 會交給誰；`address` 是 undefined 時開新的。 */
export const recipientText = (address: string | undefined, t: Translate) =>
  address === undefined ? t("work.openNew") : t("work.sendTo").replace("{address}", address);

/** 會交給誰，或為什麼不能做；`justSent` 是剛收到一件事、還沒開始的 agent。 */
export function planText(plan: ReadyPlan, justSent: string | undefined, t: Translate) {
  if (plan.kind === "none") return reasonText(plan.reason, t);
  if (justSent) return t("work.justSent").replace("{address}", justSent);
  return recipientText(plan.kind === "send" ? plan.address : undefined, t);
}

/** 卡片上把工作交出去的按鈕；會照 `plan` 開新的 agent 時，畫出是哪一種。 */
export function StepButton({ plan, children, ...props }: { plan?: Plan } & ComponentProps<typeof Button>) {
  return (
    <Button type="button" variant="secondary" size="sm" className="gap-1.5" {...props}>
      {plan?.kind === "new" && (
        <>
          <AgentIcon agent={plan.agent} />{" "}
        </>
      )}
      {children}
    </Button>
  );
}

/** 按鈕旁邊的說明。 */
export const StepNote = ({ id, children }: { id?: string; children: string }) => (
  <span id={id} className="text-muted-foreground">
    {children}
  </span>
);
