import { useState } from "react";
import { Hand, Lock } from "lucide-react";
import {
  awaitingManualCount,
  Callout,
  changeStage,
  ConfirmDialog,
  KanbanBoard,
  planBlockedBy,
  planBlockedLabel,
  RevertBlockedDialog,
  RevertBlockedError,
  SEMANTIC_TONE,
  toRevertError,
  useI18n,
  type ChangeItem,
  type RevertBlockedInfo,
} from "@speclink/ui";

import type { AgentActions } from "../agents";
import { board, useBoard, useSearch } from "../board";
import { CardAgent } from "../components/CardAgent";
import { CardMenu, RevertItem } from "../components/CardMenu";
import type { Draft } from "../components/Say";
import type { Project, Row } from "../herdState";
import { changeAgents, discussionAgents } from "../panelRules";
import { useShowError } from "../showError";

export interface BoardViewProps {
  project: Project;
  /** 使用者每次點專案都不同。 */
  visit: number;
  actions: AgentActions;
  /** 還沒送出的話，以終端機編號為鍵。 */
  drafts: Record<string, Draft>;
  onDraft: (address: string, draft: Draft) => void;
  onOpen: (row: Row) => void;
}

/** 看板：變更與討論分四欄，卡片寫出誰在做、做到哪一步。 */
export function BoardView({ project: { path, rows }, visit, actions, drafts, onDraft, onOpen }: BoardViewProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const { data, problem, refresh, hold } = useBoard(path, visit);
  const [query, setQuery] = useState("");
  const hits = useSearch(path, query);
  /** 展開了最後幾行的 agent。 */
  const [expanded, setExpanded] = useState<string[]>([]);
  /** 使用者正在確認要不要退回的變更。 */
  const [reverting, setReverting] = useState<string | null>(null);
  const [refused, setRefused] = useState<RevertBlockedInfo | null>(null);
  const changes = data?.changes ?? [];
  const discussions = data?.discussions ?? { active: [], archived: [] };

  /** 點卡片：在等使用者的那一個，都沒有在等時是最早開的。 */
  const enter = (agents: Row[]) => {
    const next = agents.find(({ state }) => state === "blocked") ?? agents[0];
    if (next) onOpen(next);
  };

  const revert = async (change: string) => {
    try {
      await board.revert(path, change);
    } catch (reason) {
      const error = toRevertError(reason);
      if (error instanceof RevertBlockedError) {
        setRefused({ change, checkedTasks: error.checkedTasks, touchedFiles: error.touchedFiles });
      } else {
        showError(error.message);
      }
    }
    refresh();
  };

  const agentRows = (agents: Row[], onRevert?: () => void) => (
    <div className="flex flex-col gap-1.5">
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
            onRevert={onRevert}
          />
        );
      })}
    </div>
  );
  const changeFooter = (change: ChangeItem) => {
    const agents = changeAgents(change, rows);
    const onRevert = changeStage(change) === "in-progress" ? () => setReverting(change.name) : undefined;
    if (agents.length > 0) return agentRows(agents, onRevert);
    const waiting = waitingFor(change, t);
    if (!waiting && !onRevert) return null;
    return (
      <div className="flex items-center gap-2 text-xs">
        {waiting}
        {onRevert && (
          <span className="ml-auto">
            <CardMenu name={change.name}>
              <RevertItem onSelect={onRevert} />
            </CardMenu>
          </span>
        )}
      </div>
    );
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3 px-4 pb-4">
      {problem && (
        <Callout role="alert" tone="warning" title={t("board.unreadable")} className="my-0">
          {t(problem)}
        </Callout>
      )}
      <KanbanBoard
        changes={changes}
        discussions={discussions}
        archivedChanges={data?.archivedChanges}
        planError={data?.planError}
        loading={!data && !problem}
        loadFailed={!data}
        query={query}
        onQuery={setQuery}
        fulltextHits={hits}
        onOpenChange={(name) => enter(changes.filter((one) => one.name === name).flatMap((one) => changeAgents(one, rows)))}
        onOpenDiscussion={(slug) =>
          enter(discussions.active.filter((one) => one.slug === slug).flatMap((one) => discussionAgents(one, rows)))
        }
        onReorder={(...move) => void board.reorder(path, ...move).catch(showError).then(refresh)}
        onDragActiveChange={hold}
        renderChangeFooter={changeFooter}
        renderDiscussionFooter={(discussion) => {
          const agents = discussionAgents(discussion, rows);
          return agents.length > 0 && agentRows(agents);
        }}
      />
      <ConfirmDialog
        open={reverting !== null}
        onOpenChange={(open) => !open && setReverting(null)}
        title={t("board.revertTitle")}
        description={t("board.revertDesc").replace("{name}", reverting ?? "")}
        confirmLabel={t("board.revertConfirm")}
        onConfirm={() => void (reverting && revert(reverting))}
      />
      <RevertBlockedDialog info={refused} onClose={() => setRefused(null)} />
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
