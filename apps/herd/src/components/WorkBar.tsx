import { useI18n } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import type { Project, Row } from "../herdState";
import { isApplying, isTest, type Plan, type WorkRules } from "../panelRules";
import { nextAfter, type WorkHandle, type WorkItem } from "../work";
import { NextStep } from "./NextStep";
import { RowState } from "./TerminalRow";

export interface WorkBarProps {
  /** 終端機裡的 agent。 */
  row: Row;
  project: Project;
  connected: boolean;
  item: WorkItem;
  rules: WorkRules;
  work: WorkHandle;
  startIn: StartIn;
}

/** 右欄最下面那一列：誰在做、做完接什麼，與卡片上的那一顆下一步。不能按時停用，並寫出原因。 */
export function WorkBar({ row, project, connected, item, rules, work, startIn }: WorkBarProps) {
  const { change, discussion } = item;
  const { t } = useI18n();
  const { next, others } = change ? rules.steps(change) : rules.discussion(discussion);
  // 沒有建議的時候，寫出在等哪一個變更；能做而不建議的，卡片上也只放在選單裡。
  const step = next ?? others.find(({ plan }) => plan.kind === "none");

  // 在忙的不一定是終端機裡的這一個。
  const address = step?.plan.kind === "busy" ? step.plan.address : row.address;
  const doer = project.rows.find((one) => one.address === address) ?? row;
  const after = nextAfter(rules, item, doer.work.skill);
  const left = change?.codeRemaining ?? 0;

  const start = change ? rules.start(change) : null;
  /** 斷線時送不出去，也不知道 agent 還在不在做。 */
  const offline: Plan = { kind: "none", reason: { key: "side.offline" } };
  return (
    <div data-work-bar className="flex min-h-[62px] shrink-0 items-center gap-3 border-t border-border px-5 py-2.5">
      <div className="flex min-w-0 shrink-0 flex-col gap-0.5">
        <span className="flex items-center gap-1.5 font-medium">
          {row.address} <RowState row={row} />
        </span>
        {/* 代測完輪到使用者，沒有接下來的一步。 */}
        {after && !isTest(row.work) && <span className="text-xs text-muted-foreground">{t("side.then").replace("{step}", t(after))}</span>}
      </div>
      <div className="ml-auto min-w-0">
        <NextStep
          project={project}
          work={work}
          startIn={startIn}
          about={change ? { change: change.name } : { discussion: discussion.slug }}
          steps={{ next: step ? { ...step, plan: connected ? step.plan : offline } : null, others }}
          start={connected ? start : start && [{ where: "main", plan: offline }]}
          whenBusy={
            step && {
              label: t(after ?? `step.${step.skill}`),
              reason: isApplying(doer) && left > 0 ? t("side.left").replace("{n}", String(left)) : undefined,
            }
          }
        />
      </div>
    </div>
  );
}
