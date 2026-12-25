import { Archive, FileText, FileX2, MessagesSquare } from "lucide-react";
import {
  Button,
  EmptyState,
  planBlockedBy,
  planBlockedLabel,
  useI18n,
  type ChangeDetailPageProps,
} from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { StartIn } from "../appSettings";
import type { Board, ViewMode } from "../board";
import { NextStep, type NextStepProps } from "../components/NextStep";
import { useDocumentProps } from "../components/OpenDocument";
import { homeOf, type ProjectPage } from "../components/ProjectTabs";
import { StepNote } from "../components/StepButton";
import { RowState, stepText } from "../components/TerminalRow";
import { changeDetail, discussionDetail, firstChangeDoc, firstDiscussionDoc, titleOf, workOf, type Detail, type ShownDocs } from "../detail";
import type { Project, Row } from "../herdState";
import { useWebLinks } from "../links";
import { changeAgents, discussionAgents, type WorkRules } from "../panelRules";
import type { OpenSkills } from "../skillPicker";
import type { WorkHandle } from "../work";
import { ArchivedDetail } from "./ArchivedPage";
import { ChangePage } from "./ChangePage";
import { DiscussionPage } from "./DiscussionPage";
import { SpecDetail } from "./SpecsPage";

export interface DetailPageProps {
  detail: Detail;
  /** 從終端機旁邊打開的，停在那裡看的那一份。 */
  docs: ShownDocs;
  /** 從四頁的哪一頁打開的；「變更」頁再看停在哪一種看法。 */
  page: ProjectPage;
  mode: ViewMode;
  project: Project;
  /** 最後一次讀到的看板；還沒讀到時是 null。 */
  board: Board | null;
  /** 看板這一次讀不到的原因；由外層寫出來。 */
  problem: string | null;
  rules: WorkRules | null;
  /** 看板讀過幾次；每多一次，文件也重讀一次。 */
  reads: number;
  refresh: () => Promise<void>;
  work: WorkHandle;
  startIn: StartIn;
  /** 打開技能跳窗；`opener` 是關閉後焦點要回到的地方。 */
  onSkills: OpenSkills;
  onRevert: (change: string) => void;
  /** 進入這個 agent 的終端機。 */
  onEnter: (row: Row) => void;
  /** 再打開一頁詳情。 */
  onOpen: (detail: Detail) => void;
  /** 直接回到打開它的那一頁；這一頁詳情已經離開時，什麼也不做。 */
  onHome: () => void;
}

/** 變更與討論的詳情相同的部分，整頁與右欄都用。 */
export type SharedProps = Pick<
  ChangeDetailPageProps,
  "layout" | "tab" | "onTabChange" | "onLoaded" | "primaryAction" | "failureText" | "renderDocumentActions"
> & { refreshGen: number };

/** 主區的整頁詳情；封存或刪除之後，說明它到哪裡去了。 */
export function DetailPage(props: DetailPageProps) {
  const { detail, docs, page, mode, project, board, problem, rules, reads, work, startIn, onSkills, onEnter, onOpen, onHome } = props;
  const { t } = useI18n();
  const links = useWebLinks();
  const documents = useDocumentProps(project.path, reads);

  const { name, from } = detail;
  /** `first` 是使用者還沒選時，在終端機旁邊先看的那一份。 */
  const shared = (first: string, agents: Row[], step: Pick<NextStepProps, "about" | "steps" | "start" | "waiting">): SharedProps => ({
    ...documents,
    ...(from && docs(from.address, detail, first)),
    primaryAction: (
      <>
        {agents.map((row) => (
          <AgentButton key={row.address} row={row} onEnter={() => onEnter(row)} />
        ))}
        <NextStep
          project={project}
          work={work}
          startIn={startIn}
          onSkills={(button) => onSkills({ targets: [step.about] }, button)}
          {...step}
        />
      </>
    ),
  });
  /** 不在看板上時的說明；`found` 是現在找得到的那一份，種類不同就是已經封存。 */
  const gone = (found = detail) => {
    const isArchived = found.kind !== detail.kind;
    const marked = from && workOf(from);
    return (
      <Gone
        about={detail}
        isArchived={isArchived}
        isMarked={marked?.kind === detail.kind && marked.name === name}
        leave={t(`detail.to${homeOf(page, mode)}`)}
        onLeave={onHome}
        onOpenArchived={() => onOpen(found)}
      />
    );
  };

  const content = () => {
    const opened = { project: project.path, reads, onOpen };
    if (detail.kind === "spec") return <SpecDetail {...opened} key={name} name={name} archivedChanges={board?.archivedChanges ?? []} />;
    if (!board || !rules) return problem ? null : <p className="px-4 text-muted-foreground">{t("column.reading")}</p>;
    if (detail.kind === "change") {
      const change = board.changes.find((one) => one.name === name);
      if (!change) return gone(changeDetail(board, name));
      const steps = rules.steps(change);
      const before = planBlockedBy(change);
      const step = {
        about: { change: name },
        steps,
        start: rules.start(change),
        // 有下一步時，它旁邊已經寫了在等哪些。
        waiting: before.length > 0 && !steps.next && <StepNote>{planBlockedLabel(before, t)}</StepNote>,
      };
      const first = firstChangeDoc(change, from?.work.skill ?? null);
      return <ChangePage {...props} key={name} change={change} board={board} shared={shared(first, changeAgents(change, project.rows), step)} />;
    }
    if (detail.kind === "archived") {
      const change = board.archivedChanges.find(({ datedName }) => datedName === name);
      return change ? <ArchivedDetail {...opened} key={`archived ${name}`} change={change} board={board} /> : gone();
    }
    const { active, archived } = board.discussions;
    if (detail.kind === "archivedDiscussion") {
      const discussion = archived.find(({ slug }) => slug === name);
      return discussion ? <ArchivedDetail {...opened} key={`discussion ${name}`} discussion={discussion} board={board} /> : gone();
    }
    const discussion = active.find((one) => one.slug === name);
    if (!discussion) return gone(discussionDetail(board, name));
    const step = { about: { discussion: name }, steps: rules.discussion(discussion) };
    const agents = discussionAgents(discussion, project.rows);
    return <DiscussionPage {...props} key={name} discussion={discussion} board={board} shared={shared(firstDiscussionDoc(discussion), agents, step)} />;
  };

  return (
    <div className="min-h-0 flex-1" {...links}>
      {content()}
    </div>
  );
}

/** 正在做它的 agent；按下去進入它的終端機。 */
function AgentButton({ row, onEnter }: { row: Row; onEnter: () => void }) {
  const { t } = useI18n();
  return (
    <Button type="button" variant="outline" size="sm" title={t("detail.enter")} className="gap-1.5" onClick={onEnter}>
      <AgentIcon agent={row.agent} /> <span>{row.address}</span>{" "}
      <span className="max-w-40 truncate text-muted-foreground">{stepText(row, t)}</span>{" "}
      <RowState row={row} />
    </Button>
  );
}

interface GoneProps {
  about: Detail;
  isArchived: boolean;
  /** 終端機裡的 agent 標記著它：還沒封存的，之後才會有。 */
  isMarked: boolean;
  /** 離開這裡的按鈕。 */
  leave: string;
  onLeave: () => void;
  /** 打開封存的那一份；右欄沒有。 */
  onOpenArchived?: () => void;
}

/** 看板上沒有它時的說明，整頁與右欄都用。 */
export function Gone({ about, isArchived, isMarked, leave, onLeave, onOpenArchived }: GoneProps) {
  const { t } = useI18n();
  const { kind } = about;
  const name = titleOf(about);
  if (isMarked && !isArchived) {
    return (
      <EmptyState
        icon={kind === "change" ? FileText : MessagesSquare}
        title={t(`side.none.${kind}`).replace("{name}", name)}
        description={t(`side.none.${kind}Desc`)}
        className="h-full"
      />
    );
  }
  return (
    <EmptyState
      icon={isArchived ? Archive : FileX2}
      title={t(isArchived ? "detail.archived" : "detail.deleted").replace("{name}", name)}
      action={
        <div className="flex gap-2">
          <Button type="button" onClick={onLeave}>
            {leave}
          </Button>
          {isArchived && onOpenArchived && (
            <Button type="button" variant="outline" onClick={onOpenArchived}>
              {t("detail.openArchived")}
            </Button>
          )}
        </div>
      }
      className="h-full"
    />
  );
}
