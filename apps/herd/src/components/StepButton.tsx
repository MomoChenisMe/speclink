import type { ComponentProps } from "react";
import { Button } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Plan, Reason } from "../panelRules";

/** 不能做的原因；`t` 找不到的字照原樣。 */
export const reasonText = ({ key, name }: Reason, t: (key: string) => string) => t(key).replace(/\{(name|address)\}/, name ?? "");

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
