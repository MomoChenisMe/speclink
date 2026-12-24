import type { ReactNode } from "react";
import { planBlockedBy, RoadmapView, useI18n } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import type { Board } from "../board";
import { AgentLine } from "../components/CardAgent";
import { NextStep } from "../components/NextStep";
import { WriteCut } from "../components/WriteCut";
import type { Project, Row } from "../herdState";
import { changeAgents, discussionAgents, type WorkRules } from "../panelRules";
import type { WorkHandle } from "../work";

export interface RoadmapPageProps {
  project: Project;
  /** 還沒讀到，或讀不到時是 null。 */
  data: Board | null;
  loading: boolean;
  rules: WorkRules | null;
  work: WorkHandle;
  startIn: StartIn;
  viewSwitch: ReactNode;
  /** 切換左邊的「全部開工」。 */
  startAll: ReactNode;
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
  viewSwitch,
  startAll,
  onOpen,
  onOpenChange,
  onOpenDiscussion,
}: RoadmapPageProps) {
  const { rows } = project;
  const { t } = useI18n();
  const changes = data?.changes ?? [];
  // 討論沒有 agent 時點了不會有反應，名稱就不做成連結。
  const talking = (data?.discussions.active ?? []).filter((one) => discussionAgents(one, rows).length > 0);

  const stationAction = (name: string) => {
    const change = changes.find((one) => one.name === name)!;
    return (
      <div className="flex flex-col gap-1.5">
        {changeAgents(change, rows).map((row) => (
          <AgentLine key={row.address} row={row} onOpen={() => onOpen(row)} />
        ))}
        {/* 在等前面的變更時，那一列自己會寫出在等哪些。 */}
        {planBlockedBy(change).length === 0 && (
          <NextStep
            project={project}
            work={work}
            startIn={startIn}
            about={{ change: name }}
            steps={rules!.steps(change)}
            start={rules!.start(change)}
            hideMenu
          />
        )}
      </div>
    );
  };

  return (
    <RoadmapView
      title={t("board.title")}
      description={t("roadmap.pageDesc")}
      changes={changes}
      next={data?.next ?? null}
      unpromotedCuts={data?.unpromotedCuts ?? []}
      planError={data?.planError ?? null}
      discussions={{ active: talking, archived: [] }}
      loading={loading}
      loadFailed={!data}
      viewSwitch={viewSwitch}
      headerAction={startAll}
      onOpenChange={onOpenChange}
      onOpenDiscussion={onOpenDiscussion}
      renderStationAction={stationAction}
      renderCutAction={(cut) => (
        <WriteCut project={project} rules={rules!} work={work} startIn={startIn} cut={cut} onOpen={onOpen} />
      )}
    />
  );
}
