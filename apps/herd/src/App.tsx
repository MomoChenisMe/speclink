import { useCallback, useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { CircleCheck, FolderPlus, MousePointerClick } from "lucide-react";
import {
  AlertDialogLook,
  Button,
  Callout,
  cn,
  ConfirmDialog,
  DetailActionsSlotProvider,
  EmptyState,
  useI18n,
  type ProjectSettingsSection,
} from "@speclink/ui";
import { toast } from "sonner";

import { TERMINAL, useAgents, type AgentActions } from "./agents";
import { useStartIn, type AppSettings } from "./appSettings";
import type { Board, ViewMode } from "./board";
import { AddProjectDialog } from "./components/AddProjectDialog";
import { ConnectionNotice } from "./components/ConnectionNotice";
import { CoreUpdateCard } from "./components/CoreUpdateCard";
import { CoreUpdateDialog } from "./components/CoreUpdateNotice";
import { CornerToaster } from "./components/CornerToaster";
import { DetailHeader } from "./components/DetailHeader";
import { FollowWork } from "./components/FollowWork";
import { GuideConsentDialog } from "./components/GuideConsentDialog";
import { GuideDiffDialog } from "./components/GuideDiffDialog";
import { GuideUpdated } from "./components/GuideUpdated";
import { useShowUnusable } from "./components/LeadNotices";
import { LeadSkillDialog } from "./components/LeadSkillDialog";
import { LeadSkillDiffDialog } from "./components/LeadSkillDiffDialog";
import { InstallAgentDialog } from "./components/InstallAgentDialog";
import { ProjectColumn } from "./components/ProjectColumn";
import type { ProjectPage } from "./components/ProjectTabs";
import type { Draft } from "./components/Say";
import { ShortcutHints } from "./components/ShortcutHints";
import { SearchDialog } from "./components/SearchDialog";
import { SideDetail, useRoom } from "./components/SideDetail";
import { SettingsColumn } from "./components/SettingsColumn";
import { SkillPicker } from "./components/SkillPicker";
import { TerminalCard } from "./components/TerminalCard";
import { UpdatedFile } from "./components/UpdatedFile";
import type { GiveText } from "./components/SendSelection";
import type { DropImages } from "./components/TerminalView";
import { useCoreUpdate } from "./coreUpdate";
import { useLookups, useShownDocs, workOf, type Detail } from "./detail";
import { explainRefused, useDropZone } from "./dropZone";
import { useGuide, type Written } from "./guide";
import { addProjects, ALREADY_LISTED, herd, nextWaiting, toEnter, useHerdState, type HerdState, type Project, type Row, type Unlisted } from "./herdState";
import { isFocusNowhere, useLanding } from "./landing";
import { useLauncher } from "./launcher";
import { useLead } from "./lead";
import { leadSkill, useLeadSkill, type LeadSkillStatus } from "./leadSkill";
import { notShownText } from "./notShown";
import { changeAgents, discussionAgents } from "./panelRules";
import { quitApp, useQuitGuard, useSettingsProjects } from "./projectSettings";
import { useListings, type Entry } from "./search";
import { useEscape, useShortcuts } from "./shortcuts";
import { useShowError } from "./showError";
import { useUpdatedToast } from "./startupCheck";
import { readSideWidth, writeSideWidth } from "./sideWidth";
import { SETTINGS_CATEGORIES, type SettingsCategory, type SettingsPageProps } from "./settingsCatalog";
import { useSideBoard } from "./sideBoard";
import type { Opener, OpenSkills, PickerRequest } from "./skillPicker";
import { openersOf } from "./terminalTree";
import { ProjectSettingsPage } from "./views/ProjectSettingsPage";
import { ProjectView } from "./views/ProjectView";
import { SettingsView } from "./views/SettingsView";
import { isFollowed, useWork } from "./work";

/** 保持連線的終端機數量。 */
const KEEP = 8;

/** 搜尋的每一種內容在四頁的哪一頁。 */
const PAGE_OF = { change: "changes", discussion: "changes", spec: "specs", manual: "manual", archived: "archived" } as const;

/** 主區選到的終端機；`row` 是最後一次看到的資料，`ended` 是它已經結束。`row` 是 null 時是專案頁。 */
interface Selection {
  project: string;
  row: Row | null;
  ended: boolean;
  /** 它還在執行，但不屬於清單上的任何專案。仍然選著它：把它的專案加入清單之後，畫面就接得回來。 */
  unlisted?: Unlisted;
}

/** 一個專案的設定。 */
type Configuring = { project: Pick<Project, "path" | "name">; section: ProjectSettingsSection };
/** 疊在主區原本內容上的一層，離開時才會回到同一個地方：一個專案的設定，或 app 設定的一類；`under` 是打開 app 設定前正在設定的專案。 */
type Layer = Configuring | { category: SettingsCategory; under: Configuring | null };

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
  const state = useHerdState();
  return (
    state && (
      <AlertDialogLook value="roomy">
        <Main state={state} settings={settings} />
      </AlertDialogLook>
    )
  );
}

function Main({ state, settings }: { state: HerdState; settings: AppSettings }) {
  const { t } = useI18n();
  const { connection, projects, found, notice, reading } = state;
  const connected = connection.state === "connected";
  const guide = useGuide(connected);
  const skill = useLeadSkill(connected);
  const coreUpdate = useCoreUpdate();
  const [selection, setSelection] = useState<Selection | null>(null);
  /** 最近看過的終端機，最後一個是最近的。 */
  const [recent, setRecent] = useState<string[]>([]);
  const [picks, setPicks] = useState(0);
  /** 使用者點專案名稱的次數。再點一次同一個專案時，它的頁面會重讀。 */
  const [visits, setVisits] = useState(0);
  /** 每個專案停在四頁的哪一頁；沒有的是「變更」。 */
  const [pages, setPages] = useState<Record<string, ProjectPage | undefined>>({});
  const pageOf = (path: string) => pages[path] ?? "changes";
  const showPage = (path: string, page: ProjectPage) => setPages((all) => ({ ...all, [path]: page }));
  /** 每個專案的手冊停在哪一頁，是檔名；沒有的是首頁。 */
  const [manualPages, setManualPages] = useState<Record<string, string | undefined>>({});
  const showManualPage = (path: string, slug: string) => setManualPages((all) => ({ ...all, [path]: slug }));
  /** 「變更」頁目前的看法，所有專案共用。 */
  const [boardMode, setBoardMode] = useState<ViewMode>("cards");
  /** 從四頁打開的詳情，最後一個是正在看的；換到別的專案或終端機時清空。 */
  const [details, setDetails] = useState<Detail[]>([]);
  const [detailSlot, setDetailSlot] = useState<HTMLDivElement | null>(null);
  const docs = useShownDocs();
  const lookups = useLookups();
  const sideBoard = useSideBoard(projects.flatMap(({ rows }) => rows));
  /** 使用者自己收起了右欄。 */
  const [sideClosed, setSideClosed] = useState(false);
  /** 主區；終端機與右欄合起來和它一樣寬。 */
  const [main, setMain] = useState<HTMLElement | null>(null);
  const fitsSide = useRoom(main);
  /** 使用者決定的右欄寬度，所有 agent 共用；還沒決定過時是 null。 */
  const [sideWidth, setSideWidth] = useState(readSideWidth);
  /** 正在拖右欄的寬度。 */
  const [resizing, setResizing] = useState(false);
  /** 左欄把底下收起來的終端機編號；已經結束的留著也沒關係。 */
  const [collapsed, setCollapsed] = useState<ReadonlySet<string>>(new Set());
  const expand = (addresses: string[]) => setCollapsed((now) => new Set([...now].filter((one) => !addresses.includes(one))));
  const toggleCollapsed = (address: string) =>
    collapsed.has(address) ? expand([address]) : setCollapsed((now) => new Set([...now, address]));
  /** 每個專案最近讀到的看板。讀不到時留著上一份。 */
  const [boards, setBoards] = useState<Record<string, Board | undefined>>({});
  const keepBoard = useCallback((path: string, board: Board) => setBoards((all) => ({ ...all, [path]: board })), []);
  const [adding, setAdding] = useState(false);
  const focused = useWindowFocused();
  const [layer, setLayer] = useState<Layer | null>(null);
  const inSettings = layer !== null && "category" in layer;
  const configuring = inSettings ? null : layer;
  /** 專案設定有沒儲存的修改。 */
  const [unsaved, setUnsaved] = useState(false);
  /** 正在問要不要捨棄修改；選「捨棄」之後做這件事。 */
  const [asking, setAsking] = useState<(() => void) | null>(null);
  const settingsProjects = useSettingsProjects(projects);
  const agentList = useAgents();
  const launcher = useLauncher(state, agentList, (project) => configure(project, "speclink"));
  useQuitGuard(unsaved, () => {
    // 正在開的 agent 出現時不再切過去，免得換掉正在問的事。
    launcher.leave();
    setAsking(() => () => void quitApp());
  });
  const work = useWork(state, agentList, launcher);
  const startIn = useStartIn(settings.startIn);
  const [drafts, setDrafts] = useState<Record<string, Draft | undefined>>({});
  const closeButton = useRef<HTMLButtonElement>(null);
  /** 左欄的「設定」。 */
  const settingsButton = useRef<HTMLButtonElement>(null);
  /** 開著的技能跳窗。 */
  const [picking, setPicking] = useState<PickerRequest | null>(null);
  /** 搜尋開著時，是沒有打開任何一項就關閉之後要做的。 */
  const [searching, setSearching] = useState<{ onReturn: () => void } | null>(null);
  const { listings, problem: unlisted } = useListings(projects, searching !== null);
  /** 這一刻的 `picks`；跳窗關閉之後才會用到。 */
  const latestPicks = useRef(picks);
  latestPicks.current = picks;
  /** 這一刻的 `selection`；結束程式要等一下，等的時候使用者可能去了別的地方。 */
  const latestSelection = useRef(selection);
  latestSelection.current = selection;
  /** 這一刻的 `projects`；問完要不要捨棄修改才換過去時，列可能已經在別的地方。 */
  const latestProjects = useRef(projects);
  latestProjects.current = projects;
  /** 關掉之後，主區正要換到它開的 agent。 */
  const entering = useRef<PickerRequest | null>(null);
  useEffect(() => {
    // 沒有等到那個 agent 時，焦點才還給打開跳窗的地方；等的時候打的字不能送進原本的終端機。
    if (launcher.starting !== null) return;
    entering.current?.restoreFocus();
    entering.current = null;
  }, [launcher.starting]);
  const pickingIn = projects.find(({ path }) => path === picking?.project);
  if (picking && !pickingIn) setPicking(null);
  /** 這次打開已經問過要不要寫入「Herdr 用法」。設定檔壞掉時不知道使用者以前怎麼選，這次就不問。 */
  const [asked, setAsked] = useState(settings.backup !== null);
  const [comparing, setComparing] = useState<Written | null>(null);
  const { refresh } = guide;
  useUpdatedToast("guide-updated", "updated.title", guide.updated, (files) => (
    <GuideUpdated files={files} onCompare={setComparing} onRestored={() => void refresh()} />
  ));
  const [comparingSkill, setComparingSkill] = useState<string | null>(null);
  const { refresh: refreshSkill } = skill;
  useUpdatedToast("lead-skill-updated", "leadSkill.updated", skill.updated, (path) => (
    <div className="pt-1 text-muted-foreground">
      <UpdatedFile
        path={path}
        canRestore
        onCompare={() => setComparingSkill(path)}
        restore={() => leadSkill.restore().then(refreshSkill)}
      />
    </div>
  ));
  const page = selection && !selection.row ? selection.project : null;
  const isListedProject = (path: string) => projects.some((project) => project.path === path);
  // 專案移出清單後，離開它的專案頁；它底下已經結束的也是。
  if (selection && (page || selection.ended) && !isListedProject(selection.project)) setSelection(null);
  // 專案設定也是；有沒儲存的修改時留著，使用者還可以把內容複製出來。
  if (configuring && !unsaved && !isListedProject(configuring.project.path)) setLayer(null);
  const selected = selection?.row && !selection.ended ? { ...selection, row: selection.row } : null;
  const isSelected = (item: Row) => item.address === selected?.row.address;
  const owner = projects.find((project) => project.rows.some(isSelected));
  const row = owner?.rows.find(isSelected);
  // 斷線時清單是空的，不代表終端機結束；整個專案被移出清單時也不是。
  const vanished = connected && !row ? selected : null;
  if (vanished) {
    const { project, row } = vanished;
    const running = state.unlisted.find(({ address }) => address === row.address);
    if (!isListedProject(project)) setSelection(null);
    else if (!running) setSelection({ project, row, ended: true });
    else if (running !== vanished.unlisted) setSelection({ ...vanished, unlisted: running });
  }
  // 記下最新的資料。移出裡層的專案，或 agent 換了資料夾之後，它改列在另一個專案底下。
  if (selected && owner && row && (row !== selected.row || owner.path !== selected.project)) {
    setSelection({ project: owner.path, row, ended: false });
    // 新的專案裡，它可能排在收起來的底下：展開它上面的，左欄才看得到。
    if (owner.path !== selected.project) expand(openersOf(owner.rows, row.address));
  }

  // 只是 hc 停了的話，留著最後的畫面等它接回來。設定頁與專案設定開著時先收起來，連線留著。
  const canShow = !layer && (connected || connection.state === "notRunning");
  const shown = selected && canShow && !selected.unlisted ? (row ?? selected.row) : null;
  /** 正在看的 agent 所在的專案，要有 Speclink；斷線時清單是空的，留著最後一次的。 */
  const sideProject = useRef<Project | null>(null);
  if (connected) sideProject.current = owner && settingsProjects.has(owner.path) ? owner : null;
  /** 右欄可以顯示的：終端機裡的 agent、它標記的變更或討論，與所在的專案。還沒有標記時顯示看板清單；離開了專案的資料夾時沒有。 */
  const beside =
    shown && shown.agent !== TERMINAL && !shown.away && sideProject.current
      ? { about: workOf(shown), row: shown, project: sideProject.current }
      : null;
  /** 從哪個專案的看板進入終端機的；它留在終端機後面，返回時捲動位置才會不變。 */
  const behind = useRef<string | null>(null);
  /** 看板開著的選單或對話框裡，正拿著焦點的那一個；沒有開著時是 null，或已經不在畫面上。 */
  const floating = useRef<Element | null>(null);
  if (page && !layer) behind.current = settingsProjects.hasBoard(page) ? page : null;
  else if (!connected || !shown || selection?.project !== behind.current) behind.current = null;
  const shownProject = projects.find((project) => project.path === (page ?? behind.current));
  const [landing, landOn] = useLanding(main, page);
  const watching = focused && shown ? shown.address : null;
  useEffect(() => void herd.setWatching(watching).catch(() => {}), [watching]);
  /** 左欄選取的那一列。 */
  const current = layer ? null : (row?.address ?? null);
  const isListed = (address: string) => projects.some(({ rows }) => rows.some((item) => item.address === address));
  // 順序固定，換終端機時才不會搬動畫面。
  const kept = recent.filter((address) => !connected || isListed(address)).sort();

  /** 使用者換過幾次主區；等的時候變了，就是去了別的地方。 */
  const moves = useRef(0);
  /**
   * 換掉主區的內容；`above` 是疊在上面的那一層，`then` 是換過去之後要做的。
   * 有沒儲存的修改時先問，選「捨棄」才換。
   */
  const go = (next: Selection | null, above: Layer | null = null, then?: () => void) => {
    moves.current += 1;
    launcher.leave();
    const move = () => {
      if (next) {
        setSelection(next);
        setDetails([]);
      }
      landOn(null);
      setLayer(above);
      then?.();
    };
    if (unsaved) setAsking(() => move);
    else move();
  };
  const select = (project: string, next: Row) => {
    // 選單與對話框畫在看板外面，不會跟著藏起來，會收走接著打的字：這次不留看板，它們才會一起關掉。
    if (floating.current?.isConnected) behind.current = null;
    go({ project, row: next, ended: false }, null, () => {
      setPicks(picks + 1);
      // 左欄要看得到它：收在哪幾層底下，就展開哪幾層。它可能已經不在 `project`，所以每個專案都找。
      expand(openersOf(latestProjects.current.flatMap(({ rows }) => rows), next.address));
      setRecent([...recent.filter((address) => address !== next.address && isListed(address)), next.address].slice(-KEEP));
    });
  };
  /** 打開專案的一頁；`then` 是換過去之後要做的。 */
  const openProject = (path: string, at: ProjectPage, then?: () => void) =>
    go({ project: path, row: null, ended: false }, null, () => {
      // 專案頁可能還停在舊的狀態，例如剛剛還沒有 Speclink。
      setVisits(visits + 1);
      showPage(path, at);
      then?.();
    });
  const configure = (project: Pick<Project, "path" | "name">, section?: ProjectSettingsSection) => {
    if (project.path !== configuring?.project.path) go(null, { project, section: section ?? "context" });
    // 已經在設定這個專案：只是換一頁，沒儲存的修改都留著。
    else if (section) setLayer({ ...configuring, section });
  };
  const closeSettings = () => {
    if (!inSettings) return;
    flushSync(() => setLayer(layer.under));
    // 回到終端機時焦點已經在它裡面。
    if (isFocusNowhere()) settingsButton.current?.focus();
  };
  const closeProjectSettings = () => go(null);
  const end = (address: string) => {
    setRecent((now) => now.filter((one) => one !== address));
    setSelection((now) => (now?.row?.address === address ? { ...now, ended: true } : now));
  };
  if (launcher.arrived) select(launcher.arrived.project, launcher.arrived.row);

  const actions: AgentActions = {
    ...agentList,
    starting: launcher.starting,
    start: launcher.start,
    reopen: launcher.reopen,
    closed: (project, rows, ...result) => {
      // 關掉的是主區正在看的：換成專案頁，看得到這個專案還有哪些。
      const isClosed = (address?: string) => rows.some((item) => item.address === address);
      if (isClosed(latestSelection.current?.row?.address)) showPage(project, "changes");
      setSelection((now) => (isClosed(now?.row?.address) ? { project, row: null, ended: false } : now));
      launcher.announceClosed(project, rows, ...result);
    },
  };

  /** 主區正在看的東西屬於哪個專案；設定頁與空白的主區不屬於任何一個。 */
  const viewing = configuring?.project.path ?? (inSettings ? null : (selection?.project ?? null));
  /** 快捷鍵在哪個專案開：主區正在看的，沒有時是清單上的第一個。 */
  const here = viewing ?? projects[0]?.path;
  const canStart = connected && here !== undefined;
  const openSettings = () => go(null, inSettings ? layer : { category: SETTINGS_CATEGORIES[0], under: configuring });
  const openDetail = (detail: Detail) => {
    setDetails([...details, detail]);
    launcher.leave();
  };
  const [detail, previous]: (Detail | undefined)[] = [...details].reverse();
  const back = () => {
    const from = detail?.from;
    if (!from) return setDetails(details.slice(0, -1));
    const now = projects.flatMap(({ rows }) => rows).find(({ address }) => address === from.address);
    select(selection!.project, now ?? from);
  };
  const hasRoom = beside !== null && fitsSide;
  const isSideOpen = hasRoom && !sideClosed;
  /** 把右欄的東西打開成整頁；null 是完整的看板。 */
  const openFull = (detail: Detail | null) => {
    if (!beside) return;
    // 斷線時看板讀不到，離開終端機只會看到空的一頁。
    if (!connected) return void toast(t("side.offline"), { id: "side-offline" });
    const { project, row } = beside;
    if (!detail) {
      return openProject(project.path, "changes", () => {
        setBoardMode("cards");
        landOn(project.path);
      });
    }
    go({ project: project.path, row: null, ended: false }, null, () => setDetails([{ ...detail, from: row }]));
  };
  const toggleSide = () => {
    setSideClosed(isSideOpen);
    if (beside && !hasRoom) openFull(beside.about);
  };
  /** 主區正在顯示的專案，包括上面打開了詳情的；設定頁開著或 hc 沒連上時沒有。 */
  const openedProject = !layer && connected && page !== null && shownProject;
  /** 最上面的一列由這裡畫；終端機卡與專案的頁面有自己的。 */
  const hasBar = !shown && !layer && (!openedProject || detail !== undefined);
  const goToWaiting = () => {
    const next = nextWaiting(projects, current);
    if (next) select(next.project, next.row);
    else toast(t("main.nobodyWaiting"), { id: "nobody-waiting" });
  };
  /** 對話框關閉之後，把焦點還給 `opener`。 */
  const returnTo = (opener: Opener) => () => {
    // 主區換了，或使用者已經點了別的地方時，焦點不能搶回來。
    if (!isFocusNowhere() || latestPicks.current !== picks) return;
    const target = typeof opener === "function" ? opener() : opener;
    (target as HTMLElement | null)?.focus();
  };
  const openSkills: OpenSkills = (preset, opener) => setPicking({ ...preset, project: here!, restoreFocus: returnTo(opener) });
  /** 主區是 agent 時，搭配它在做的變更或討論；是整頁詳情時，搭配正在看的那一個。 */
  const openSkillsHere = (opener: Element | null) => {
    const isWork = openedProject && (detail?.kind === "change" || detail?.kind === "discussion");
    openSkills(shown ? { agent: shown } : { targets: isWork ? [{ [detail.kind]: detail.name }] : [] }, opener);
  };
  const toggleSearch = () => {
    if (searching) return setSearching(null);
    const giveBack = returnTo(document.activeElement);
    // 搜尋開著時，剛開好的 agent 可能換掉了主區：焦點給它的終端機。
    setSearching({ onReturn: () => (latestPicks.current === picks ? giveBack() : setPicks((now) => now + 1)) });
  };
  /** 打開在搜尋選到的那一項；有 agent 在做的變更與討論進入它的終端機。 */
  const openFound = (found: Entry) => {
    setSearching(null);
    const { path, rows } = found.project;
    if (found.kind === "agent") return select(path, found.row);
    const { kind, name, worktree } = found;
    const at = worktree ? { path: worktree } : null;
    const inDiscussion = kind === "discussion" ? discussionAgents({ slug: name }, rows) : [];
    const agent = toEnter(kind === "change" ? changeAgents({ name, worktree: at }, rows) : inDiscussion);
    if (agent) return select(path, agent);
    openProject(path, PAGE_OF[kind], () => {
      if (kind === "manual") showManualPage(path, name);
      else setDetails([{ kind, name }]);
    });
  };
  useShortcuts({
    newAgent: canStart ? () => actions.start(here) : undefined,
    newTerminal: canStart ? () => actions.start(here, { agent: TERMINAL }) : undefined,
    close: shown ? () => closeButton.current?.click() : undefined,
    // 還沒讀到清單時，不知道有沒有人在等。
    nextWaiting: connected && !reading ? goToWaiting : undefined,
    search: toggleSearch,
    skills: canStart ? () => openSkillsHere(document.activeElement) : undefined,
    settings: openSettings,
  });
  useEscape(inSettings ? closeSettings : configuring ? closeProjectSettings : openedProject && detail ? back : undefined);

  /** 加入拖進左欄的資料夾；全部都加入時不必說什麼。 */
  const addDropped = async (paths: string[]) => {
    const notFolder = "error.notFolder";
    // 拖進來的不是檔案時，一個路徑也沒有。
    const left = paths.length > 0 ? await addProjects(paths) : [{ path: "", reason: notFolder }];
    if (left.length === 0) return;
    const refused = left.map(({ path, reason }) => ({ path, reason: reason === notFolder ? "add.onlyFolders" : reason }));
    const isFailure = left.some(({ reason }) => reason !== ALREADY_LISTED);
    (isFailure ? toast.error : toast)(t("add.failed"), {
      description: explainRefused(refused, t),
      descriptionClassName: "whitespace-pre-line",
    });
  };
  const dropImages = useRef<DropImages>(null);
  const giveText = useRef<GiveText>(null);
  const lead = useLead(state, launcher, shown, giveText);
  const showUnusable = useShowUnusable();
  /** 正在問要不要加入統籌用的技能；加入之後在 `project` 開統籌者。 */
  const [joining, setJoining] = useState<{ project: string; skill: LeadSkillStatus } | null>(null);
  const showError = useShowError();
  /** 在這個專案開統籌者；正在開別的而沒有開時說明。`follow` 是 false 時，開好之後不切過去。 */
  const startLead = (project: string, follow = true) => {
    if (!lead.start(project)) showError("work.opening");
    else if (!follow) launcher.leave();
  };
  /** 正在讀技能的狀態，再按一次不算。 */
  const checkingSkill = useRef(false);
  const pressLead = async (project: string) => {
    if (checkingSkill.current) return;
    checkingSkill.current = true;
    const pressedAt = moves.current;
    const now = await refreshSkill();
    checkingSkill.current = false;
    if (now === undefined) return;
    if (now?.state === "absent") setJoining({ project, skill: now });
    else if (now && !now.isUsable) showUnusable(now);
    // 讀的時候使用者去了別的地方：照樣開，但不搶走畫面。
    else startLead(project, moves.current === pressedAt);
  };
  const over = useDropZone({
    projects: (paths) => void addDropped(paths),
    terminal: (paths) => dropImages.current?.(paths),
  });

  const settingsProps: SettingsPageProps = { connection, guide, leadSkill: skill, agents: agentList, coreUpdate, startIn };
  const content = () => {
    if (inSettings) {
      return <SettingsView category={layer.category} pageProps={settingsProps} />;
    }
    if (configuring) {
      const { path } = configuring.project;
      const rows = projects.find((project) => project.path === path)?.rows ?? [];
      return (
        <ProjectSettingsPage
          key={path}
          project={configuring.project}
          isListed={isListedProject(path)}
          agents={settingsProjects.isBroken(path) ? { rows, reading } : undefined}
          onLeave={(page) => go({ project: path, row: null, ended: false }, null, () => page && showPage(path, page))}
          onSkills={openSkills}
          section={configuring.section}
          onSection={(section) => setLayer({ ...configuring, section })}
          connected={connected}
          actions={actions}
          unsaved={unsaved}
          onUnsaved={setUnsaved}
          onRead={settingsProjects.check}
        />
      );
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
        <DetailActionsSlotProvider value={detailSlot}>
          <ProjectView
            key={shownProject.path}
            project={shownProject}
            visit={visits}
            away={shown !== null}
            fromTerminal={landing === shownProject.path}
            page={pageOf(shownProject.path)}
            onPage={(page) => showPage(shownProject.path, page)}
            manualPage={manualPages[shownProject.path]}
            onManualPage={(slug) => showManualPage(shownProject.path, slug)}
            mode={boardMode}
            onMode={setBoardMode}
            reading={reading}
            actions={actions}
            work={work}
            startIn={startIn.value}
            onLead={() => void pressLead(shownProject.path)}
            openedLeads={lead.opened}
            onSkills={openSkills}
            onTools={() => configure(shownProject, "speclink")}
            onSettings={settingsProjects.has(shownProject.path) ? () => configure(shownProject) : undefined}
            drafts={drafts}
            onDraft={(address, draft) => setDrafts((now) => ({ ...now, [address]: draft }))}
            onOpen={(next) => select(shownProject.path, next)}
            onStatus={settingsProjects.note}
            detail={detail}
            docs={docs}
            onOpenDetail={openDetail}
            onCloseDetails={(top) => setDetails((now) => (now[now.length - 1] === top ? [] : now))}
          />
        </DetailActionsSlotProvider>
      );
    }
    if (selection?.row && (selection.ended || selection.unlisted)) {
      const running = selection.ended ? undefined : selection.unlisted;
      return (
        <EmptyState
          icon={running ? FolderPlus : CircleCheck}
          {...notShownText(selection.row.address, running, t)}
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
        hidden={inSettings}
        projects={projects}
        boards={boards}
        connected={connected}
        reading={reading}
        selected={current}
        collapsed={collapsed}
        onToggle={toggleCollapsed}
        page={configuring?.project.path ?? page}
        viewing={viewing}
        dropping={over === "projects"}
        coreUpdate={coreUpdate}
        onSelect={(project, next) => select(project.path, next)}
        onOpenProject={({ path }) => openProject(path, "changes")}
        settingsProjects={settingsProjects}
        onProjectSettings={configure}
        onAdd={() => setAdding(true)}
        onSettings={openSettings}
        settingsRef={settingsButton}
        onSearch={toggleSearch}
        actions={actions}
      />
      {inSettings && (
        <SettingsColumn
          pageProps={settingsProps}
          current={layer.category}
          onSelect={(category) => setLayer({ ...layer, category })}
          onBack={closeSettings}
          onSearch={toggleSearch}
        />
      )}
      <main ref={setMain} className={cn("flex min-w-0 flex-1 flex-col", shown && "bg-sidebar")}>
        {hasBar && (
          <div data-tauri-drag-region="deep" className="flex min-h-12 shrink-0 select-none items-center gap-2 px-4 py-1">
            {openedProject && detail && (
              <DetailHeader page={pageOf(openedProject.path)} mode={boardMode} previous={previous} fromTerminal={detail.from !== undefined} onBack={back} slotRef={setDetailSlot} />
            )}
          </div>
        )}
        {notice && (
          <Callout tone="warning" title={t("notice.projectsReset")} className={cn("mx-4", hasBar ? "mt-0" : shown && "mb-0")}>
            {t("notice.projectsResetDesc").replace("{path}", notice.backup)}
          </Callout>
        )}
        {settings.backup && (
          <Callout tone="warning" title={t("notice.settingsReset")} className={cn("mx-4", hasBar ? "mt-0" : shown && "mb-0")}>
            {t("notice.settingsResetDesc").replace("{path}", settings.backup)}
          </Callout>
        )}
        {kept.length > 0 && (
          <div data-terminal-area hidden={!shown} className="flex min-h-0 flex-1">
            <div className="flex min-w-0 flex-1 flex-col">
              <TerminalCard
                row={shown}
                project={selected?.project ?? null}
                kept={kept}
                connection={connection}
                focused={focused}
                picks={picks}
                onEnded={end}
                onClosed={(closed, reopens) => selected && actions.closed(selected.project, [closed], reopens)}
                closeRef={closeButton}
                backTo={selected && settingsProjects.hasBoard(selected.project) ? boardMode : "agents"}
                onBack={() => selected && openProject(selected.project, "changes", () => landOn(selected.project))}
                side={beside && { name: beside.about?.name, isOpen: isSideOpen, disabled: !hasRoom && !connected, onToggle: toggleSide }}
                resizing={resizing}
                dropping={over === "terminal"}
                dropRef={dropImages}
                giveRef={giveText}
              />
              {shown && <ShortcutHints />}
            </div>
            {beside && isSideOpen && (
              <SideDetail
                {...beside}
                sideBoard={sideBoard}
                column={{
                  area: main,
                  chosen: sideWidth,
                  onChoose: (width) => {
                    setSideWidth(width);
                    writeSideWidth(width);
                  },
                  onResizing: setResizing,
                }}
                connected={connected}
                list={agentList.list}
                work={work}
                startIn={startIn.value}
                docs={docs}
                lookups={lookups}
                onTools={() => configure(beside.project, "speclink")}
                onSkills={openSkills}
                onEnter={(next) => select(beside.project.path, next)}
                onOpen={openFull}
                onClose={toggleSide}
                onGive={(address, text) => giveText.current!(address, text)}
              />
            )}
          </div>
        )}
        {(!shown || shownProject) && (
          <div
            hidden={shown !== null}
            inert={shown !== null}
            // 選單與對話框畫在別的地方，但它們的事件仍然會傳到這裡。
            onFocus={({ currentTarget, target }) => (floating.current = currentTarget.contains(target) ? null : target)}
            className="flex min-h-0 flex-1 flex-col"
          >
            {content()}
          </div>
        )}
      </main>
      {projects
        .filter(({ path, rows }) => rows.some(isFollowed) || work.batch(path))
        .map((project) => (
          <FollowWork key={project.path} project={project} list={agentList.list} work={work} onRead={keepBoard} />
        ))}
      {picking && pickingIn && (
        <SkillPicker
          project={pickingIn}
          request={picking}
          list={agentList.list}
          work={work}
          launcher={launcher}
          isRunning={(address) => isListed(address) || state.unlisted.some((one) => one.address === address)}
          onTools={() => {
            setPicking(null);
            configure(pickingIn, "speclink");
          }}
          onGive={(address, text) => giveText.current!(address, text)}
          // 送出中專案可能被移出清單，回應到的時候，開著的已經是另一個跳窗。
          onClose={(focusTo) => {
            if (focusTo === "opened") entering.current = picking;
            if (focusTo === "terminal") setPicks((now) => now + 1);
            setPicking((now) => (now === picking ? null : now));
          }}
        />
      )}
      {searching && (
        <SearchDialog
          projects={projects}
          listings={listings}
          problem={unlisted}
          current={here}
          onOpen={openFound}
          onClose={() => setSearching(null)}
          onReturn={searching.onReturn}
        />
      )}
      {launcher.installing && agentList.list && (
        <InstallAgentDialog
          agents={agentList.list.agents}
          onTerminal={() => actions.start(launcher.installing!, { agent: TERMINAL })}
          onClose={launcher.dismissInstall}
        />
      )}
      {adding && <AddProjectDialog found={found} reading={reading} onClose={() => setAdding(false)} />}
      {guide.status && guide.asking.length > 0 && !asked && !adding && !picking && !searching && !joining && !coreUpdate.open && (
        <GuideConsentDialog
          agents={guide.asking}
          found={
            // 每一種都還沒選過：第一次開啟。
            guide.status.agents.every(({ enabled }) => enabled === null)
              ? { version: connection.version ?? "", agents: guide.status.agents.map(({ id }) => id) }
              : null
          }
          content={guide.status.content}
          onClose={() => {
            setAsked(true);
            void refresh();
          }}
        />
      )}
      <ConfirmDialog
        open={asking !== null}
        onOpenChange={(open) => !open && setAsking(null)}
        title={t("settings.discardTitle")}
        description={t("settings.discardHint")}
        confirmLabel={t("settings.discard")}
        cancelLabel={t("projectSettings.keepEditing")}
        destructive
        onConfirm={() => asking?.()}
      />
      {coreUpdate.open && <CoreUpdateDialog update={coreUpdate} />}
      {comparing && <GuideDiffDialog agent={comparing} onClose={() => setComparing(null)} />}
      {comparingSkill && <LeadSkillDiffDialog path={comparingSkill} onClose={() => setComparingSkill(null)} />}
      {joining && (
        <LeadSkillDialog
          skill={joining.skill}
          starts
          onAdded={() => {
            setJoining(null);
            void refreshSkill();
            startLead(joining.project);
          }}
          onClose={() => setJoining(null)}
        />
      )}
      <CoreUpdateCard update={coreUpdate} />
      <CornerToaster area={shown ? main : null} />
    </div>
  );
}
