import { useId, useState, type FormEvent, type ReactNode } from "react";
import { Button, InlineMarks, Input, useI18n, type ChangeItem, type StatusPillLabel } from "@speclink/ui";

import { pickAgent, type AgentList } from "../agents";
import type { Check } from "../checks";
import type { Project, Row } from "../herdState";
import { isBusy, isFree, oneLine, type NewPlan, type Plan, type WorkRules } from "../panelRules";
import { useShowError } from "../showError";
import type { WorkHandle } from "../work";
import { AgentLine, Screen } from "./CardAgent";
import type { Draft } from "./Say";
import { reasonText, StepButton, StepNote } from "./StepButton";
import { stateLabel } from "./TerminalRow";

export interface CheckItemProps {
  check: Check;
  /** 標題旁邊的動作，`titleId` 用來說明是哪一項的。 */
  actions?: (titleId: string) => ReactNode;
  /** 排在說明下面。 */
  children?: ReactNode;
}

/** 一項手動任務：標題、做法與怎樣算通過。 */
export function CheckItem({ check: { title, how, verify }, actions, children }: CheckItemProps) {
  const { t } = useI18n();
  const id = useId();
  return (
    <li className="flex flex-col gap-2 border-t border-border/70 py-3 last:pb-0">
      <div className="flex flex-col gap-1">
        <h4 id={id} className="text-sm font-medium leading-relaxed">
          <InlineMarks text={title} />
        </h4>
        {how && (
          <p className="text-muted-foreground">
            <InlineMarks text={how} />
          </p>
        )}
        {verify && (
          <p>
            {t("checks.verify")}
            <InlineMarks text={verify} />
          </p>
        )}
      </div>
      {actions && <div className="flex flex-wrap items-center gap-2">{actions(id)}</div>}
      {children}
    </li>
  );
}

/** 「通過」與「取消」。寫好之前不能再按。 */
export function PassButton({ describedBy, passed, onPass }: { describedBy: string; passed: boolean; onPass: () => Promise<void> }) {
  const { t } = useI18n();
  const showError = useShowError();
  const [writing, setWriting] = useState(false);
  const pass = async () => {
    setWriting(true);
    await onPass().catch(showError);
    setWriting(false);
  };
  return (
    <Button
      type="button"
      variant={passed ? "outline" : "secondary"}
      size="sm"
      disabled={writing}
      aria-describedby={describedBy}
      onClick={() => void pass()}
    >
      {t(passed ? "checks.undo" : "checks.pass")}
    </Button>
  );
}

export interface CheckToTryProps {
  check: Check;
  change: ChangeItem;
  project: Project;
  rules: WorkRules;
  /** 還沒讀到時是 null。 */
  list: AgentList | null;
  work: WorkHandle;
  /** 寫到一半的問題；沒有在寫時是 undefined。由外面保管，使用者去看別頁再回來時還在。 */
  draft: Draft | undefined;
  onDraft: (draft: Draft | undefined) => void;
  onPass: () => Promise<void>;
  onOpen: (row: Row) => void;
}

/** 現在可以試的一項：通過、把問題交給 agent，或請 agent 代測。處理它的 agent 列在下面。 */
export function CheckToTry(props: CheckToTryProps) {
  const { check, change, project, rules, list, work, draft, onDraft, onPass, onOpen } = props;
  const { path, rows } = project;
  const { t } = useI18n();
  const [fix, test] = [`fix:${check.item}`, `test:${check.item}`];
  /** 處理這一項的 agent；有好幾個時是最後開的。 */
  const agentOn = (label: string) => rows.filter(({ agent, work }) => agent !== "terminal" && work.check === label).pop();
  const fixer = agentOn(fix);
  const tester = agentOn(test);
  const isFixOpening = work.isOpeningFor(path, fix);
  const isTestOpening = work.isOpeningFor(path, test);
  const isTesting = tester !== undefined && (isBusy(tester) || work.isStarting(tester.address));

  /** 處理這一項的狀態。停下來等使用者或出錯的，照它自己的寫。 */
  const statusOf = (row: Row, during: string, after: string): StatusPillLabel | null => {
    if (row.state === "blocked" || row.state === "error") return stateLabel(row);
    if (row.state === "working" || work.isStarting(row.address)) return { key: during, tone: "progress" };
    return isFree(row) ? { key: after, tone: "success" } : null;
  };

  const tryer = list ? pickAgent(list.agents, list.default) : undefined;
  const testPlan: NewPlan | undefined = tryer && {
    kind: "new",
    agent: tryer.id,
    text: fill(t("checks.testPrompt"), { change: change.name, task: check.text }),
    folder: change.worktree?.path ?? path,
    work: { change: change.name, check: test },
  };

  const actions = (titleId: string) => (
    <>
      <PassButton describedBy={titleId} passed={false} onPass={onPass} />
      <Button
        type="button"
        variant="outline"
        size="sm"
        aria-expanded={draft !== undefined}
        aria-describedby={titleId}
        disabled={draft?.sending || isFixOpening}
        onClick={() => onDraft(draft ? undefined : { text: "" })}
      >
        {t("checks.problem")}
      </Button>
      <StepButton
        variant="outline"
        plan={isTestOpening ? undefined : testPlan}
        disabled={!testPlan || isTestOpening || isTesting}
        aria-busy={isTestOpening}
        aria-describedby={titleId}
        onClick={() => void work.run(path, testPlan!, t("checks.test"))}
      >
        {t(isTestOpening ? "work.opening" : "checks.test")}
      </StepButton>
    </>
  );
  return (
    <CheckItem check={check} actions={actions}>
      {isFixOpening && <p className="text-xs text-muted-foreground">{t("work.opening")}</p>}
      {draft && !isFixOpening && (
        <Problem check={check} plan={rules.fix(change, fix)} project={path} work={work} draft={draft} onDraft={onDraft} />
      )}
      {fixer && <AgentLine row={fixer} status={statusOf(fixer, "checks.fixing", "checks.fixed")} onOpen={() => onOpen(fixer)} />}
      {tester && (
        <AgentLine row={tester} status={statusOf(tester, "checks.testing", "checks.tested")} onOpen={() => onOpen(tester)}>
          <Screen address={tester.address} />
        </AgentLine>
      )}
    </CheckItem>
  );
}

/** 把 `{名稱}` 換成內容，變成一行。一次換完：任務或使用者的字裡有 `{…}` 時照原樣。 */
const fill = (template: string, values: Record<string, string>) =>
  oneLine(template.replace(/\{(\w+)\}/g, (whole, name: string) => values[name] ?? whole));

interface ProblemProps {
  check: Check;
  plan: Plan;
  /** 專案的路徑。 */
  project: string;
  work: WorkHandle;
  draft: Draft;
  onDraft: (draft: Draft | undefined) => void;
}

/** 寫一句看到什麼，交給做這個變更的 agent；旁邊寫會交給誰，或為什麼現在不能送。 */
function Problem({ check: { change, title }, plan, project, work, draft: { text, sending = false }, onDraft }: ProblemProps) {
  const { t } = useI18n();
  const id = useId();
  const justSent = plan.kind === "send" && work.isSent(plan.address) && !sending;
  const canSend = (plan.kind === "send" || plan.kind === "new") && !justSent && !sending && text.trim() !== "";

  const whereText = () => {
    if (plan.kind === "none") return reasonText(plan.reason, t);
    if (plan.kind !== "send") return t("work.openNew");
    return t(justSent ? "work.justSent" : "work.sendTo").replace("{address}", plan.address);
  };
  const send = async (event: FormEvent) => {
    event.preventDefault();
    if (!canSend) return;
    onDraft({ text, sending: true });
    const opening = plan.kind === "new" ? fill(t("checks.fixPromptNew"), { change, folder: plan.folder }) : "";
    const prompt = opening + fill(t("checks.fixPrompt"), { title, note: text.trim() });
    const isSent = await work.run(project, { ...plan, text: prompt }, t("checks.report"));
    onDraft(isSent ? undefined : { text });
  };

  return (
    <form onSubmit={(event) => void send(event)} className="flex flex-col gap-1 text-xs">
      <div className="flex gap-2">
        <Input
          autoFocus={text === ""}
          aria-label={t("checks.whatWrong")}
          aria-describedby={id}
          placeholder={t("checks.whatWrong")}
          value={text}
          autoComplete="off"
          disabled={sending}
          onChange={({ target }) => onDraft({ text: target.value })}
        />
        <StepButton type="submit" variant="outline" size="toolbar" plan={plan} disabled={!canSend}>
          {t(sending ? "card.sending" : "card.send")}
        </StepButton>
      </div>
      <StepNote id={id}>{whereText()}</StepNote>
    </form>
  );
}
