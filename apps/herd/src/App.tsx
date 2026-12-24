import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { CircleCheck, FolderPlus, MousePointerClick } from "lucide-react";
import { Button, Callout, cn, EmptyState, ProjectTile, Toaster, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { agents, TERMINAL, useAgents, type AgentActions, type StartError } from "./agents";
import type { AppSettings } from "./appSettings";
import { AddProjectDialog } from "./components/AddProjectDialog";
import { ConnectionNotice } from "./components/ConnectionNotice";
import { GuideConsentDialog } from "./components/GuideConsentDialog";
import { GuideDiffDialog } from "./components/GuideDiffDialog";
import { GuideUpdated } from "./components/GuideUpdated";
import { InstallAgentDialog } from "./components/InstallAgentDialog";
import { ProjectColumn } from "./components/ProjectColumn";
import { TerminalCard } from "./components/TerminalCard";
import { useGuide, type Written } from "./guide";
import { useHerdState, type HerdState, type Row } from "./herdState";
import { useShortcuts } from "./shortcuts";
import { useShowError } from "./showError";
import { ProjectView } from "./views/ProjectView";
import { SettingsView } from "./views/SettingsView";

/** 保持連線的終端機數量。 */
const KEEP = 8;

/** 剛開的 agent 多久沒有出現在清單上，就不再等。 */
const APPEAR_MS = 3000;

/** 主區選到的終端機；`row` 是最後一次看到的資料，`ended` 是它已經結束。`row` 是 null 時是專案頁。 */
interface Selection {
  project: string;
  row: Row | null;
  ended: boolean;
}

/** 一出現在清單上就要切換過去的 agent。 */
interface Awaited {
  /** 在哪個專案開的；由網址指定的是 null，它不在清單上就是已經結束了。 */
  project: string | null;
  /** 還在開的時候是 null。 */
  address: string | null;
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

/** 有人打開了指到某個 agent 的網址。 */
function useAskedAgent(onAsk: (address: string) => void) {
  useEffect(() => {
    let live = true;
    const ask = (address: string | null) => {
      if (live && address) onAsk(address);
    };
    const listening = listen<string>("open-agent", ({ payload }) => {
      ask(payload);
      // 後端也記了同一個，領走才不會留到下次。
      void invoke("asked_agent");
    });
    // app 就是被那個網址打開的時候，事件比這裡開始聽還早。
    void listening.then(() => invoke<string | null>("asked_agent")).then(ask);
    return () => {
      live = false;
      void listening.then((stop) => stop());
    };
  }, [onAsk]);
}

export function App({ settings }: { settings: AppSettings }) {
  const state = useHerdState();
  return state && <Main state={state} settings={settings} />;
}

function Main({ state, settings }: { state: HerdState; settings: AppSettings }) {
  const { t } = useI18n();
  const showError = useShowError();
  const { connection, projects, found, notice, reading } = state;
  const connected = connection.state === "connected";
  const guide = useGuide(connected);
  const [selection, setSelection] = useState<Selection | null>(null);
  /** 最近看過的終端機，最後一個是最近的。 */
  const [recent, setRecent] = useState<string[]>([]);
  const [picks, setPicks] = useState(0);
  const [adding, setAdding] = useState(false);
  const focused = useWindowFocused();
  const [inSettings, setInSettings] = useState(false);
  const closeSettings = useCallback(() => setInSettings(false), []);
  const agentList = useAgents();
  const [awaited, setAwaited] = useState<Awaited | null>(null);
  useAskedAgent(useCallback((address) => setAwaited({ project: null, address }), []));
  /** 要在這個專案開 agent，但沒有安裝。 */
  const [installing, setInstalling] = useState<string | null>(null);
  const closeButton = useRef<HTMLButtonElement>(null);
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
  const settled = connected && !reading;
  useEffect(() => {
    const { address, project } = awaited ?? {};
    if (!address || !settled) return;
    const giveUp = () => {
      setAwaited(null);
      if (!project) toast(t("main.ended").replace("{address}", address), { description: t("main.endedDesc") });
    };
    const timer = setTimeout(giveUp, project ? APPEAR_MS : 0);
    return () => clearTimeout(timer);
  }, [awaited, settled, t]);

  const page = selection && !selection.row ? selection.project : null;
  const shownProject = projects.find((project) => project.path === page);
  if (page && !shownProject) setSelection(null);
  const selected = selection?.row && !selection.ended ? { ...selection, row: selection.row } : null;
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

  /** 使用者去了別的地方：不再等剛開的 agent，免得它出現時搶走畫面。 */
  const go = (next: Selection | null, settingsPage = false) => {
    if (next) setSelection(next);
    setInSettings(settingsPage);
    setAwaited(null);
  };
  const select = (project: string, next: Row) => {
    go({ project, row: next, ended: false });
    setPicks(picks + 1);
    setRecent([...recent.filter((address) => address !== next.address && isListed(address)), next.address].slice(-KEEP));
  };
  const end = (address: string) => {
    setRecent((now) => now.filter((one) => one !== address));
    setSelection((now) => (now?.row?.address === address ? { ...now, ended: true } : now));
  };
  const isAwaited = (item: Row) => item.address === awaited?.address;
  const arrived = projects.find((project) => project.rows.some(isAwaited));
  if (arrived) select(arrived.path, arrived.rows.find(isAwaited)!);

  const starting = awaited?.project ?? null;
  /** 開好之後等它出現在清單上，再切換過去。這段時間使用者去了別的地方，就不切換。 */
  const open = async (project: string, run: () => Promise<string>) => {
    if (starting) return;
    const mine: Awaited = { project, address: null };
    const update = (next: Awaited | null) => setAwaited((now) => (now === mine ? next : now));
    setAwaited(mine);
    try {
      update({ project, address: await run() });
    } catch (reason) {
      update(null);
      const error = reason as StartError;
      if (error.kind === "notInstalled") setInstalling(project);
      else showError(error.kind === "failed" ? error.reason : `start.${error.kind}`);
    }
  };
  const reopen = (project: string) => void open(project, () => agents.reopen(project));
  const actions: AgentActions = {
    ...agentList,
    starting,
    start: (project, start = {}) => void open(project, () => agents.start(project, start)),
    reopen,
    closed: (project, rows, reopens, note) => {
      // 關掉的是主區正在看的：換成專案頁，看得到這個專案還有哪些。
      const closed = (address?: string) => rows.some((item) => item.address === address);
      setSelection((now) => (closed(now?.row?.address) ? { project, row: null, ended: false } : now));
      const antigravity = !reopens && rows.some(({ agent }) => agent === "antigravity");
      if (!reopens && !antigravity && !note) return;
      const title = {
        0: t("close.none"),
        1: t("close.closed").replace("{address}", rows[0]?.address),
      }[rows.length];
      toast(title ?? t("close.closedMany").replace("{n}", String(rows.length)), {
        // 同一個專案只能重新打開最後關掉的，舊的提示就換掉。
        id: `closed ${project}`,
        description: [note, antigravity && t("close.antigravity")].filter(Boolean).join(" "),
        action: reopens ? { label: t("close.reopen"), onClick: () => reopen(project) } : null,
      });
    },
  };

  /** 快捷鍵在哪個專案開：主區正在看的，沒有時是清單上的第一個。 */
  const here = (inSettings ? null : selection?.project) ?? projects[0]?.path;
  const canStart = connected && here !== undefined;
  useShortcuts({
    newAgent: canStart ? () => actions.start(here) : undefined,
    newTerminal: canStart ? () => actions.start(here, { agent: TERMINAL }) : undefined,
    close: shown ? () => closeButton.current?.click() : undefined,
  });

  const content = () => {
    if (inSettings) {
      return <SettingsView connection={connection} guide={guide} agents={agentList} onClose={closeSettings} />;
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
    if (shownProject) {
      return (
        <ProjectView
          key={shownProject.path}
          project={shownProject}
          reading={reading}
          actions={actions}
          onOpen={(next) => select(shownProject.path, next)}
        />
      );
    }
    if (selection?.row && selection.ended) {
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
        page={inSettings ? null : page}
        inSettings={inSettings}
        onSelect={(project, next) => select(project.path, next)}
        onOpenProject={({ path }) => go({ project: path, row: null, ended: false })}
        onAdd={() => setAdding(true)}
        onSettings={() => go(null, true)}
        actions={actions}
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
            {!inSettings && connected && shownProject && (
              <>
                <ProjectTile name={shownProject.name} />
                <h2 className="shrink-0 font-medium">{shownProject.name}</h2>
                <span title={shownProject.path} className="truncate text-xs text-muted-foreground">
                  {shownProject.path}
                </span>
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
            onClosed={(closed, reopens) => selected && actions.closed(selected.project, [closed], reopens)}
            closeRef={closeButton}
          />
        )}
        {!shown && <div className="flex min-h-0 flex-1 flex-col">{content()}</div>}
      </main>
      {installing && agentList.list && (
        <InstallAgentDialog
          agents={agentList.list.agents}
          onTerminal={() => {
            setInstalling(null);
            actions.start(installing, { agent: TERMINAL });
          }}
          onClose={() => setInstalling(null)}
        />
      )}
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
