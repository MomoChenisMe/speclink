import { useId } from "react";
import { CornerDownRight } from "lucide-react";
import { Button, useI18n } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Row } from "../herdState";
import type { LeadPlan } from "../lead";
import { StepNote } from "./StepButton";

export interface LeadButtonProps {
  plan: LeadPlan;
  /** 正在開 agent，暫時不能按。 */
  busy: boolean;
  onStart: () => void;
  onEnter: (row: Row) => void;
}

/** 「變更」頁標題列的「全部做到封存」；已經有統籌者時是「進入統籌」。 */
export function LeadButton({ plan, busy, onStart, onEnter }: LeadButtonProps) {
  const { t } = useI18n();
  const why = useId();
  const look = { type: "button", variant: "outline", size: "sm", className: "gap-1.5" } as const;
  if (plan.kind === "enter") {
    return (
      <Button {...look} title={t("lead.enterHint").replace("{address}", plan.row.address)} onClick={() => onEnter(plan.row)}>
        <CornerDownRight aria-hidden="true" className="h-3.5 w-3.5" />
        {t("lead.enter")}
      </Button>
    );
  }
  const refused = plan.kind === "notInstalled";
  return (
    <>
      {refused && (
        <span className="text-xs">
          <StepNote id={why}>{t("lead.notInstalled")}</StepNote>
        </span>
      )}
      <Button {...look} disabled={refused || busy} title={t("lead.startHint")} aria-describedby={refused ? why : undefined} onClick={onStart}>
        <AgentIcon agent="claude" />
        {t("lead.start")}
      </Button>
    </>
  );
}
