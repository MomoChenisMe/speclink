import { useId, useState, type ReactNode } from "react";
import { ChevronDown, Hand, SquareTerminal } from "lucide-react";
import {
  Button,
  Callout,
  Card,
  cn,
  DeltaCapSection,
  EmptyState,
  PageHeader,
  useI18n,
  type ChangeItem,
} from "@speclink/ui";

import { TERMINAL, type AgentActions } from "../agents";
import { codeLeft, sectionsOf, useManualChecks, useSpecs, type ChangeChecks, type Check } from "../checks";
import { CheckAgents, CheckItem, CheckToTry, PassButton } from "../components/CheckItem";
import type { Draft } from "../components/Say";
import type { Project, Row } from "../herdState";
import { changeAgents, type WorkRules } from "../panelRules";
import type { WorkHandle } from "../work";

export interface ManualChecksPageProps {
  project: Project;
  /** 看板上進行中的變更；還沒讀到時是 null。 */
  changes: ChangeItem[] | null;
  /** 看板還在讀；讀不到時不是。 */
  loading: boolean;
  /** 看板讀過幾次；每多一次，任務清單也重讀一次。 */
  reads: number;
  refresh: () => Promise<void>;
  viewSwitch: ReactNode;
  /** 和 `changes` 一起有。 */
  rules: WorkRules | null;
  actions: AgentActions;
  work: WorkHandle;
  drafts: Record<string, Draft | undefined>;
  onDraft: (key: string, draft: Draft | undefined) => void;
  onOpen: (row: Row) => void;
}

/** 手動驗收：各個變更的手動任務，分成現在可以試的、還在等程式寫完的，與今天通過的。 */
export function ManualChecksPage(props: ManualChecksPageProps) {
  const { project, changes, loading, reads, refresh, viewSwitch, rules, actions, work, drafts, onDraft, onOpen } = props;
  const { path, rows } = project;
  const { t } = useI18n();
  const { data, problem, pass } = useManualChecks(path, reads, refresh);
  const { now, waiting, today } = sectionsOf(data ?? { changes: [], failed: [], passed: [] }, changes ?? []);

  /** 還剩幾項程式任務、是哪個 agent 在做。 */
  const leftText = (change: ChangeItem) => {
    const doing = changeAgents(change, rows).map(({ address }) => address);
    const text = t(doing.length > 0 ? "checks.codeLeft" : "checks.codeLeftAlone");
    return text.replace("{n}", String(codeLeft(change))).replace("{agents}", doing.join("、"));
  };

  const section = {
    project: path,
    reads,
    // 開好之後主區換成它；正在開別的時不能再開。
    onTerminal:
      actions.starting === null
        ? ({ worktree }: ChangeItem) => actions.start(path, { agent: TERMINAL, folder: worktree?.path ?? path })
        : undefined,
  };
  const isEmpty = data !== null && changes !== null && [now, waiting, today, data.failed].every((some) => some.length === 0);
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto">
      <PageHeader title={t("board.title")} description={t("checks.desc")} actions={viewSwitch} />
      {problem && (
        <Callout role="alert" tone="warning" title={t("checks.unreadable")} className="my-0">
          {t(problem)}
        </Callout>
      )}
      {data?.failed.map(({ name, reason }) => (
        <Callout key={name} tone="warning" title={t("checks.failed").replace("{name}", name)} className="my-0">
          {reason}
        </Callout>
      ))}
      {(loading || (!data && !problem)) && <p className="text-muted-foreground">{t("column.reading")}</p>}
      {isEmpty && !problem && (
        <EmptyState icon={Hand} title={t("checks.empty")} description={t("checks.emptyDesc")} className="flex-1" />
      )}
      <Section {...section} title={t("checks.now")} groups={now}>
        {(check, change) => {
          const key = `${path} ${check.item}`;
          return (
            <CheckToTry
              key={check.task}
              check={check}
              change={change}
              project={project}
              rules={rules!}
              work={work}
              draft={drafts[key]}
              onDraft={(draft) => onDraft(key, draft)}
              onPass={() => pass(check, true)}
              onOpen={onOpen}
            />
          );
        }}
      </Section>
      <Section {...section} title={t("checks.waiting")} groups={waiting} note={leftText}>
        {(check) => (
          <CheckItem key={check.task} check={check}>
            <CheckAgents check={check} rows={rows} work={work} canTry={false} onOpen={onOpen} />
          </CheckItem>
        )}
      </Section>
      <Section {...section} title={t("checks.today")} groups={today}>
        {(check) => (
          <CheckItem
            key={check.task}
            check={check}
            actions={(titleId) => <PassButton describedBy={titleId} passed onPass={() => pass(check, false)} />}
          />
        )}
      </Section>
    </div>
  );
}

interface GroupProps {
  /** 專案的路徑。 */
  project: string;
  reads: number;
  /** 在變更的資料夾開終端機；現在不能開時是 undefined。 */
  onTerminal: ((change: ChangeItem) => void) | undefined;
  /** 寫在變更名稱下面。 */
  note?: (change: ChangeItem) => string;
  children: (check: Check, change: ChangeItem) => ReactNode;
}

interface SectionProps extends GroupProps {
  title: string;
  groups: ChangeChecks[];
}

/** 一段，每個變更一張卡；沒有項目時整段不畫。 */
function Section({ title, groups, ...group }: SectionProps) {
  const id = useId();
  if (groups.length === 0) return null;
  return (
    <section aria-labelledby={id} className="flex flex-col gap-2">
      <h2 id={id} className="text-base font-semibold">
        {title}
      </h2>
      {groups.map((one) => (
        <Group key={one.change.name} {...one} {...group} />
      ))}
    </section>
  );
}

/** 一個變更的項目，連同它的規格與開終端機的按鈕。 */
function Group({ change, checks, project, reads, onTerminal, note, children }: ChangeChecks & GroupProps) {
  const { name } = change;
  const { t } = useI18n();
  const [expanded, setExpanded] = useState(false);
  return (
    <Card role="group" aria-label={name} className="flex flex-col gap-3 p-4">
      <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
        <div className="min-w-0 flex-1">
          <h3 className="truncate font-mono font-semibold">{name}</h3>
          {note && <p className="text-xs text-muted-foreground">{note(change)}</p>}
        </div>
        <Button
          type="button"
          variant="subtle"
          size="sm"
          title={change.worktree?.path ?? project}
          disabled={!onTerminal}
          onClick={() => onTerminal?.(change)}
        >
          <SquareTerminal aria-hidden="true" className="h-4 w-4" />
          {t("checks.terminal")}
        </Button>
      </div>
      <ul className="flex flex-col">{checks.map((check) => children(check, change))}</ul>
      {/* 排在最後：展開時上面的項目不會移動。 */}
      <Button
        type="button"
        variant="subtle"
        size="sm"
        className="self-start"
        aria-expanded={expanded}
        onClick={() => setExpanded(!expanded)}
      >
        <ChevronDown aria-hidden="true" className={cn("h-4 w-4 transition-transform", expanded && "rotate-180")} />
        {t("checks.specs")}
      </Button>
      {expanded && <Specs project={project} change={name} reads={reads} />}
    </Card>
  );
}

/** 變更的規格，和詳情頁的規格內容相同；畫出來的時候才讀。 */
function Specs({ project, change, reads }: { project: string; change: string; reads: number }) {
  const { t } = useI18n();
  const { specs, problem } = useSpecs(project, change, reads);
  return (
    <div className="flex flex-col *:last:mb-0">
      {problem && (
        <Callout role="alert" tone="warning" title={t("checks.specsUnreadable")} className="mt-0">
          {t(problem)}
        </Callout>
      )}
      {!specs && !problem && <p className="text-muted-foreground">{t("column.reading")}</p>}
      {specs?.length === 0 && <p className="text-muted-foreground">{t("checks.noSpecs")}</p>}
      {specs?.map(({ name, text }) => <DeltaCapSection key={name} cap={name} doc={text} />)}
    </div>
  );
}
