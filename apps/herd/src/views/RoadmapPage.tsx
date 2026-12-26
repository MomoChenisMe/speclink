import type { ReactNode } from "react";
import { planBlockedBy, RoadmapView, StatusText, useI18n, type ChangeItem } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import type { Board } from "../board";
import { AgentChip } from "../components/AgentChip";
import { doingText, stateLabel, stepText } from "../components/TerminalRow";
import { WriteCut } from "../components/WriteCut";
import { waitingOrFirst, needsUser, type Project, type Row } from "../herdState";
import { changeAgents, offersStep, type WorkRules } from "../panelRules";
import type { WorkHandle } from "../work";
import type { PageHeading } from "./BoardView";

export interface RoadmapPageProps {
  project: Project;
  /** 還沒讀到，或讀不到時是 null。 */
  data: Board | null;
  loading: boolean;
  rules: WorkRules | null;
  work: WorkHandle;
  startIn: StartIn;
  heading: PageHeading;
  /** 「全部做到封存」，在「全部開工」左邊。 */
  lead: ReactNode;
  /** 右上角的「全部開工」。 */
  startAll: ReactNode;
  /** 變更的下一步或開工，和看板卡片上的同一份。 */
  step: (change: ChangeItem) => ReactNode;
  onOpen: (row: Row) => void;
  onOpenChange: (name: string) => void;
  onOpenDiscussion: (slug: string) => void;
}

/** 路線圖：依波次排列變更，每一列寫出誰在做，並放上和看板卡片同一顆的開工或下一步；尚未轉出的刀可以寫提案。 */
export function RoadmapPage({
  project,
  data,
  loading,
  rules,
  work,
  startIn,
  heading,
  lead,
  startAll,
  step,
  onOpen,
  onOpenChange,
  onOpenDiscussion,
}: RoadmapPageProps) {
  const { rows } = project;
  const { t } = useI18n();
  const changes = data?.changes ?? [];

  const find = (name: string) => changes.find((one) => one.name === name)!;
  const stationAction = (name: string) => {
    const change = find(name);
    const agents = changeAgents(change, rows);
    // 在等前面的變更時沒有按鈕，那一列自己會寫出在等哪些。
    const isBlocked = planBlockedBy(change).length > 0;
    if (agents.length === 0 && isBlocked) return null;
    // agent 還在忙時，這一列只有它自己。
    const hasStep = offersStep(rules!.steps(change), agents, work.pending(project.path, { change: name }) !== null);
    return (
      <>
        {agents.map((row) => (
          <AgentChip key={row.address} row={row} onOpen={() => onOpen(row)} />
        ))}
        {!isBlocked && hasStep && step(change)}
      </>
    );
  };

  /** 在等使用者的那個 agent 正在做的事，都沒有在等時是最早開的；其他的寫在各自的滑鼠提示裡。 */
  const stationNote = (name: string) => {
    const row = waitingOrFirst(changeAgents(find(name), rows));
    if (!row) return null;
    const state = stateLabel(row);
    if (!state || !needsUser(row)) return stepText(row, t);
    return (
      <StatusText tone={state.tone} className="whitespace-normal">
        {doingText(row, t)}
      </StatusText>
    );
  };

  return (
    <RoadmapView
      {...heading}
      changes={changes}
      next={data?.next ?? null}
      unpromotedCuts={data?.unpromotedCuts ?? []}
      planError={data?.planError ?? null}
      discussions={data?.discussions ?? { active: [], archived: [] }}
      loading={loading}
      loadFailed={!data}
      headerAction={
        <>
          {lead}
          {startAll}
        </>
      }
      onOpenChange={onOpenChange}
      onOpenDiscussion={onOpenDiscussion}
      renderStationAction={stationAction}
      renderStationNote={stationNote}
      renderCutAction={(cut) => (
        <WriteCut project={project} rules={rules!} work={work} startIn={startIn} cut={cut} onOpen={onOpen} />
      )}
    />
  );
}
