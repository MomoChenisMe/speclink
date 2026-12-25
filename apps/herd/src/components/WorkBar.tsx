import { useI18n, type ChangeItem, type DiscussionItem } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import type { Project, Row } from "../herdState";
import type { Steps, WorkRules } from "../panelRules";
import { nextAfter, type WorkHandle } from "../work";
import { NextStep } from "./NextStep";
import { RowState } from "./TerminalRow";

export interface WorkBarProps {
  /** 終端機裡的 agent。 */
  row: Row;
  project: Project;
  connected: boolean;
  item: { change: ChangeItem; discussion?: never } | { change?: never; discussion: Pick<DiscussionItem, "slug" | "topic" | "status"> };
  rules: WorkRules;
  work: WorkHandle;
  startIn: StartIn;
}

/** 右欄最下面那一列：誰在做、做完接什麼，與卡片上的那一顆下一步。不能按時停用，並寫出原因。 */
export function WorkBar({ row, project, connected, item, rules, work, startIn }: WorkBarProps) {
  const { change, discussion } = item;
  const { t } = useI18n();
  const { next, others } = change ? rules.steps(change) : rules.discussion(discussion);
  // 要等前面的變更時沒有建議的，第一項寫著在等哪一個。
  const step = next ?? others[0];

  // 在忙的不一定是終端機裡的這一個。
  const address = step?.plan.kind === "busy" ? step.plan.address : row.address;
  const doer = project.rows.find((one) => one.address === address) ?? row;
  const after = nextAfter(rules, item, doer.work.skill);
  const left = change?.codeRemaining ?? 0;
  const isApplying = doer.state === "working" && Boolean(doer.work.skill?.startsWith("speclink-apply"));

  /** 斷線時送不出去，也不知道 agent 還在不在做。 */
  const offline = ({ skill }: { skill: string }): Steps => ({
    next: { skill, plan: { kind: "none", reason: { key: "side.offline" } } },
    others: [],
  });
  return (
    <div data-work-bar className="flex min-h-14 shrink-0 items-center gap-3 border-t border-border px-3 py-2">
      <div className="flex min-w-0 shrink-0 flex-col gap-0.5">
        <span className="flex items-center gap-1.5 font-medium">
          {row.address} <RowState row={row} />
        </span>
        {after && <span className="text-xs text-muted-foreground">{t("side.then").replace("{step}", t(after))}</span>}
      </div>
      <div className="ml-auto min-w-0">
        <NextStep
          project={project}
          work={work}
          startIn={startIn}
          about={change ? { change: change.name } : { discussion: discussion.slug }}
          steps={!step ? { next, others } : connected ? { next: step, others } : offline(step)}
          start={change && connected ? rules.start(change) : null}
          whenBusy={
            step && {
              label: t(after ?? `step.${step.skill}`),
              reason: isApplying && left > 0 ? t("side.left").replace("{n}", String(left)) : undefined,
            }
          }
        />
      </div>
    </div>
  );
}
