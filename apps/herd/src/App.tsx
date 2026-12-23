import { useCallback, useEffect, useState } from "react";
import { CircleCheck, FolderPlus, MousePointerClick } from "lucide-react";
import { Button, Callout, cn, EmptyState, Toaster, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import type { AppSettings } from "./appSettings";
import { AddProjectDialog } from "./components/AddProjectDialog";
import { ConnectionNotice } from "./components/ConnectionNotice";
import { GuideConsentDialog } from "./components/GuideConsentDialog";
import { GuideDiffDialog } from "./components/GuideDiffDialog";
import { GuideUpdated } from "./components/GuideUpdated";
import { ProjectColumn } from "./components/ProjectColumn";
import { TerminalCard } from "./components/TerminalCard";
import { useGuide, type Written } from "./guide";
import { useHerdState, type Row } from "./herdState";
import { useShowError } from "./showError";
import { SettingsView } from "./views/SettingsView";

/** 保持連線的終端機數量。 */
const KEEP = 8;

/** 選到的終端機；`row` 是最後一次看到的資料，`ended` 是它已經結束。 */
interface Selection {
  project: string;
  row: Row;
  ended: boolean;
}

/** Speclink Herd 是不是使用者正在操作的視窗。 */
function useWindowFocused(): boolean {
  const [focused, setFocused] = useState(() => document.hasFocus());
  useEffect(() => {
    const onChange = ({ type }: Event) => setFocused(type === "focus");
    window.addEventListener("focus", onChange);
    window.addEventListener("blur", onChange);
    return () => {
      window.removeEventListener("focus", onChange);
      window.removeEventListener("blur", onChange);
    };
  }, []);
  return focused;
}

export function App({ settings }: { settings: AppSettings }) {
  const { t } = useI18n();
  const showError = useShowError();
  const state = useHerdState();
  const guide = useGuide(state?.connection.state === "connected");
  const [selection, setSelection] = useState<Selection | null>(null);
  /** 最近看過的終端機，最後一個是最近的。 */
  const [recent, setRecent] = useState<string[]>([]);
  const [picks, setPicks] = useState(0);
  const [adding, setAdding] = useState(false);
  const focused = useWindowFocused();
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
      // 不會自己消失，對話框開著時先藏起來，免得蓋住對話框的按鈕。
      className: "[body:has([role=alertdialog])_&]:invisible",
      description: <GuideUpdated files={updated} onCompare={setComparing} onRestored={() => void refresh()} />,
    });
  }, [updated, refresh, t]);
  if (!state) return null;

  const { connection, projects, found, notice, reading } = state;
  const connected = connection.state === "connected";
  const selected = selection?.ended ? null : selection;
  const isSelected = (item: Row) => item.address === selected?.row.address;
  const owner = projects.find((project) => project.rows.some(isSelected));
  const row = owner?.rows.find(isSelected);
  // 斷線時清單是空的，不代表終端機結束；整個專案被移出清單時也不是。
  if (selected && connected && !row) {
    const listed = projects.some((project) => project.path === selected.project);
    setSelection(listed ? { ...selected, ended: true } : null);
  }
  // 記下最新的資料。移出裡層的專案，或 agent 換了資料夾之後，它改列在另一個專案底下。
  if (selected && owner && row && (row !== selected.row || owner.path !== selected.project)) {
    setSelection({ ...selected, project: owner.path, row });
  }

  // 只是 hc 停了的話，留著最後的畫面等它接回來。設定頁開著時先收起來，連線留著。
  const canShow = !inSettings && (connected || connection.state === "notRunning");
  const shown = selected && canShow ? (row ?? selected.row) : null;
  const isListed = (address: string) => projects.some(({ rows }) => rows.some((item) => item.address === address));
  // 順序固定，換終端機時才不會搬動畫面。
  const kept = recent.filter((address) => !connected || isListed(address)).sort();

  const select = (project: string, next: Row) => {
    setSelection({ project, row: next, ended: false });
    setPicks(picks + 1);
    setRecent([...recent.filter((address) => address !== next.address && isListed(address)), next.address].slice(-KEEP));
  };
  const end = (address: string) => {
    setRecent((now) => now.filter((one) => one !== address));
    setSelection((now) => (now?.row.address === address ? { ...now, ended: true } : now));
  };

  const act = (action: Promise<void>) => void action.catch(showError);

  const content = () => {
    if (inSettings) {
      return <SettingsView connection={connection} guide={guide} onClose={closeSettings} />;
    }
    if (!connected) return <ConnectionNotice connection={connection} />;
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
          title={t("main.ended").replace("{address}", selection.row.address)}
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
        onSelect={(project, next) => {
          select(project.path, next);
          setInSettings(false);
        }}
        onAdd={() => setAdding(true)}
        onSettings={() => setInSettings(true)}
        onAction={act}
      />
      <main className="flex min-w-0 flex-1 flex-col">
        {!shown && (
          <div data-tauri-drag-region="deep" className="flex h-12 shrink-0 select-none items-center gap-2 px-4">
            {inSettings && (
              <>
                <span className="font-medium">{t("settings.title")}</span>
                <Button type="button" variant="outline" size="sm" className="ml-auto" onClick={closeSettings}>
                  {t("settings.done")}
                </Button>
              </>
            )}
          </div>
        )}
        {notice && (
          <Callout tone="warning" title={t("notice.projectsReset")} className={cn("mx-4", shown ? "mb-0" : "mt-0")}>
            {t("notice.projectsResetDesc").replace("{path}", notice.backup)}
          </Callout>
        )}
        {settings.backup && (
          <Callout tone="warning" title={t("notice.settingsReset")} className={cn("mx-4", shown ? "mb-0" : "mt-0")}>
            {t("notice.settingsResetDesc").replace("{path}", settings.backup)}
          </Callout>
        )}
        {kept.length > 0 && (
          <TerminalCard
            row={shown}
            kept={kept}
            connection={connection}
            focused={focused}
            picks={picks}
            onEnded={end}
          />
        )}
        {!shown && <div className="flex min-h-0 flex-1 flex-col">{content()}</div>}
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
