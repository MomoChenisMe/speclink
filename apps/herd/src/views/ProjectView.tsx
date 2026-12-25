import { useCallback, useEffect, useRef, useState } from "react";
import { SquareTerminal } from "lucide-react";
import { Button, Callout, EmptyState, Tabs, TabsContent, TabsList, TabsTrigger, useI18n } from "@speclink/ui";

import { offered } from "../agents";
import { AgentCard } from "../components/AgentCard";
import { useLines } from "../components/LastLines";
import { useShowError } from "../showError";
import { speclink, type SpeclinkStatus } from "../speclink";
import { BoardView, type BoardViewProps } from "./BoardView";
import { EnableSpeclink } from "./EnableSpeclink";

/** 專案換了 `visit` 時，也要重新確認它有沒有 Speclink。 */
export interface ProjectViewProps extends BoardViewProps {
  /** 還沒讀完各專案的檔案，不知道裡面有沒有 agent。 */
  reading: boolean;
  /** 問到了這個專案有沒有 Speclink。 */
  onStatus: (project: string, status: SpeclinkStatus) => void;
}

/** 專案頁：規格在本機的是看板，其他的是每個 agent 一格。還沒有 Speclink 的專案多一頁，可以在那裡啟用。 */
export function ProjectView(props: ProjectViewProps) {
  const { project, visit, onStatus, detail, onCloseDetails } = props;
  const { path, missing } = project;
  const { t } = useI18n();
  const showError = useShowError();
  const [status, setStatus] = useState<SpeclinkStatus | null>(null);
  /** 確認過的是哪一次 `visit`；還沒確認過時是 null。 */
  const [checked, setChecked] = useState(missing ? visit : null);
  /** 還不知道要顯示看板還是格子。 */
  const checking = checked === null;
  /** 找不找得到 `speclink` 指令；還沒問到時是 null。 */
  const [command, setCommand] = useState<boolean | null>(null);
  const [tab, setTab] = useState("agents");
  const opened = useRef(false);

  const check = useCallback(async () => {
    try {
      const next = await speclink.status(path);
      setStatus(next);
      onStatus(path, next);
      return next;
    } catch (reason) {
      showError(reason);
      return null;
    }
  }, [path, showError, onStatus]);
  const findCommand = useCallback(
    (recheck: boolean) => speclink.command(recheck).then(setCommand, showError),
    [showError],
  );
  useEffect(() => {
    if (missing) return;
    void check().then((next) => {
      setChecked(visit);
      // 只有剛打開時決定停在哪一頁；再點一次專案時留在使用者選的那一頁。
      if (!opened.current && next && !next.later) setTab("speclink");
      opened.current = true;
    });
  }, [check, missing, visit]);
  const hasBoard = status?.state === "ready";
  // 詳情疊在看板上；看板沒有了，標題列也要換回專案的。正在重新確認時，等問到了再決定。
  const isChecked = missing || checked === visit;
  useEffect(() => {
    if (detail && isChecked && !hasBoard) onCloseDetails(detail);
  }, [detail, isChecked, hasBoard, onCloseDetails]);
  // 可能要等好幾秒，只有能啟用的專案才問，也不擋住畫面。
  const enables = status?.state === "none" || status?.state === "needsAdopt";
  useEffect(() => {
    if (enables) void findCommand(false);
  }, [enables, findCommand, visit]);

  const later = async () => {
    setTab("agents");
    try {
      await speclink.later(path);
      setStatus((now) => now && { ...now, later: true });
    } catch (reason) {
      showError(reason);
    }
  };

  if (checking) return <p className="px-4 text-muted-foreground">{t("column.reading")}</p>;
  if (hasBoard) return <BoardView {...props} />;
  const grid = <Agents {...props} />;
  if (!enables) {
    return (
      <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
        {status?.state === "broken" && (
          <Callout tone="warning" title={t("speclink.broken")} className="my-0">
            {status.reason}
          </Callout>
        )}
        {status?.state === "remote" && (
          <Callout tone="note" title={t("project.remote")} className="my-0">
            {t("project.remoteDesc")}
          </Callout>
        )}
        {grid}
      </div>
    );
  }
  return (
    <Tabs value={tab} onValueChange={setTab} className="flex min-h-0 flex-1 flex-col">
      <TabsList variant="strip" className="shrink-0 pt-0">
        <TabsTrigger value="agents">{t("project.agents")}</TabsTrigger>
        <TabsTrigger value="speclink">Speclink</TabsTrigger>
      </TabsList>
      <TabsContent value="agents" className="min-h-0 flex-1 overflow-y-auto p-4">
        {grid}
      </TabsContent>
      {/* 切走時只藏起來：剛啟用、還沒選從哪裡開始時，切回來才會是同一個畫面。 */}
      <TabsContent
        value="speclink"
        forceMount
        hidden={tab !== "speclink"}
        className="min-h-0 flex-1 overflow-y-auto p-4"
      >
        <EnableSpeclink
          project={path}
          status={status}
          command={command}
          actions={props.actions}
          onRecheck={async () => {
            // 使用者可能剛在終端機裝好指令，也順手啟用了。
            await Promise.all([findCommand(true), check()]);
            // 也重新找了一次裝了哪些 agent。
            props.actions.refresh(false);
          }}
          onLater={status.later ? undefined : () => void later()}
          onDone={() => void check()}
        />
      </TabsContent>
    </Tabs>
  );
}

function Agents({ project: { path, rows }, reading, actions, drafts, onDraft, onOpen }: ProjectViewProps) {
  const { t } = useI18n();
  const lines = useLines(rows.map(({ address }) => address));
  if (rows.length === 0) {
    if (reading) return <p className="text-muted-foreground">{t("column.reading")}</p>;
    const { list, starting, start } = actions;
    const first = list && offered(list, t).find(({ id }) => id === list.default);
    return (
      <EmptyState
        icon={SquareTerminal}
        title={t("project.noAgents")}
        description={t("project.noAgentsDesc")}
        action={
          <Button type="button" disabled={starting !== null} onClick={() => start(path)}>
            {t("project.open").replace("{name}", first?.name ?? "agent")}
          </Button>
        }
      />
    );
  }
  return (
    <div className="grid grid-cols-[repeat(auto-fill,minmax(320px,1fr))] gap-3">
      {rows.map((row) => (
        <AgentCard
          key={row.address}
          row={row}
          lines={lines[row.address]}
          draft={drafts[row.address]}
          onDraft={(draft) => onDraft(row.address, draft)}
          onOpen={() => onOpen(row)}
          onClosed={(reopens) => actions.closed(path, [row], reopens)}
        />
      ))}
    </div>
  );
}
