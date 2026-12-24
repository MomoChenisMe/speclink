import { useCallback, useEffect, useState } from "react";
import { SquareTerminal } from "lucide-react";
import { Button, Callout, EmptyState, Tabs, TabsContent, TabsList, TabsTrigger, useI18n } from "@speclink/ui";

import { agents, offered, type AgentActions } from "../agents";
import { AgentCard, type Draft } from "../components/AgentCard";
import type { Project, Row } from "../herdState";
import { useShowError } from "../showError";
import { speclink, type SpeclinkStatus } from "../speclink";
import { EnableSpeclink } from "./EnableSpeclink";

/** 每一格的畫面多久重讀一次。3 秒內要看得到新的輸出，留一點時間給讀取。 */
const READ_MS = 2500;

/** 每個終端機目前畫面的最後幾行。視窗看不到時不讀。 */
function useLines(addresses: string[]): Record<string, string[] | null> {
  const [lines, setLines] = useState<Record<string, string[] | null>>({});
  const wanted = addresses.join();
  useEffect(() => {
    if (!wanted) return;
    let live = true;
    let reading = false;
    const read = async () => {
      if (reading || document.visibilityState === "hidden") return;
      reading = true;
      // 讀不到時留著上一次的，下一次再試。
      const cards = await agents.cards(wanted.split(",")).catch(() => null);
      reading = false;
      if (live && cards) setLines(Object.fromEntries(cards.map((card) => [card.address, card.lines])));
    };
    void read();
    const timer = setInterval(() => void read(), READ_MS);
    const onVisible = () => void read();
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      live = false;
      clearInterval(timer);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, [wanted]);
  return lines;
}

export interface ProjectViewProps {
  project: Project;
  /** 還沒讀完各專案的檔案，不知道裡面有沒有 agent。 */
  reading: boolean;
  actions: AgentActions;
  /** 還沒送出的話，以終端機編號為鍵。 */
  drafts: Record<string, Draft>;
  onDraft: (address: string, draft: Draft) => void;
  onOpen: (row: Row) => void;
}

/** 專案頁：每個 agent 一格。還沒有 Speclink 的專案多一頁，可以在那裡啟用。 */
export function ProjectView(props: ProjectViewProps) {
  const { path, missing } = props.project;
  const { t } = useI18n();
  const showError = useShowError();
  const [status, setStatus] = useState<SpeclinkStatus | null>(null);
  const [tab, setTab] = useState("agents");

  const check = useCallback(
    async (recheck: boolean) => {
      try {
        const next = await speclink.status(path, recheck);
        setStatus(next);
        return next;
      } catch (reason) {
        showError(reason);
        return null;
      }
    },
    [path, showError],
  );
  useEffect(() => {
    if (missing) return;
    void check(false).then((first) => {
      if (first && !first.later) setTab("speclink");
    });
  }, [check, missing]);

  const later = async () => {
    setTab("agents");
    try {
      await speclink.later(path);
      setStatus((now) => now && { ...now, later: true });
    } catch (reason) {
      showError(reason);
    }
  };

  const grid = <Agents {...props} />;
  if (status?.state !== "none" && status?.state !== "needsAdopt") {
    return (
      <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
        {status?.state === "broken" && (
          <Callout tone="warning" title={t("speclink.broken")} className="my-0">
            {status.reason}
          </Callout>
        )}
        {grid}
      </div>
    );
  }
  return (
    <Tabs value={tab} onValueChange={setTab} className="flex min-h-0 flex-1 flex-col">
      <TabsList className="px-4">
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
          actions={props.actions}
          onRecheck={async () => {
            await check(true);
            // 也重新找了一次裝了哪些 agent。
            props.actions.refresh(false);
          }}
          onLater={status.later ? undefined : () => void later()}
          onDone={() => void check(false)}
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
