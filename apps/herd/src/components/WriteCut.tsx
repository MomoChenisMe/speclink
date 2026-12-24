import { useId, useState } from "react";
import { ConfirmDialog, useI18n, type UnpromotedCutItem } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import { board } from "../board";
import type { Project, Row } from "../herdState";
import type { Plan, WorkRules } from "../panelRules";
import type { WorkHandle } from "../work";
import { AgentLine } from "./CardAgent";
import { busyText, NextStep } from "./NextStep";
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
  const plan = rules.cut(cut);
  const writer = rules.writer(discussion);
  const opening = !writer && work.opening(path, { discussion }) !== null;
  /** 在寫的，或剛收到、還沒開始寫的。 */
  const address = writer?.address ?? (plan.kind === "send" && work.isSent(plan.address) ? plan.address : null);
  /** 正在寫哪一刀；沒有在寫，或不知道是哪一刀時是 null。 */
  const writing = address || opening ? work.writingCut(path, discussion, address) : null;

  if (writing && writing !== cut.cut) return <Later note={t("work.writing").replace("{name}", writing)} />;
  if (opening) return <Write {...props} plan={plan} />;
  const busy = writer ?? (plan.kind === "busy" && rows.find((row) => row.address === plan.address));
  if (!busy) return <Write {...props} plan={plan} />;
  return (
    <div className="flex flex-col gap-1.5">
      <AgentLine row={busy} onOpen={() => onOpen(busy)} />
      {!writing && (
        <Later note={writer ? t("work.writing").replace("{name}", writer.address) : busyText(busy.address, rows, t)} />
      )}
    </div>
  );
}

/** 現在不能寫，寫出原因。 */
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
  /** 要等的條件；沒有在問時是 null。 */
  const [waits, setWaits] = useState<string | null>(null);
  const label = t("step.propose");
  const write = () => work.run(project.path, plan, label, cut);

  /** 讀不到結論時照常交出去，技能自己會再確認。 */
  const ask = async () => {
    const found = await board.cutWaits(project.path, discussion, cut).catch(() => null);
    if (found === null) write();
    else setWaits(found);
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
      />
      <ConfirmDialog
        open={waits !== null}
        onOpenChange={() => setWaits(null)}
        title={t("work.cutWaitsTitle")}
        description={t("work.cutWaits").replace("{waits}", () => waits ?? "")}
        confirmLabel={label}
        onConfirm={write}
      />
    </>
  );
}
