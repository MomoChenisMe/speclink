import { useRef, useState } from "react";
import { useI18n } from "@speclink/ui";

import { pickAgent, startProblem, type AgentList, type StartError } from "../agents";
import type { Project } from "../herdState";
import { isOnScreen } from "../onScreen";
import { cannotOpen, withSkills, type WorkRules } from "../panelRules";
import type { WorkHandle } from "../work";
import { InstallSkills, missingText } from "./SkillsMissing";
import { reasonText, StepButton, StepNote } from "./StepButton";

export interface WriteManualProps {
  project: Project;
  /** 還沒讀到看板時是 null。 */
  rules: WorkRules | null;
  list: AgentList | null;
  work: WorkHandle;
  /** 只重生這一頁，是它的檔名；還沒有手冊、要產生整份時是 null。 */
  page: string | null;
  /** 打開這個專案的「AI 工具」。 */
  onTools: () => void;
}

/** 請 agent 重生一頁手冊，或產生整份。寫好了沒有看手冊自己，不看 agent 說了什麼。 */
export function WriteManual({ project, rules, list, work, page, onTools }: WriteManualProps) {
  const { t } = useI18n();
  const [problem, setProblem] = useState<StartError | null>(null);
  const box = useRef<HTMLDivElement>(null);
  const agent = (list && pickAgent(withSkills(list), list.default)?.id) ?? "claude";
  const scope = page === null ? "" : t("manual.scope").replace("{page}", () => page);
  const notOpen = cannotOpen(list, agent);
  const order = notOpen ? null : rules?.order("manual", [], { agent, row: null }, scope);
  const plan = order?.kind === "open" ? order.plans[0] : null;
  const reason = notOpen ?? (order?.kind === "none" ? order.reason : null);
  const refused = rules && reason && reasonText(reason, t);

  const writers = work.manualWriters(project.path);
  /** 在寫的就是這一頁；整份都還沒有時，誰在寫都算。 */
  const mine = writers.find((one) => page === null || one.page === page);
  const writer = mine ?? writers.find((one) => one.page === null);
  const isAsking = project.rows.some(({ address, state }) => address === writer?.address && state === "blocked");
  const doing = isAsking ? "work.asking" : mine?.page ? "manual.rewriting" : "manual.writing";

  const write = async () => {
    setProblem(null);
    const error = await work.writeManual(project.path, page, plan!);
    setProblem(error);
    // 使用者已經換到別的地方，看不到按鈕旁邊的說明；藏起來的頁仍然掛著。
    if (error && !isOnScreen(box.current)) work.explain(project.path, error);
  };
  return (
    <div ref={box} className="mt-2 flex flex-col items-start gap-1.5 text-xs">
      <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
        <StepButton plan={plan ?? undefined} disabled={!plan || mine !== undefined} onClick={() => void write()}>
          {t(page === null ? "manual.write" : "manual.rewrite")}
        </StepButton>
        {writer && <StepNote>{writer.address ? t(doing).replace("{address}", writer.address) : t("work.opening")}</StepNote>}
        {!writer && refused && <StepNote>{refused}</StepNote>}
      </div>
      {problem && (
        <div role="alert" className="flex flex-col items-start gap-1.5">
          {problem.kind === "skillMissing" ? (
            <>
              <span>{missingText(project.name, problem.agent, t)}</span>
              <InstallSkills agent={problem.agent} onTools={onTools} />
            </>
          ) : (
            t(startProblem(problem))
          )}
        </div>
      )}
    </div>
  );
}
