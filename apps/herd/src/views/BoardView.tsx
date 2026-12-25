import { useEffect, useState, type ReactNode } from "react";
import { flushSync } from "react-dom";
import { Hand, Lock } from "lucide-react";
import {
  awaitingManualCount,
  BoardViewSwitch,
  Callout,
  changeStage,
  cn,
  DISCUSSION_TONE,
  KanbanBoard,
  planBlockedBy,
  planBlockedLabel,
  SEMANTIC_TONE,
  useI18n,
  type ChangeItem,
  type DiscussionItem,
} from "@speclink/ui";

import type { AgentActions } from "../agents";
import type { StartIn } from "../appSettings";
import { board, useBoard, useSearch, type ViewMode } from "../board";
import { countToTry } from "../checks";
import { CardAgent } from "../components/CardAgent";
import { DetailItem, RevertItem } from "../components/CardMenu";
import { LinesPaused } from "../components/LastLines";
import { NextStep, StepItems, type NextStepProps } from "../components/NextStep";
import { PlusButton } from "../components/PlusButton";
import { ProjectTabs, type ProjectPage } from "../components/ProjectTabs";
import { RevertChange } from "../components/RevertChange";
import type { Draft } from "../components/Say";
import { StartAllButton, StartAllNotice } from "../components/StartAll";
import { reasonText } from "../components/StepButton";
import type { Detail, ShownDocs } from "../detail";
import { toEnter, type Project, type Row } from "../herdState";
import { changeAgents, discussionAgents, offersStep, workRules } from "../panelRules";
import { useShowError } from "../showError";
import type { OpenSkills } from "../skillPicker";
import type { WorkHandle } from "../work";
import { ArchivedPage } from "./ArchivedPage";
import { DetailPage } from "./DetailPage";
import { ManualChecksPage } from "./ManualChecksPage";
import { ManualView } from "./ManualView";
import { RoadmapPage } from "./RoadmapPage";
import { SpecsPage } from "./SpecsPage";

/** 一張卡片的下一步與「⋯」裡的項目。 */
type CardStep = Pick<NextStepProps, "about" | "steps" | "start" | "waiting" | "children"> & { onSkills: NonNullable<NextStepProps["onSkills"]> };

/** 「變更」頁的標題，與緊接在後面的切換。 */
export interface PageHeading {
  title: string;
  titleExtra: ReactNode;
}

export interface BoardViewProps {
  project: Project;
  /** 使用者每次點專案都不同。 */
  visit: number;
  /** 主區正在看這個專案的終端機：頁面留在後面，捲動位置才會不變，但先不重讀。 */
  away: boolean;
  /** 停在四頁的哪一頁。 */
  page: ProjectPage;
  onPage: (page: ProjectPage) => void;
  /** 手冊停在哪一頁，是檔名；沒有的是首頁。 */
  manualPage: string | undefined;
  onManualPage: (slug: string) => void;
  /** 「變更」頁顯示看板、路線圖還是手動驗收。 */
  mode: ViewMode;
  onMode: (mode: ViewMode) => void;
  actions: AgentActions;
  work: WorkHandle;
  startIn: StartIn;
  /** 打開技能跳窗；`opener` 是關閉後焦點要回到的地方。 */
  onSkills: OpenSkills;
  /** 打開這個專案的「AI 工具」。 */
  onTools: () => void;
  /** 打開專案設定；這個專案沒有時是 undefined。 */
  onSettings: (() => void) | undefined;
  /** 還沒送出的話，以終端機編號為鍵；手動驗收的問題見 `CheckToTry`。 */
  drafts: Record<string, Draft | undefined>;
  onDraft: (key: string, draft: Draft | undefined) => void;
  onOpen: (row: Row) => void;
  /** 蓋在四頁上面的整頁詳情。 */
  detail: Detail | undefined;
  docs: ShownDocs;
  onOpenDetail: (detail: Detail) => void;
  /** 直接回到打開它的那一頁；`top` 已經不是正在看的那一頁時，什麼也不做。 */
  onCloseDetails: (top: Detail) => void;
}

/**
 * 專案主區的四頁，與蓋在上面的整頁詳情。
 * 「變更」頁：看板把變更與討論分四欄，卡片寫出誰在做、做到哪一步；路線圖依波次排列同一份資料；
 * 手動驗收列出要使用者自己試的。
 * 沒有 agent 在做的，點了打開整頁詳情。
 */
export function BoardView(props: BoardViewProps) {
  const { project, visit, away, page, onPage, manualPage, onManualPage, mode, onMode, actions, work, startIn, onSkills, onTools, onSettings, drafts, onDraft, onOpen, detail, docs, onOpenDetail, onCloseDetails } = props;
  const { path, rows } = project;
  const { t } = useI18n();
  const showError = useShowError();
  const { data, problem, reads, refresh, hold } = useBoard(path, visit);
  useEffect(() => hold(away), [hold, away]);
  /** 看得到「變更」頁。換到別頁、打開詳情或進入終端機時只藏起來：捲動位置會留著，但先不重讀，回來再補。 */
  const inView = page === "changes" && !detail && !away;
  const [query, setQuery] = useState("");
  const hits = useSearch(path, query);
  /** 展開了最後幾行的 agent。 */
  const [expanded, setExpanded] = useState<string[]>([]);
  /** 手動驗收跟著看板讀到第幾次；看不到時停住。還沒看過時是 null。 */
  const [checksReads, setChecksReads] = useState<number | null>(null);
  if (mode === "checks" && inView && checksReads !== reads) setChecksReads(reads);
  /** 使用者正在確認要不要退回的變更。 */
  const [reverting, setReverting] = useState<string | null>(null);
  const changes = data?.changes ?? [];
  const discussions = data?.discussions ?? { active: [], archived: [] };
  const rules = data && workRules(data, project, actions.list, work.coming(path));
  const batch = work.batch(path);
  /** 能一起開工的；一批還在開時不再開另一批。 */
  const startable = batch && !batch.stopped ? [] : (rules?.batch() ?? []);

  /** 點卡片或路線圖的列：有 agent 在做時進入它，沒有時打開詳情。 */
  const enter = (agents: Row[], detail: Detail) => {
    const next = toEnter(agents);
    if (next) onOpen(next);
    else onOpenDetail(detail);
  };
  const openChange = (name: string) =>
    enter(changes.filter((one) => one.name === name).flatMap((one) => changeAgents(one, rows)), { kind: "change", name });
  const openDiscussion = (slug: string) => {
    const found = discussions.active.filter((one) => one.slug === slug);
    enter(found.flatMap((one) => discussionAgents(one, rows)), { kind: "discussion", name: slug });
  };
  /** 在路線圖按搜尋的快捷鍵：先換回看板，藏著的搜尋框不能聚焦。 */
  const revealSearch = () => {
    flushSync(() => onMode("cards"));
    window.dispatchEvent(new Event("speclink:focus-search"));
  };

  /** 開始一場新的討論；接下來要由使用者說明題目，所以主區換成它。 */
  const discuss = () => {
    const plan = rules!.discuss();
    if (plan.kind === "new") {
      actions.start(path, { agent: plan.agent, prompt: plan.text, folder: plan.folder, work: plan.work });
    } else if (plan.kind === "none") {
      showError(reasonText(plan.reason, t));
    }
  };

  /** 卡片最下面：在做它的 agent，與下一步那一列。沒有那一列時，「⋯」裡的項目併進點卡片會進入的那個 agent 的「⋯」。 */
  const cardFooter = (agents: Row[], card: CardStep) => {
    const { about, steps, onSkills, children } = card;
    const isComing = work.opening(path, about) !== null || work.isQueued(path, about);
    const hasStep = agents.length === 0 || isComing || offersStep(steps, agents);
    const entered = hasStep ? undefined : toEnter(agents);
    return (
      <>
        {agents.length > 0 && (
          <div className={cn("flex flex-col divide-y divide-border", hasStep && "border-b border-border")}>
            {agents.map((row) => {
              const { address } = row;
              return (
                <CardAgent
                  key={address}
                  row={row}
                  changes={changes}
                  draft={drafts[address]}
                  onDraft={(draft) => onDraft(address, draft)}
                  expanded={expanded.includes(address)}
                  onExpand={(shown) =>
                    setExpanded((now) => (shown ? [...now, address] : now.filter((one) => one !== address)))
                  }
                  onOpen={() => onOpen(row)}
                  onClosed={(reopens) => actions.closed(path, [row], reopens)}
                  cardItems={
                    row === entered
                      ? (button) => (
                          <StepItems project={project} work={work} about={about} steps={steps} onSkills={() => onSkills(button())}>
                            {children}
                          </StepItems>
                        )
                      : undefined
                  }
                />
              );
            })}
          </div>
        )}
        {hasStep && (
          <div className="py-1.5 pl-2.5 pr-1.5">
            <NextStep project={project} work={work} startIn={startIn} note="tooltip" {...card} />
          </div>
        )}
      </>
    );
  };
  /** 變更的下一步或開工，與「⋯」裡的項目；看板的卡片與路線圖的列用同一份。 */
  const changeStep = (change: ChangeItem): CardStep => {
    const { name } = change;
    return {
      about: { change: name },
      steps: rules!.steps(change),
      start: rules!.start(change),
      onSkills: (button) => onSkills({ targets: [{ change: name }] }, button),
      children: (
        <>
          {changeAgents(change, rows).length > 0 && <DetailItem onSelect={() => onOpenDetail({ kind: "change", name })} />}
          {changeStage(change) === "in-progress" && <RevertItem onSelect={() => setReverting(name)} />}
        </>
      ),
    };
  };
  const changeFooter = (change: ChangeItem) => {
    const agents = changeAgents(change, rows);
    return cardFooter(agents, { ...changeStep(change), waiting: agents.length === 0 && waitingFor(change, t) });
  };
  const discussionFooter = (discussion: DiscussionItem) => {
    const agents = discussionAgents(discussion, rows);
    const { slug } = discussion;
    return cardFooter(agents, {
      about: { discussion: slug },
      steps: rules!.discussion(discussion),
      onSkills: (button) => onSkills({ targets: [{ discussion: slug }] }, button),
      children: agents.length > 0 && <DetailItem onSelect={() => onOpenDetail({ kind: "discussion", name: slug })} />,
    });
  };

  const loading = !data && !problem;
  // 沒有可以試的時不寫數字。
  const checksTab = { value: "checks", label: t("checks.title"), count: countToTry(changes) || undefined, icon: Hand } as const;
  /** 三種看法的標題列都一樣，切換時才不會移動。 */
  const heading = {
    title: t("board.title"),
    titleExtra: <BoardViewSwitch variant="views" value={mode} onChange={onMode} extra={checksTab} />,
  };
  const startAll = startable.length > 0 && (
    <StartAllButton
      count={startable.length}
      agent={startable[0].agent}
      onClick={() => work.startAll(path, startable)}
      onChoose={(button) => onSkills({ skill: "apply-with-worktree", targets: startable.map((plan) => plan.work) }, button)}
    />
  );
  /** 看板與路線圖沒有在看的那一個只藏起來，搜尋與捲動位置才會留著。 */
  const hiddenUnless = (shown: boolean) => ({ hidden: !shown, inert: !shown });

  const unreadable = problem && (
    <Callout role="alert" tone="warning" title={t("board.unreadable")} className={detail ? "mx-4" : "my-0"}>
      {t(problem)}
    </Callout>
  );
  const listing = (
    <div className="flex min-h-0 flex-1 flex-col gap-3 px-4 pb-4">
      {!detail && unreadable}
      {batch && (
        <StartAllNotice
          batch={batch}
          onStop={() => work.stopAll(path, "byUser")}
          onDismiss={() => work.dismissAll(path)}
        />
      )}
      <div {...hiddenUnless(mode === "cards")} className="flex min-h-0 flex-1 flex-col">
        <KanbanBoard
          {...heading}
          changes={changes}
          discussions={discussions}
          archivedChanges={data?.archivedChanges}
          planError={data?.planError}
          loading={loading}
          loadFailed={!data}
          query={query}
          onQuery={setQuery}
          fulltextHits={hits}
          onRevealSearch={mode !== "cards" && inView ? revealSearch : undefined}
          onOpenChange={openChange}
          onOpenDiscussion={openDiscussion}
          onReorder={(...move) => void board.reorder(path, ...move).catch(showError).then(refresh)}
          onDragActiveChange={(dragging) => hold(dragging || away)}
          renderChangeFooter={changeFooter}
          renderDiscussionFooter={discussionFooter}
          columnActions={{
            discussions: rules && (
              <PlusButton
                label={t("board.discuss")}
                busy={actions.starting === path}
                disabled={actions.starting !== null}
                onClick={discuss}
                iconTone={DISCUSSION_TONE.icon}
              />
            ),
            proposed: startAll,
          }}
        />
      </div>
      <div {...hiddenUnless(mode === "roadmap")} className="flex min-h-0 flex-1 flex-col">
        <RoadmapPage
          project={project}
          data={data}
          loading={loading}
          rules={rules}
          work={work}
          startIn={startIn}
          heading={heading}
          startAll={startAll}
          step={(change) => <NextStep project={project} work={work} startIn={startIn} note="tooltip" {...changeStep(change)} />}
          onOpen={onOpen}
          onOpenChange={openChange}
          onOpenDiscussion={openDiscussion}
        />
      </div>
      {/* 看過才畫，也就才讀檔案。 */}
      {mode === "checks" && checksReads !== null && (
        <ManualChecksPage
          project={project}
          changes={data && changes}
          loading={loading}
          reads={checksReads}
          refresh={refresh}
          heading={heading}
          rules={rules}
          actions={actions}
          work={work}
          drafts={drafts}
          onDraft={onDraft}
          onOpen={onOpen}
          onOpenChange={openChange}
        />
      )}
    </div>
  );
  const opened = { project: path, reads, onOpen: onOpenDetail };
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      {detail && unreadable}
      <ProjectTabs
        page={page}
        onPage={onPage}
        archived={problem ? undefined : data?.archivedChanges.length}
        covered={detail !== undefined}
        onSkills={onSkills}
        onSettings={onSettings}
      >
        {{
          changes: <LinesPaused value={!inView}>{listing}</LinesPaused>,
          archived: <ArchivedPage board={data} problem={problem} onRetry={() => void refresh()} onOpen={onOpenDetail} />,
          specs: <SpecsPage {...opened} />,
          manual: <ManualView {...opened} page={manualPage} onPageChange={onManualPage} writing={{ project, rules, list: actions.list, work, onTools }} />,
        }}
      </ProjectTabs>
      <RevertChange project={path} change={reverting} onClose={() => setReverting(null)} refresh={refresh} />
      {detail && (
        <DetailPage
          detail={detail}
          docs={docs}
          page={page}
          mode={mode}
          project={project}
          board={data}
          problem={problem}
          rules={rules}
          reads={reads}
          refresh={refresh}
          work={work}
          startIn={startIn}
          onSkills={onSkills}
          onRevert={setReverting}
          onEnter={onOpen}
          onOpen={onOpenDetail}
          onHome={() => onCloseDetails(detail)}
        />
      )}
    </div>
  );
}

/** 沒有 agent 在做時，停下來的原因，一個一行；沒有原因時是 null。 */
function waitingFor(change: ChangeItem, t: (key: string) => string) {
  const before = planBlockedBy(change);
  const manual = awaitingManualCount(change);
  if (before.length === 0 && manual === 0) return null;
  return (
    <div className="flex flex-col gap-1">
      {before.length > 0 && (
        <p title={planBlockedLabel(before, t)} className="flex items-center gap-1.5 text-muted-foreground">
          <Lock aria-hidden="true" className="h-3.5 w-3.5" />
          <span>{t("board.blocked").replace("{n}", String(before.length))}</span>
        </p>
      )}
      {manual > 0 && (
        <p className={`flex items-center gap-1.5 ${SEMANTIC_TONE.manual}`}>
          <Hand aria-hidden="true" className="h-3.5 w-3.5" />
          <span>{t("board.manual").replace("{n}", String(manual))}</span>
        </p>
      )}
    </div>
  );
}
