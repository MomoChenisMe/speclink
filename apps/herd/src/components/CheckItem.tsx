import { useId, useState, type FormEvent, type ReactNode } from "react";
import { Check as CheckIcon } from "lucide-react";
import { Badge, Button, InlineMarks, Input, useI18n, type ChangeItem, type StatusPillLabel } from "@speclink/ui";

import type { Check } from "../checks";
import { byCreated, needsUser, type Project, type Row } from "../herdState";
import { isBusy, isFree, oneLine, type ReadyPlan, type WorkRules } from "../panelRules";
import { useShowError } from "../showError";
import type { WorkHandle } from "../work";
import { AgentLine, Screen } from "./CardAgent";
import type { Draft } from "./Say";
import { planText, StepButton, StepNote } from "./StepButton";
import { stateLabel } from "./TerminalRow";

export interface CheckItemProps {
  check: Check;
  /** 文字旁邊的動作，`titleId` 用來說明是哪一項的；卡片窄的時候換到文字下面。 */
  actions?: (titleId: string) => ReactNode;
  /** 排在文字與動作下面。 */
  children?: ReactNode;
}

/** 一項手動任務：編號、標題、做法與怎樣算通過。所在的頁面要是 `@container`，而且在捲動區外面。 */
export function CheckItem({ check: { number, title, how, verify }, actions, children }: CheckItemProps) {
  const { t } = useI18n();
  const id = useId();
  return (
    <li className="flex items-start gap-3 border-b border-border px-3.5 py-3">
      {number && (
        <Badge variant="code" className="mt-0.5 shrink-0">
          {number}
        </Badge>
      )}
      <div className="grid min-w-0 flex-1 grid-cols-[minmax(0,1fr)] gap-x-3 gap-y-2 @min-[640px]:grid-cols-[minmax(0,1fr)_auto]">
        <div className="flex flex-col gap-0.5">
          <h4 id={id} className="text-sm">
            <InlineMarks text={title} />
          </h4>
          {how && (
            <p className="text-xs leading-relaxed text-muted-foreground">
              <InlineMarks text={how} />
            </p>
          )}
          {verify && (
            <p className="text-xs leading-relaxed text-muted-foreground">
              {t("checks.verify")}
              <InlineMarks text={verify} />
            </p>
          )}
        </div>
        {actions && <div className="flex flex-wrap items-center gap-1.5 self-start">{actions(id)}</div>}
        {/* 裡面的都沒有要畫時，不留空格。 */}
        <div className="flex flex-col gap-2 empty:hidden @min-[640px]:col-span-2">{children}</div>
      </div>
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
      variant="outline"
      size="sm"
      className="gap-1.5"
      disabled={writing}
      aria-describedby={describedBy}
      onClick={() => void pass()}
    >
      {!passed && <CheckIcon aria-hidden="true" className="h-3.5 w-3.5" />}
      {t(passed ? "checks.undo" : "checks.pass")}
    </Button>
  );
}

const fixing = ({ item }: Check) => `fix:${item}`;
const testing = ({ item }: Check) => `test:${item}`;
/** 標籤是 `label` 的 agent；有好幾個時是最後開的。 */
const agentOn = (rows: Row[], label: string) =>
  byCreated(rows.filter(({ agent, work }) => agent !== "terminal" && work.check === label)).pop();

interface CheckAgentsProps {
  check: Check;
  rows: Row[];
  work: WorkHandle;
  /** 這一項現在可以試；還在等程式寫完時不是。 */
  canTry: boolean;
  onOpen: (row: Row) => void;
}

/** 正在處理或代測這一項的 agent；代測的列出它最後幾行。 */
export function CheckAgents({ check, rows, work, canTry, onOpen }: CheckAgentsProps) {
  const fixer = agentOn(rows, fixing(check));
  const tester = agentOn(rows, testing(check));
  /** 停下來等使用者或出錯的，照它自己的寫。 */
  const statusOf = (row: Row, during: string, after: StatusPillLabel | null): StatusPillLabel | null => {
    if (needsUser(row)) return stateLabel(row);
    if (row.state === "working" || work.isStarting(row.address)) return { key: during, tone: "progress", busy: true };
    return isFree(row) ? after : null;
  };
  if (!fixer && !tester) return null;
  return (
    // 抵掉 agent 自己的內距，標誌才會和上面的文字對齊。
    <div className="-mx-2.5 flex flex-col gap-2">
      {fixer && (
        <AgentLine
          row={fixer}
          status={statusOf(fixer, "checks.fixing", canTry ? { key: "checks.fixed", tone: "success" } : stateLabel(fixer))}
          writesState
          onOpen={() => onOpen(fixer)}
        />
      )}
      {tester && (
        <AgentLine
          row={tester}
          status={statusOf(tester, "checks.testing", { key: "checks.tested", tone: "success" })}
          writesState
          onOpen={() => onOpen(tester)}
        >
          <Screen address={tester.address} />
        </AgentLine>
      )}
    </div>
  );
}

export interface CheckToTryProps {
  check: Check;
  change: ChangeItem;
  project: Project;
  rules: WorkRules;
  work: WorkHandle;
  /** 寫到一半的問題；沒有在寫時是 undefined。由外面保管，使用者去看別頁再回來時還在。 */
  draft: Draft | undefined;
  onDraft: (draft: Draft | undefined) => void;
  onPass: () => Promise<void>;
  onOpen: (row: Row) => void;
}

/** 現在可以試的一項：通過、把問題交給 agent，或請 agent 代測。處理它的 agent 列在下面。 */
export function CheckToTry(props: CheckToTryProps) {
  const { check, change, project, rules, work, draft, onDraft, onPass, onOpen } = props;
  const { path, rows } = project;
  const { t } = useI18n();
  const [fix, test] = [fixing(check), testing(check)];
  const tester = agentOn(rows, test);
  const isFixOpening = work.isOpeningFor(path, fix);
  const isTestOpening = work.isOpeningFor(path, test);
  const isTesting = tester !== undefined && (isBusy(tester) || work.isStarting(tester.address));
  const testPlan = rules.test(change, test);
  const runTest = () => {
    const text = fill(t("checks.testPrompt"), { change: change.name, task: check.text });
    if (testPlan) void work.run(path, { ...testPlan, text }, t("checks.test"));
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
        plan={(!isTestOpening && testPlan) || undefined}
        disabled={!testPlan || isTestOpening || isTesting}
        aria-busy={isTestOpening}
        aria-describedby={titleId}
        onClick={runTest}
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
      <CheckAgents check={check} rows={rows} work={work} canTry onOpen={onOpen} />
    </CheckItem>
  );
}

/** 把 `{名稱}` 換成內容，變成一行。一次換完：任務或使用者的字裡有 `{…}` 時照原樣。 */
const fill = (template: string, values: Record<string, string>) =>
  oneLine(template.replace(/\{(\w+)\}/g, (whole, name: string) => values[name] ?? whole));

interface ProblemProps {
  check: Check;
  plan: ReadyPlan;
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
      <StepNote id={id}>{planText(plan, justSent ? plan.address : undefined, t)}</StepNote>
    </form>
  );
}
