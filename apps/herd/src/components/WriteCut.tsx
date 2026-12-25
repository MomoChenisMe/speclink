import { useId, useState } from "react";
import { ConfirmDialog, useI18n, type UnpromotedCutItem } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import { board } from "../board";
import type { Project, Row } from "../herdState";
import { isBusy, type Plan, type WorkRules } from "../panelRules";
import { useShowError } from "../showError";
import type { WorkHandle } from "../work";
import { AgentChip } from "./AgentChip";
import { NextStep } from "./NextStep";
import { StepButton, StepNote } from "./StepButton";

export interface WriteCutProps {
  project: Project;
  rules: WorkRules;
  work: WorkHandle;
  startIn: StartIn;
  cut: UnpromotedCutItem;
  onOpen: (row: Row) => void;
}

/** 寫一刀的提案。同一場討論一次只寫一刀：正在寫的那一刀寫出是哪個 agent，其他刀要等它。 */
export function WriteCut(props: WriteCutProps) {
  const { project, rules, work, cut, onOpen } = props;
  const { path, rows } = project;
  const { discussion } = cut;
  const { t } = useI18n();
  const given = work.givenCut(path, discussion);
  if (given && given.cut !== cut.cut) return <Later note={t("work.writing").replace("{name}", given.cut)} />;

  const plan = rules.cut(cut);
  /** 新開的還沒開始寫時會先閒著。 */
  const isWriting = (row: Row) => isBusy(row) || (given?.isNew === true && row.state === "idle");
  /** 在寫的 agent。交出去時記住了就看那一筆，剛開始做時它的標記還沒換；沒有記住時不知道它在寫哪一刀。 */
  const writer = given ? rows.find((row) => row.address === given.address && isWriting(row)) : rules.writer(discussion);
  const busy = writer ?? (plan.kind === "busy" && rows.find((row) => row.address === plan.address));
  if (!busy) return <Write {...props} plan={plan} />;
  return (
    <>
      <AgentChip row={busy} onOpen={() => onOpen(busy)} />
      {/* 還在忙的只有它自己，停下來之後才有「寫提案」；其他的說明為什麼不能按。 */}
      {!writer && !isBusy(busy) && <Write {...props} plan={plan} />}
      {writer && !given && <Later note={t("work.writing").replace("{name}", writer.address)} />}
    </>
  );
}

/** 同一場討論有別的在寫，寫出在等誰。 */
function Later({ note }: { note: string }) {
  const { t } = useI18n();
  const id = useId();
  return (
    <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
      <StepButton disabled aria-describedby={id}>
        {t("step.propose")}
      </StepButton>
      <StepNote id={id}>{note}</StepNote>
    </div>
  );
}

/** 「寫提案」。結論註明要先等什麼的，確認之後才交出去。 */
function Write({ project, work, startIn, cut: { discussion, cut }, plan }: WriteCutProps & { plan: Plan }) {
  const { t } = useI18n();
  const showError = useShowError();
  /** 要等的條件；沒有在問時是 null。 */
  const [waits, setWaits] = useState<string | null>(null);
  const label = t("step.propose");
  const write = () => work.run(project.path, plan, label, cut);

  /** 讀不到結論時不交出去：指名了要寫的刀，技能就當成條件已經滿足，不會再問。 */
  const ask = async () => {
    try {
      const found = await board.cutWaits(project.path, discussion, cut);
      if (found === null) void write();
      else setWaits(found);
    } catch (reason) {
      showError(reason);
    }
  };

  return (
    <>
      <NextStep
        project={project}
        work={work}
        startIn={startIn}
        about={{ discussion }}
        steps={{ next: { skill: "propose", plan }, others: [] }}
        onRun={() => void ask()}
        note="tooltip"
      />
      <ConfirmDialog
        open={waits !== null}
        onOpenChange={() => setWaits(null)}
        title={t("work.cutWaitsTitle")}
        description={t("work.cutWaits").replace("{waits}", () => waits ?? "")}
        confirmLabel={label}
        onConfirm={() => void write()}
      />
    </>
  );
}
