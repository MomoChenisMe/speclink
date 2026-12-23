import { useState } from "react";
import { CircleCheck, FolderPlus, MousePointerClick } from "lucide-react";
import { Button, Callout, EmptyState, useI18n } from "@speclink/ui";

import { AgentIcon } from "./agentIcons";
import { AddProjectDialog } from "./components/AddProjectDialog";
import { ConnectionNotice } from "./components/ConnectionNotice";
import { LastLines } from "./components/LastLines";
import { ProjectColumn } from "./components/ProjectColumn";
import { doingText } from "./components/TerminalRow";
import { useHerdState } from "./herdState";

/** 選到的終端機；`ended` 是它已經從清單消失。 */
interface Selection {
  project: string;
  address: string;
  ended: boolean;
}

export function App() {
  const { t } = useI18n();
  const state = useHerdState();
  const [selection, setSelection] = useState<Selection | null>(null);
  const [adding, setAdding] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  if (!state) return null;

  const { connection, projects, found, notice } = state;
  const connected = connection.state === "connected";
  const selected = selection?.ended ? null : selection;
  const row = projects.flatMap((project) => project.rows).find((item) => item.address === selected?.address);
  // 斷線時清單是空的，不代表終端機結束；整個專案被移出清單時也不是。
  if (selected && connected && !row) {
    const listed = projects.some((project) => project.path === selected.project);
    setSelection(listed ? { ...selected, ended: true } : null);
  }

  const act = (action: Promise<void>) => {
    setFailure(null);
    action.catch((reason) => setFailure(String(reason)));
  };

  const content = () => {
    if (!connected) return <ConnectionNotice connection={connection} />;
    if (row) return <LastLines key={row.address} address={row.address} />;
    if (projects.length === 0) {
      return (
        <EmptyState
          icon={FolderPlus}
          title={t("main.noProjects")}
          description={t("main.noProjectsDesc")}
          action={
            <Button type="button" onClick={() => setAdding(true)}>
              {t("add.title")}
            </Button>
          }
          className="h-full"
        />
      );
    }
    if (selection?.ended) {
      return (
        <EmptyState
          icon={CircleCheck}
          title={t("main.ended").replace("{address}", selection.address)}
          description={t("main.endedDesc")}
          className="h-full"
        />
      );
    }
    return (
      <EmptyState
        icon={MousePointerClick}
        title={t("main.noSelection")}
        description={t("main.noSelectionDesc")}
        className="h-full"
      />
    );
  };

  return (
    <div className="flex h-screen bg-background text-[13px] text-foreground">
      <ProjectColumn
        projects={projects}
        connected={connected}
        selected={row?.address ?? null}
        onSelect={(project, address) => setSelection({ project: project.path, address, ended: false })}
        onAdd={() => setAdding(true)}
        onAction={act}
      />
      <main className="flex min-w-0 flex-1 flex-col">
        <div data-tauri-drag-region="deep" className="flex h-12 shrink-0 select-none items-center gap-2 px-4">
          {connected && row && (
            <>
              <AgentIcon agent={row.agent} />
              <span className="font-medium">{row.address}</span>
              <span className="truncate">{doingText(row.doing, t)}</span>
              <span title={row.folder} className="ml-auto max-w-[50%] truncate text-xs text-muted-foreground">
                {row.folder}
              </span>
            </>
          )}
        </div>
        {notice && (
          <Callout tone="warning" title={t("notice.projectsReset")} className="mx-4 mt-0">
            {t("notice.projectsResetDesc").replace("{path}", notice.backup)}
          </Callout>
        )}
        {failure && (
          <Callout role="alert" tone="caution" title={t("column.actionFailed")} className="mx-4 mt-0">
            {t(failure)}
          </Callout>
        )}
        <div className="flex min-h-0 flex-1 flex-col">{content()}</div>
      </main>
      {adding && <AddProjectDialog found={found} onClose={() => setAdding(false)} />}
    </div>
  );
}
