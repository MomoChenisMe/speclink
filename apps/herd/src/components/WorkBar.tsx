import { useI18n } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import type { Project, Row } from "../herdState";
import { asOffline, isApplying, isTest, startOffline, type WorkRules } from "../panelRules";
import { nextAfter, stepsFor, type WorkHandle, type WorkItem } from "../work";
import { NextStep } from "./NextStep";
import { RowState } from "./TerminalRow";

export interface WorkBarProps {
  /** 終端機裡的 agent，它標記的就是這一項；從看板清單打開時沒有，由這裡找是誰在做。 */
  row?: Row;
  project: Project;
  connected: boolean;
  item: WorkItem;
  rules: WorkRules;
  work: WorkHandle;
  startIn: StartIn;
}

/** 右欄最下面那一列：誰在做、做完接什麼，與卡片上的那一顆下一步。不能按時停用，並寫出原因。 */
export function WorkBar({ row: marked, project, connected, item, rules, work, startIn }: WorkBarProps) {
  const { t } = useI18n();
  const { about, steps, start, worker } = stepsFor(rules, item, project.rows);
  const { next, others } = steps;
  // 沒有建議的時候，寫出在等哪一個變更；能做而不建議的，或只是要等旁邊的 agent 啟動的，卡片上也只放在選單裡。
  const step = next ?? others.find(({ plan }) => plan.kind === "none" && plan.reason.key !== "work.startingUp");

  /** 寫出來的那一個；沒有人在做時沒有。 */
  const row = marked ?? worker;
  if (!row && !step && !start && !work.pending(project.path, about)) return null;
  // 在忙的不一定是終端機裡的這一個。
  const target = step?.plan.kind === "busy" ? step.plan.address : null;
  const doer = project.rows.find(({ address }) => address === target) ?? row;
  const after = doer ? nextAfter(rules, item, doer.work.skill) : null;
  const left = item.change?.codeRemaining ?? 0;

  return (
    <div data-work-bar className="flex min-h-[62px] shrink-0 items-center gap-3 border-t border-border px-5 py-2.5">
      {row && (
        <div className="flex min-w-0 shrink-0 flex-col gap-0.5">
          <span className="flex items-center gap-1.5 font-medium">
            {row.address} <RowState row={row} />
          </span>
          {/* 代測完輪到使用者，沒有接下來的一步。 */}
          {after && !isTest(row.work) && <span className="text-xs text-muted-foreground">{t("side.then").replace("{step}", t(after))}</span>}
        </div>
      )}
      <div className="ml-auto min-w-0">
        <NextStep
          project={project}
          work={work}
          startIn={startIn}
          about={about}
          steps={{ next: step ? (connected ? step : asOffline(step)) : null, others }}
          start={connected ? start : startOffline(start)}
          note={marked ? "beside" : "always"}
          whenBusy={
            step && {
              label: t(after ?? `step.${step.skill}`),
              reason: doer && isApplying(doer) && left > 0 ? t("side.left").replace("{n}", String(left)) : undefined,
            }
          }
        />
      </div>
    </div>
  );
}
