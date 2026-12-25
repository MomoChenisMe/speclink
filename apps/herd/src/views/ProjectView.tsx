import { useCallback, useEffect, useRef, useState } from "react";
import { Bot, Plus, Sparkles, SquareTerminal } from "lucide-react";
import { Button, Callout, EmptyState, StatusPill, Tabs, TabsContent, TabsTrigger, useI18n, type ButtonProps } from "@speclink/ui";

import { offered, type AgentActions } from "../agents";
import { AgentCard } from "../components/AgentCard";
import { useLines } from "../components/LastLines";
import { BlankBar, ProjectBar } from "../components/ProjectBar";
import type { Row } from "../herdState";
import { useShowError } from "../showError";
import { isBoard, speclink, type SpeclinkStatus } from "../speclink";
import { BoardView, type BoardViewProps } from "./BoardView";
import { EnableSpeclink } from "./EnableSpeclink";

/** 專案換了 `visit` 時，也要重新確認它有沒有 Speclink。 */
export interface ProjectViewProps extends BoardViewProps {
  /** 剛從終端機按「Agent」回來：停在「Agent」，不先問要不要啟用。 */
  fromTerminal: boolean;
  /** 還沒讀完各專案的檔案，不知道裡面有沒有 agent。 */
  reading: boolean;
  /** 問到了這個專案有沒有 Speclink。 */
  onStatus: (project: string, status: SpeclinkStatus) => void;
}

/** 專案頁，連同最上面的那一列：規格在本機的是看板，其他的是每個 agent 一格。還沒有 Speclink 的專案多一頁，可以在那裡啟用。 */
export function ProjectView(props: ProjectViewProps) {
  const { project, visit, fromTerminal, reading, actions, onStatus, onSkills, onSettings, detail, onCloseDetails } = props;
  const { path, missing, rows } = project;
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
  /** 已經決定過停在哪一頁。 */
  const opened = useRef(fromTerminal);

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
  const hasBoard = isBoard(status?.state);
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

  if (checking) {
    return (
      <>
        {/* 正要打開整頁詳情時，上方已經是它的那一列。 */}
        {!detail && <BlankBar />}
        <p className="p-4 text-muted-foreground">{t("column.reading")}</p>
      </>
    );
  }
  if (hasBoard) return <BoardView {...props} />;
  return (
    <Tabs value={enables ? tab : "agents"} onValueChange={setTab} hidden={detail !== undefined} className="flex min-h-0 flex-1 flex-col">
      <ProjectBar
        onSkills={onSkills}
        onSettings={onSettings}
        action={<OpenAgent project={path} actions={actions} size="sm" />}
      >
        <AgentsTrigger rows={rows} reading={reading} />
        {enables && (
          <TabsTrigger value="speclink">
            <Sparkles aria-hidden="true" className="h-4 w-4" />
            Speclink
            <StatusPill tone="primary">{t("project.notEnabled")}</StatusPill>
          </TabsTrigger>
        )}
      </ProjectBar>
      <TabsContent value="agents" className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4">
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
        <Agents {...props} />
      </TabsContent>
      {/* 切走時只藏起來：剛啟用、還沒選從哪裡開始時，切回來才會是同一個畫面。 */}
      {enables && (
        <TabsContent
          value="speclink"
          forceMount
          hidden={tab !== "speclink"}
          className="min-h-0 flex-1 overflow-y-auto p-4"
        >
          <EnableSpeclink
            project={project}
            status={status}
            command={command}
            actions={actions}
            onRecheck={async () => {
              // 使用者可能剛在終端機裝好指令，也順手啟用了。
              await Promise.all([findCommand(true), check()]);
              // 也重新找了一次裝了哪些 agent。
              actions.refresh(false);
            }}
            onLater={status.later ? undefined : () => void later()}
            onDone={() => void check()}
          />
        </TabsContent>
      )}
    </Tabs>
  );
}

/** 「Agent」頁籤；要放在 `Tabs` 裡。 */
export function AgentsTrigger({ rows, reading }: { rows: Row[]; reading: boolean }) {
  const { t } = useI18n();
  return (
    // 還沒讀完時不知道有幾個。
    <TabsTrigger value="agents" count={reading && rows.length === 0 ? undefined : rows.length}>
      <Bot aria-hidden="true" className="h-4 w-4" />
      {t("project.agents")}
    </TabsTrigger>
  );
}

/** 在專案裡開預設的 agent。 */
export function OpenAgent(props: { project: string; actions: AgentActions } & Pick<ButtonProps, "size" | "disabled">) {
  const { project, actions: { list, starting, start }, size, disabled } = props;
  const { t } = useI18n();
  const first = list && offered(list, t).find(({ id }) => id === list.default);
  return (
    <Button type="button" size={size} disabled={disabled || starting !== null} onClick={() => start(project)}>
      <Plus aria-hidden="true" className="h-4 w-4" />
      {t("project.open").replace("{name}", first?.name ?? "agent")}
    </Button>
  );
}

function Agents({ project: { path, rows }, reading, actions, drafts, onDraft, onOpen }: ProjectViewProps) {
  const { t } = useI18n();
  const lines = useLines(rows.map(({ address }) => address));
  if (rows.length === 0) {
    if (reading) return <p className="text-muted-foreground">{t("column.reading")}</p>;
    return (
      <EmptyState
        icon={SquareTerminal}
        title={t("project.noAgents")}
        description={t("project.noAgentsDesc")}
        action={<OpenAgent project={path} actions={actions} />}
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
