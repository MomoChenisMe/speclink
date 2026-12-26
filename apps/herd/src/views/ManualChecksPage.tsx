import { useId, useState, type ReactNode } from "react";
import { Hand, Lock, SquareTerminal } from "lucide-react";
import {
  Button,
  Callout,
  Card,
  changeStage,
  DeltaCapSection,
  EmptyState,
  ExpandToggle,
  PageHeader,
  STAGE_PILL_TONE,
  StatusPill,
  useI18n,
  type ChangeItem,
} from "@speclink/ui";

import { TERMINAL, type AgentActions } from "../agents";
import { codeLeft, scenarioCount, sectionsOf, useManualChecks, useSpecs, type ChangeChecks, type Check } from "../checks";
import { AgentChip } from "../components/AgentChip";
import { CheckAgents, CheckItem, CheckToTry, PassButton } from "../components/CheckItem";
import type { Draft } from "../components/Say";
import { toEnter, type Project, type Row } from "../herdState";
import { changeAgents, type WorkRules } from "../panelRules";
import type { WorkHandle } from "../work";
import type { PageHeading } from "./BoardView";

export interface ManualChecksPageProps {
  project: Project;
  /** 看板上進行中的變更；還沒讀到時是 null。 */
  changes: ChangeItem[] | null;
  /** 看板還在讀；讀不到時不是。 */
  loading: boolean;
  /** 看板讀過幾次；每多一次，任務清單也重讀一次。 */
  reads: number;
  refresh: () => Promise<void>;
  heading: PageHeading;
  /** 標題列右邊的「全部做到封存」。 */
  lead: ReactNode;
  /** 和 `changes` 一起有。 */
  rules: WorkRules | null;
  actions: AgentActions;
  work: WorkHandle;
  drafts: Record<string, Draft | undefined>;
  onDraft: (key: string, draft: Draft | undefined) => void;
  onOpen: (row: Row) => void;
  /** 點變更的名稱；和點看板的卡片相同。 */
  onOpenChange: (name: string) => void;
}

/** 手動驗收：各個變更的手動任務，分成現在可以試的、還在等程式寫完的，與今天通過的。 */
export function ManualChecksPage(props: ManualChecksPageProps) {
  const { project, changes, loading, reads, refresh, heading, lead, rules, actions, work, drafts, onDraft, onOpen, onOpenChange } = props;
  const { path, rows } = project;
  const { t } = useI18n();
  const { data, problem, pass } = useManualChecks(path, reads, refresh);
  const { now, waiting, today } = sectionsOf(data ?? { changes: [], failed: [], passed: [] }, changes ?? []);

  /** 還剩幾項程式任務、是哪個 agent 在做。 */
  const leftText = (change: ChangeItem, agents: Row[]) => {
    const doing = agents.map(({ address }) => address);
    const text = t(doing.length > 0 ? "checks.codeLeft" : "checks.codeLeftAlone");
    return text.replace("{n}", String(codeLeft(change))).replace("{agents}", doing.join("、"));
  };

  const section = {
    project,
    reads,
    onOpen,
    onOpenChange,
    // 開好之後主區換成它；正在開別的時不能再開。
    onTerminal:
      actions.starting === null
        ? ({ worktree }: ChangeItem) => actions.start(path, { agent: TERMINAL, folder: worktree?.path ?? path })
        : undefined,
  };
  const isEmpty = data !== null && changes !== null && [now, waiting, today, data.failed].every((some) => some.length === 0);
  return (
    // 寬度在捲動區外面量：放在每張卡上時，WebKit 第一次排版的卡片是空的，藏起來再顯示後捲動位置會變成 0。
    <div className="@container flex min-h-0 flex-1 flex-col gap-3">
      <PageHeader title={heading.title} extra={heading.titleExtra} actions={lead} />
      {/* relative：裡面 `sr-only` 的文字以捲動區定位，才不會把整個視窗撐高。 */}
      <div className="relative min-h-0 flex-1 overflow-y-auto">
        <div className="mx-auto flex min-h-full max-w-[860px] flex-col gap-4 pb-2 pt-1">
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
      </div>
    </div>
  );
}

interface GroupProps {
  project: Project;
  reads: number;
  onOpen: (row: Row) => void;
  onOpenChange: (name: string) => void;
  /** 在變更的資料夾開終端機；現在不能開時是 undefined。 */
  onTerminal: ((change: ChangeItem) => void) | undefined;
  /** 現在還不能試的原因，排在所有項目上面；`agents` 是在做它的。 */
  note?: (change: ChangeItem, agents: Row[]) => string;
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
      <h2 id={id} className="text-[12.5px] font-semibold text-muted-foreground">
        {title}
      </h2>
      {groups.map((one) => (
        <Group key={one.change.name} {...one} {...group} />
      ))}
    </section>
  );
}

/** 一個變更的項目，連同在做它的 agent、它的規格與開終端機的按鈕。 */
function Group({ change, checks, project, reads, onOpen, onOpenChange, onTerminal, note, children }: ChangeChecks & GroupProps) {
  const { name } = change;
  const { t } = useI18n();
  const [expanded, setExpanded] = useState(false);
  const { specs, problem } = useSpecs(project.path, name, reads);
  const agents = changeAgents(change, project.rows);
  /** 點名稱會進入的 agent；沒有時打開整頁詳情。 */
  const entered = toEnter(agents);
  const stage = changeStage(change);
  return (
    <Card role="group" aria-label={name} className="flex flex-col overflow-hidden">
      <div className="flex min-h-11 items-center gap-2 border-b border-border bg-sidebar py-1.5 pl-3.5 pr-2">
        <h3 className="flex min-w-0 font-mono text-[13px] font-semibold">
          <button
            type="button"
            title={entered ? `${t("detail.enter")} ${entered.address}` : `${t("checks.openChange")} ${name}`}
            onClick={() => onOpenChange(name)}
            className="truncate rounded-sm outline-none transition-colors hover:text-primary focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring"
          >
            {name}
          </button>
        </h3>
        <StatusPill tone={STAGE_PILL_TONE[stage]}>{t(`stage.${stage}`)}</StatusPill>
        <div className="ml-auto flex shrink-0 items-center gap-1.5">
          {agents.map((row) => (
            <AgentChip key={row.address} row={row} onOpen={() => onOpen(row)} />
          ))}
          <Button
            type="button"
            variant="subtle"
            size="icon-sm"
            aria-label={t("checks.terminal")}
            title={`${t("checks.terminal")} ${change.worktree?.path ?? project.path}`}
            disabled={!onTerminal}
            onClick={() => onTerminal?.(change)}
          >
            <SquareTerminal aria-hidden="true" className="h-4 w-4" />
          </Button>
        </div>
      </div>
      {note && (
        <p className="flex items-center gap-2 border-b border-border px-3.5 py-2 text-xs text-muted-foreground">
          <Lock aria-hidden="true" className="h-3.5 w-3.5 shrink-0" />
          {note(change, agents)}
        </p>
      )}
      <ul className="flex flex-col">{checks.map((check) => children(check, change))}</ul>
      {/* 排在最後：展開時上面的項目不會移動。 */}
      <ExpandToggle
        open={expanded}
        onToggle={() => setExpanded(!expanded)}
        className="gap-2 px-3.5 py-2.5 outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring"
      >
        <span className="flex-1">{t("checks.specs")}</span>
        {specs && !problem && specs.length > 0 && (
          <>
            {" "}
            <span className="text-xs text-muted-foreground">{t("checks.scenarios").replace("{n}", String(scenarioCount(specs)))}</span>
          </>
        )}
      </ExpandToggle>
      {expanded && (
        <div className="flex flex-col border-t border-border p-4 *:last:mb-0">
          {problem && (
            <Callout role="alert" tone="warning" title={t("checks.specsUnreadable")} className="mt-0">
              {t(problem)}
            </Callout>
          )}
          {!specs && !problem && <p className="text-muted-foreground">{t("column.reading")}</p>}
          {specs?.length === 0 && <p className="text-muted-foreground">{t("checks.noSpecs")}</p>}
          {/* 和詳情頁的規格內容相同。 */}
          {specs?.map(({ name, text }) => <DeltaCapSection key={name} cap={name} doc={text} />)}
        </div>
      )}
    </Card>
  );
}
