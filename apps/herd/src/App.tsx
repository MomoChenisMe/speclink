import { useCallback, useEffect, useState } from "react";
import { CircleCheck, FolderPlus, MousePointerClick } from "lucide-react";
import { Button, Callout, EmptyState, Toaster, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { AgentIcon } from "./agentIcons";
import { applyAppearance, saveAppearance, type Appearance, type AppSettings } from "./appSettings";
import { AddProjectDialog } from "./components/AddProjectDialog";
import { ConnectionNotice } from "./components/ConnectionNotice";
import { GuideConsentDialog } from "./components/GuideConsentDialog";
import { GuideDiffDialog } from "./components/GuideDiffDialog";
import { GuideUpdated } from "./components/GuideUpdated";
import { LastLines } from "./components/LastLines";
import { ProjectColumn } from "./components/ProjectColumn";
import { doingText } from "./components/TerminalRow";
import { useGuide, type Written } from "./guide";
import { useHerdState, type Row } from "./herdState";
import { SettingsView } from "./views/SettingsView";

/** 選到的終端機；`ended` 是它已經從清單消失。 */
interface Selection {
  project: string;
  address: string;
  ended: boolean;
}

export function App({ settings }: { settings: AppSettings }) {
  const { t } = useI18n();
  const state = useHerdState();
  const guide = useGuide(state?.connection.state === "connected");
  const [selection, setSelection] = useState<Selection | null>(null);
  const [adding, setAdding] = useState(false);
  const [appearance, setAppearance] = useState(settings.appearance);
  const [inSettings, setInSettings] = useState(false);
  const closeSettings = useCallback(() => setInSettings(false), []);
  /** 這次打開已經問過要不要寫入「Herdr 用法」。設定檔壞掉時不知道使用者以前怎麼選，這次就不問。 */
  const [asked, setAsked] = useState(settings.backup !== null);
  const [comparing, setComparing] = useState<Written | null>(null);
  const { updated, refresh } = guide;
  useEffect(() => {
    if (updated.length === 0) return;
    toast(t("updated.title"), {
      id: "guide-updated",
      duration: Infinity,
      description: <GuideUpdated files={updated} onCompare={setComparing} onRestored={() => void refresh()} />,
    });
  }, [updated, refresh, t]);
  if (!state) return null;

  const { connection, projects, found, notice, reading } = state;
  const connected = connection.state === "connected";
  const selected = selection?.ended ? null : selection;
  const isSelected = (item: Row) => item.address === selected?.address;
  const owner = projects.find((project) => project.rows.some(isSelected));
  const row = owner?.rows.find(isSelected);
  // 斷線時清單是空的，不代表終端機結束；整個專案被移出清單時也不是。
  if (selected && connected && !row) {
    const listed = projects.some((project) => project.path === selected.project);
    setSelection(listed ? { ...selected, ended: true } : null);
  }
  // 移出裡層的專案，或 agent 換了資料夾之後，它改列在另一個專案底下。
  if (selected && owner && owner.path !== selected.project) setSelection({ ...selected, project: owner.path });

  const act = (action: Promise<void>) => {
    action.catch((reason) => toast.error(t(String(reason))));
  };

  const chooseAppearance = (next: Appearance) => {
    const show = (value: Appearance) => {
      setAppearance(value);
      applyAppearance(value);
    };
    show(next);
    saveAppearance(next).catch((reason) => {
      show(appearance);
      toast.error(t(String(reason)));
    });
  };

  const content = () => {
    if (inSettings) {
      return (
        <SettingsView
          connection={connection}
          appearance={appearance}
          onAppearance={chooseAppearance}
          guide={guide}
          onClose={closeSettings}
        />
      );
    }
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
        reading={reading}
        selected={inSettings ? null : (row?.address ?? null)}
        inSettings={inSettings}
        onSelect={(project, address) => {
          setSelection({ project: project.path, address, ended: false });
          setInSettings(false);
        }}
        onAdd={() => setAdding(true)}
        onSettings={() => setInSettings(true)}
        onAction={act}
      />
      <main className="flex min-w-0 flex-1 flex-col">
        <div data-tauri-drag-region="deep" className="flex h-12 shrink-0 select-none items-center gap-2 px-4">
          {inSettings && (
            <>
              <span className="font-medium">{t("settings.title")}</span>
              <Button type="button" variant="outline" size="sm" className="ml-auto" onClick={closeSettings}>
                {t("settings.done")}
              </Button>
            </>
          )}
          {!inSettings && connected && row && (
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
        {settings.backup && (
          <Callout tone="warning" title={t("notice.settingsReset")} className="mx-4 mt-0">
            {t("notice.settingsResetDesc").replace("{path}", settings.backup)}
          </Callout>
        )}
        <div className="flex min-h-0 flex-1 flex-col">{content()}</div>
      </main>
      {adding && <AddProjectDialog found={found} reading={reading} onClose={() => setAdding(false)} />}
      {guide.status && guide.asking.length > 0 && !asked && !adding && (
        <GuideConsentDialog
          agents={guide.asking}
          content={guide.status.content}
          onClose={() => {
            setAsked(true);
            void refresh();
          }}
        />
      )}
      {comparing && <GuideDiffDialog agent={comparing} onClose={() => setComparing(null)} />}
      <Toaster />
    </div>
  );
}
