import { create, type StoreApi, type UseBoundStore } from "zustand";
import { toast } from "sonner";
import type {
  ArchivedTarget,
  BoardMode,
  CardKind,
  ChangeItem,
  ChangeListPayload,
  SpecItem,
  ArchivedItem,
  DiscussionItem,
  DiscussionLists,
  DocumentLocation,
  DocumentRef,
  ListView,
  ManualIndex,
  ProjectSettingsSection,
  SearchHit,
  SpeclinkDataSource,
  UnpromotedCutItem,
  Verb,
  AnalyzeReport,
  VerbDrawerResult,
} from "@speclink/ui";
import {
  PAGE_SIZE,
  PAGE_SIZE_OPTIONS,
  RevertBlockedError,
  emptyManualIndex,
  type RevertBlockedInfo,
} from "@speclink/ui";

import { appT } from "./i18n/runtime";
import type { ConnectionsAdapter, ConnectionView, LoginPhase } from "./adapter/connections";
import type { AssetUpdateResult, ProjectProbe, RemoteCheckout, WorkspaceAdapter } from "./adapter/workspace";
import type { MigrationAdapter } from "./adapter/migration";
import {
  applyRemoteAccessState,
  applyRemoteConnectionState,
  locatorKey,
  normalizeRemoteOpenFailure,
  type RemoteAccessStateEvent,
  type RemoteConnectionStateEvent,
  type RemoteWorkspaceRecoveryState,
  type WorkspaceSession,
} from "./session";
import {
  persistTabs,
  readPersistedTabs,
  removeTab,
  upsertTab,
  type ProjectTab,
} from "./tabs";
import {
  persistRecents,
  readPersistedRecents,
  recentFolders,
  removeRecent,
  upsertRecent,
  type RecentEntry,
} from "./recents";
import {
  assetPrompt,
  readAssetSkips,
  writeAssetSkip,
  type AssetPromptState,
} from "./assetPrompt";
import type { TrayStyle } from "./tray";
import { detectPlatform } from "./platform";
import { projectDirOf, type FsActionsAdapter } from "./adapter/fsActions";
import {
  focusRecheckAllowed,
  focusRecheckDue,
  initialUpdaterState,
  reduceUpdater,
  type UpdaterState,
} from "./core/updater";
import type { PendingUpdate, UpdaterAdapter } from "./adapter/updater";
import {
  cliDeployPlan,
  cliInstallStatus,
  isDirOnPath,
  needsRedeploy,
  parseCliVersion,
  zprofilePlan,
  type CliInstallStatus,
  type CliPlatform,
} from "./core/cliInstall";
import type { CliInstallAdapter } from "./adapter/cliInstall";
import type { AppInfo } from "./adapter/appInfo";
import type { SettingsSection } from "./settingsCatalog";

const FAILURE_TOAST_ID = "desktop-operation-failure";
/** 背景遠端分頁的連線檢查間隔（remote-resilience「背景遠端分頁的連線定期檢查」；不開放設定）。 */
const CONNECTION_CHECK_INTERVAL_MS = 60_000;
type FailureMessageKey =
  | "store.claimFailed"
  | "store.deleteFailed"
  | "store.archiveFailed"
  | "store.archiveAfterDiscardFailed"
  | "store.discardReviewFailed"
  | "store.archiveAfterDiscardVerifyFailed"
  | "store.archiveAfterDiscardBothFailed"
  | "store.discardVerifyFailed"
  | "store.reviewActionUnsupported"
  | "store.revertFailed"
  | "store.discussionArchiveFailed"
  | "store.reorderFailed"
  | "store.setDependsFailed"
  | "store.openProjectFailed"
  | "store.initFailed"
  | "store.adoptFailed"
  | "store.documentActionFailed";

/** error 缺席時不輸出尾綴——訊息本身已完整，且錯誤細節不得夾帶工程詞給使用者。 */
function showFailureToast(subject: string, messageKey: FailureMessageKey, error?: unknown): void {
  const detail = error === undefined ? "" : ` ✗ ${String(error)}`;
  toast.error(`${subject} · ${appT(messageKey)}${detail}`, { id: FAILURE_TOAST_ID });
}

/** remote 拖排放開後的暫時可見序：只按 UI 已解析好的鄰居移動，不理解 rank。 */
function moveBetweenNeighbors<T>(
  items: T[],
  itemId: (item: T) => string,
  id: string,
  prevId: string | null,
  nextId: string | null,
): T[] {
  const moving = items.find((item) => itemId(item) === id);
  if (!moving) return items;
  const remaining = items.filter((item) => itemId(item) !== id);
  const nextIndex = nextId === null ? -1 : remaining.findIndex((item) => itemId(item) === nextId);
  if (nextIndex >= 0) {
    return [...remaining.slice(0, nextIndex), moving, ...remaining.slice(nextIndex)];
  }
  const prevIndex = prevId === null ? -1 : remaining.findIndex((item) => itemId(item) === prevId);
  const insertAt = prevIndex >= 0 ? prevIndex + 1 : nextId !== null ? 0 : remaining.length;
  return [...remaining.slice(0, insertAt), moving, ...remaining.slice(insertAt)];
}

/** 主頁面：變更看板（預設）、規格頁、手冊頁、已封存頁、專案設定或應用程式設定。 */
export type BoardView = "board" | "specs" | "manual" | "archived" | "project-settings" | "settings";
type SettingsView = "project-settings" | "settings";
export const isSettingsView = (v: BoardView): v is SettingsView => v === "settings" || v === "project-settings";

/** 逐連線登入互動狀態（desktop-connections；client-browser-login D9）：
 * patInput＝server 只收存取金鑰或沒有 device flow，就地收 PAT（規格 PAT
 * fallback）；awaitingApproval／awaitingBrowser＝等待裝置核准／等待瀏覽器登入，
 * 由 Rust 經事件送來，承載裝置碼與驗證網址或授權網址，以及截止時刻（倒數由
 * 呈現層以截止時刻計算）；notice＝非錯誤提示（如 PAT 登出後的帳號頁撤銷提醒）。 */
export type ConnectionPhase =
  | { kind: "idle" }
  | { kind: "busy" }
  | LoginPhase
  | { kind: "patInput"; error: string | null }
  | { kind: "notice"; message: string }
  | { kind: "error"; message: string };

export interface WorkspaceChooserIntent {
  initialConnectionId?: string | null;
  initialServerUrl?: string | null;
  /** 既有 marker 缺工具選集時，預填 scope 讓 chooser 直達 checkout 步驟。 */
  initialScope?: { projectKey: string; repoKey: string } | null;
  /** 既有 marker 缺工具選集時，預填 checkout 資料夾路徑（chooser 直接 inspect）。 */
  initialCheckoutPath?: string | null;
  /** 空狀態「連線 Server」入口：chooser 直接起始於 Server 步驟。 */
  initialStep?: "server";
}

/** 設定頁 CLI 卡的呈現視圖（core 判定的彙整結果）。 */
export interface CliInstallView {
  platform: CliPlatform;
  status: CliInstallStatus;
  /** 平台是否支援 app 內佈署動作（macOS／AppImage）。 */
  canDeploy: boolean;
  /** 已佈署但佈署目錄不在 PATH——介面提示加入方式。 */
  pathHint: boolean;
  /** 佈署目錄（提示文案用；不支援佈署的平台為 null）。 */
  deployDir: string | null;
  /** 佈署動作進行中。 */
  busy: boolean;
  /** 佈署失敗的單行錯誤（null＝無）。 */
  error: string | null;
}

export interface RemoteMarkerConflict {
  path: string;
  url: string;
  repo: string | null;
}

/** 看板討論欄底「已轉出」收合列的展開記憶鍵（desktop-board-reskin design D2）：
 * app 本機（localStorage）、值為 "true"／"false"，不寫入任何專案目錄。 */
export const PROMOTED_EXPANDED_STORAGE_KEY = "speclink.board.promotedExpanded";

/** 鍵缺席、壞值或 localStorage 不可用一律視為收合（false），不拋錯。 */
function readPromotedExpanded(): boolean {
  try {
    return localStorage.getItem(PROMOTED_EXPANDED_STORAGE_KEY) === "true";
  } catch {
    return false;
  }
}

/** 清單每頁筆數的記憶鍵（desktop-list-pages-reskin design D7）：app 本機（localStorage）、
 * 值為 JSON 物件，不寫入任何專案目錄。 */
export const PAGE_SIZES_STORAGE_KEY = "speclink.list.pageSizes";

/** 記住每頁筆數的三個清單：規格頁、已封存「變更」節與「討論」節。 */
export type PageSizeList = "specs" | "archivedChanges" | "archivedDiscussions";
export type PageSizes = Record<PageSizeList, number>;

/** 逐欄讀回：只接受 PAGE_SIZE_OPTIONS 內的值（0 會讓總頁數變無限大），其他一律 PAGE_SIZE。
 * 鍵缺席、壞 JSON、非物件或 localStorage 不可用都不拋錯。 */
function readPageSizes(): PageSizes {
  let saved: unknown = null;
  try {
    saved = JSON.parse(localStorage.getItem(PAGE_SIZES_STORAGE_KEY) ?? "null");
  } catch {
    // 壞 JSON 或 localStorage 不可用：當作沒記過。
  }
  const record = saved !== null && typeof saved === "object" && !Array.isArray(saved) ? (saved as Record<string, unknown>) : {};
  const pick = (list: PageSizeList) => {
    const value = record[list];
    return typeof value === "number" && PAGE_SIZE_OPTIONS.includes(value) ? value : PAGE_SIZE;
  };
  return { specs: pick("specs"), archivedChanges: pick("archivedChanges"), archivedDiscussions: pick("archivedDiscussions") };
}

/** 更新頁「啟動時在背景檢查新版本」開關的記憶鍵（desktop-settings-mode design D6）：app 本機、
 * 值為 "true"／"false"；只有 "false" 關閉——鍵缺席、壞值或 localStorage 不可用都維持預設開。 */
export const UPDATER_AUTO_CHECK_STORAGE_KEY = "speclink.updater.autoCheck";

function readUpdaterAutoCheck(): boolean {
  try {
    return localStorage.getItem(UPDATER_AUTO_CHECK_STORAGE_KEY) !== "false";
  } catch {
    return true;
  }
}

/** 新增遠端專案時預設使用的連線（desktop-settings-mode design D7）：app 本機、值為 connection id。
 * 指向的連線不存在或未登入時由新增專案對話框忽略，這裡不驗證。 */
export const DEFAULT_CONNECTION_STORAGE_KEY = "speclink.defaultConnection";

function readDefaultConnectionId(): string | null {
  try {
    return localStorage.getItem(DEFAULT_CONNECTION_STORAGE_KEY) || null;
  } catch {
    return null;
  }
}

export interface AppState {
  changes: ChangeItem[];
  /** 清單 payload 的頂層 planError（依賴成環訊息；null＝無成環或資料源不供）。 */
  planError: string | null;
  /** 清單 payload 的頂層 next（plan 的下一個；缺鍵、成環或 plan 不可得為 null）——路線圖的「下一個」籤。 */
  planNext: string | null;
  /** 清單 payload 的頂層 unpromotedCuts（缺鍵為空陣列）——路線圖的「尚未轉出」欄。 */
  unpromotedCuts: UnpromotedCutItem[];
  specs: SpecItem[];
  archived: ArchivedItem[];
  /** 討論兩節（active 進看板第 0 欄、archived 進已封存頁討論節）。 */
  discussions: DiscussionLists;
  loaded: boolean;
  /** 活躍 workspace 有整批 refresh 在途——由在途計數導出，不手動記帳（design D2）。
   * 與 loaded 搭配才是骨架的條件：loaded 只說「有沒有真值」，讀取失敗時它維持
   * false（讀不到 ≠ 確認是空的），骨架的終止由此旗標負責。
   * 首訪後 loaded 恆為 true，故監看觸發的週期性刷新不會再讓骨架閃現。 */
  loadingActive: boolean;
  /** 活躍 workspace 最近一次整批載入以失敗收場（design D4）。與 loaded 搭配才是
   * 首訪失敗終態：`!loaded && loadFailed` 才顯示載入失敗提示——已有舊快取的
   * workspace 重載失敗照舊靜默沿用最後成功快照。成功載入即歸 false。 */
  loadFailed: boolean;
  /** 刷新世代——每次整批 refresh 完成後遞增；內容元件據此重載已載入的文件。 */
  refreshGen: number;
  /** 手冊索引（desktop-manual-page）：只在手冊視圖活躍時讀取與重取；null＝尚未載入
   * （骨架）。切換分頁即清空——索引屬於當時的 workspace。 */
  manual: ManualIndex | null;

  boardView: BoardView;
  /** 看板頁顯示哪一種檢視：app 層級、啟動時為 cards、不寫入任何檔案；詳情頁開關不動它。 */
  boardMode: BoardMode;
  /** 應用程式設定的所在分類（desktop-settings-mode design D1）：切回設定模式時沿用上次分類。 */
  settingsSection: SettingsSection;
  /** 專案設定的所在分類；遠端專案無 .speclink.yaml 頁，呈現端退回專案說明。 */
  projectSettingsSection: ProjectSettingsSection;
  /** 兩種設定模式的返回去處：進入設定前所在的頁面（兩種設定模式之間切換不改寫）。 */
  settingsReturnView: Exclude<BoardView, SettingsView>;
  view: ListView;
  query: string;
  /** 看板搜尋字串——與已封存頁的 query 各自獨立；不持久化、不跨啟動保留（spec）。 */
  boardQuery: string;
  /** 討論欄底「已轉出」收合列的展開狀態（design D2）：初值自 app 本機鍵讀，跨啟動保留。 */
  promotedExpanded: boolean;
  /** 清單每頁筆數（design D7）：初值自 app 本機鍵讀，三個清單各自跨啟動保留。 */
  pageSizes: PageSizes;
  /** 看板全文查詢命中（design D6）：去抖後由 searchWorkspace 回填；空 query 恆空。 */
  searchHits: SearchHit[];
  expandedName: string | null;

  /** 詳情抽屜當前的 change（null=關閉）。 */
  detailChange: ChangeItem | null;
  /** 討論抽屜當前的討論（null=關閉）。 */
  detailDiscussion: DiscussionItem | null;
  /** 規格抽屜當前的 capability id（null=關閉；spec-archive-drawer design D2）。 */
  detailSpec: string | null;
  /** 封存抽屜當前目標（封存變更或封存討論；null=關閉）。 */
  detailArchived: ArchivedTarget | null;

  pendingArchive: string | null;
  /** 封存守門已處置完的品質站（spec「封存入口三選項擴及驗證工單」）：雙工單
   * 並存時使用者須對兩站分別處置，處置完的站記在這裡，才不會再彈一次。
   * 「照樣帶走」的站同時記進 `pendingArchiveCarry`。 */
  pendingArchiveSettled: { review: boolean; verify: boolean };
  /** 已選擇「照樣帶走」的站——全部處置完後一次隨封存上路。 */
  pendingArchiveCarry: { review: boolean; verify: boolean };
  pendingDelete: string | null;
  /** 待確認的退回提案中（change 名）。 */
  pendingRevert: string | null;
  /** 退回被守門擋下的證據（null＝無對話框）。 */
  revertBlocked: RevertBlockedInfo | null;
  /** 待確認的討論歸檔（slug）。 */
  pendingArchiveDiscussion: string | null;
  /** 變更詳情頁內呈現的 validate／analyze 結構化結果（keyed by change）；null=無。 */
  detailVerb: VerbDrawerResult | null;

  refresh: () => Promise<void>;
  /** 監看重掛（事件驅動）：workspace-changed 後重解析監看目標——worktree 增減
   * 會改變監看拓撲；Rust 端目標集合不變時沿用原監看，故可放心每次事件都叫。有 checkout 的
   * remote 分頁掛的是 checkout 的技能檔監看；沒有 checkout 的 remote 分頁不掛。 */
  rearmWatch: () => Promise<void>;
  /** 重取手冊索引：切到手冊視圖時、以及手冊視圖活躍下的每次整批 refresh
   * （workspace-changed 沿用同一條路，不新增監看目標）；交錯回應以最新為準。 */
  refreshManual: () => Promise<void>;
  setBoardView: (v: BoardView) => void;
  setBoardMode: (mode: BoardMode) => void;
  /** 開路線圖（speclink://roadmap 網址）：切回看板頁、離開詳情頁並顯示路線圖，與 openDetail 一樣收掉
   * 可取消浮層；不可取消浮層開啟中不改任何狀態。 */
  openRoadmap: () => void;
  /** 顯示看板（speclink://project 網址）：切回看板頁、離開詳情頁並固定顯示卡片檢視，與 openDetail 一樣收掉
   * 可取消浮層；不可取消浮層開啟中不改任何狀態。 */
  openBoard: () => void;
  /** 離開設定模式，回到 settingsReturnView。 */
  leaveSettings: () => void;
  setSettingsSection: (section: SettingsSection) => void;
  setProjectSettingsSection: (section: ProjectSettingsSection) => void;
  setView: (v: ListView) => void;
  setQuery: (q: string) => void;
  setBoardQuery: (q: string) => void;
  /** 寫回同一個 app 本機鍵（"true"／"false"）。 */
  setPromotedExpanded: (expanded: boolean) => void;
  /** 改一個清單的每頁筆數，並把整組值寫回同一個 app 本機鍵。 */
  setPageSize: (list: PageSizeList, size: number) => void;
  /** 生命週期清理：取消在途搜尋去抖 timer 並作廢在途回填——由擁有此 store 的
   * 元件卸載時呼叫，杜絕去抖在 store 卸載後才開火（否則漏出的 timer 會非同步觸發）。 */
  disposeSearch: () => void;
  toggleExpand: (name: string) => void;
  openDetail: (name: string) => void;
  openDiscussion: (slug: string) => void;
  openSpec: (capability: string) => void;
  openArchived: (target: ArchivedTarget) => void;
  /** 關閉詳情頁回宿主頁（Esc、麵包屑、‹ › 失效時共用）：一次清空四個詳情欄位與 detailVerb。 */
  closeDetailPage: () => void;
  requestArchive: (name: string) => void;
  confirmArchive: () => Promise<void>;
  cancelArchive: () => void;
  /** 三選項「放棄審查／放棄驗證」：先刪該站工單，再處置下一站或封存。 */
  confirmArchiveDiscardTicket: (station: "review" | "verify") => Promise<void>;
  /** 三選項「照樣帶走」：記下該站的帶走決定，再處置下一站或封存
   * （--carry-review／--carry-verify，永久顯示「曾審查／曾驗證未通過」）。 */
  confirmArchiveCarryTicket: (station: "review" | "verify") => Promise<void>;
  requestDelete: (name: string) => void;
  confirmDelete: () => Promise<void>;
  cancelDelete: () => void;
  /** 認領一個 change（RemoteOnly）；失敗以 toast 呈現 server 訊息。 */
  claimChange: (name: string) => Promise<void>;
  requestRevert: (name: string) => void;
  confirmRevert: () => Promise<void>;
  cancelRevert: () => void;
  /** 關閉守門對話框（唯一出路——不提供清理或強制退回）。 */
  dismissRevertBlocked: () => void;
  requestArchiveDiscussion: (slug: string) => void;
  confirmArchiveDiscussion: () => Promise<void>;
  cancelArchiveDiscussion: () => void;
  runVerb: (verb: Verb, change: string) => Promise<void>;
  /** 收合變更詳情頁的分析結果（再按分析或面板關閉鈕）。 */
  clearDetailVerb: () => void;
  /** 看板拖排寫回：把卡片排到兩鄰居之間（null＝欄頂／欄底）；失敗以 toast 呈現。 */
  reorderCard: (kind: CardKind, id: string, prevId: string | null, nextId: string | null) => Promise<void>;
  /** 排程分頁的前置新增／移除：寫回後刷新看板；引擎拒絕以 toast 呈現其訊息。 */
  setDepends: (change: string, on: string[], remove: boolean) => Promise<void>;

  // --- workspace／專案分頁列（注入 workspace adapter 時生效；design D3/D10/D11） ---
  /** 分頁清單（開啟順序；持久化於 app 本機）。分頁身分＝locator（workspace-session 決策 1）。 */
  tabs: ProjectTab[];
  /** session 集（locatorKey 為鍵；workspace-session 決策 6）——資料載入一律經活躍 session。 */
  sessions: Record<string, WorkspaceSession>;
  /** Rust connection 狀態事件套用至同 connection 的所有 remote sessions。 */
  applyRemoteConnectionState: (event: RemoteConnectionStateEvent) => void;
  /** 每條 connection 最後一則廣播的狀態（connectionId 為鍵）；沒有 session 的遠端分頁據此呈現。 */
  connectionStates: Record<string, RemoteConnectionStateEvent>;
  /** 全域監聽收到的連線狀態：記進 `connectionStates`，並套到同 connection 的所有 sessions。 */
  applyConnectionStateEvent: (event: RemoteConnectionStateEvent) => void;
  /** 對分頁列上遠端分頁所屬的每條 connection 各做一次連線檢查：去重、略過還在檢查中的
   * connection；命令回傳的目前狀態交給 applyConnectionStateEvent，命令被拒時靜默略過。 */
  checkRemoteConnections: () => Promise<void>;
  /** 每 60 秒呼叫一次 checkRemoteConnections；回傳停止函式。 */
  startConnectionChecks: () => () => void;
  /** 套用一則分頁的存取狀態事件（進入或解除「存取被拒」）。 */
  applyRemoteAccessState: (event: RemoteAccessStateEvent) => void;
  /** session 事件訂閱世代；重新認證完成後遞增，讓 active worker 解除再重掛。 */
  sessionEpoch: number;
  /** 目前 active 分頁的 locator key（null＝零分頁空狀態）。 */
  activeKey: string | null;
  /** 探測進行中的目標分頁 key（design D1）：本地分頁的 openProject 擋在翻頁前，
   * 期間畫面仍停在原 workspace——此鍵讓分頁列標出「正在切過去」。null＝無切換。 */
  pendingTabKey: string | null;
  /** 待確認的初始化目錄（uninitialized 判定觸發；null＝無對話框）。 */
  pendingInit: string | null;
  /** 待確認的啟用專案根（unadopted 判定觸發、錨定探測回報 root；null＝無對話框）。 */
  pendingAdopt: string | null;
  /** 待確認的啟用會先把 openspec/ 改名為 speclink/（desktop-spec-dir-migration D3）；
   * 只在 pendingAdopt 有值時有意義。 */
  pendingAdoptImport: boolean;
  /** 失效分頁錯誤（locator key → 單行訊息）。 */
  tabErrors: Record<string, string>;
  /** 最近開啟清單（design D1）：曾成功開啟過的 workspace，最新在前，與分頁列分離。 */
  recents: RecentEntry[];
  /** 自最近開啟清單移除一筆（狀態與 localStorage 同步）。 */
  forgetRecent: (key: string) => void;
  /** 尚無 session 的 remote 分頁復原狀態；執行期限定、不持久化。 */
  remoteRecovery: Record<string, RemoteWorkspaceRecoveryState>;
  /** null＝chooser 關閉；物件承載伺服器頁或 remote marker 的預選意圖。 */
  workspaceChooser: WorkspaceChooserIntent | null;
  openWorkspaceChooser: (intent?: WorkspaceChooserIntent) => void;
  closeWorkspaceChooser: () => void;
  /** local openspec/ 與 remote marker 並存時的強制選擇。 */
  pendingRemoteConflict: RemoteMarkerConflict | null;
  continueLocalFromConflict: () => Promise<void>;
  useServerFromConflict: () => Promise<void>;
  migrateLocalFromConflict: () => Promise<void>;
  cancelRemoteConflict: () => void;
  /** 正式遷移對話框的本機來源 root。 */
  migrationRoot: string | null;
  requestMigration: (root: string) => Promise<void>;
  cancelMigration: () => void;
  /** 開啟專案（dialog 或還原路徑）：三態分流。進入本機專案、整批載入成功、且載入完成時
   * 它仍是活躍分頁，才回傳該分頁的 locator key；其餘（未初始化、未啟用、remote 標記、
   * 探測或載入失敗、載入期間已切走）為 null。remoteViaChooser：remote 標記一律改開選擇器，
   * 不自動同步、不自動連線（speclink 網址入口，確認前零寫入）。 */
  openProjectAt: (path: string, options?: { remoteViaChooser?: boolean }) => Promise<string | null>;
  /** 開啟 remote workspace（remote-data-source 決策 6）：handshake 成功才建
   * session 與分頁並切至看板；失敗上拋、由開啟表單就地呈現。第四參數
   * dropLocalRoot 供本機資料夾轉 remote 的路徑移除同一資料夾的 local 最近
   * 開啟條目（design D2：同一資料夾不留兩筆）。 */
  openRemoteWorkspace: (
    connectionId: string,
    target: string,
    checkoutRoot?: string,
    dropLocalRoot?: string,
  ) => Promise<void>;
  /** 正式遷移完成後，以同 checkoutRoot 的 remote session 原地取代 local 分頁。 */
  replaceLocalWorkspaceWithRemote: (
    root: string,
    connectionId: string,
    target: string,
  ) => Promise<void>;
  /** 開資料夾選擇器再走 openProjectAt；取消即無事。 */
  openProjectViaDialog: () => Promise<void>;
  /** 點分頁（locator key）：remote 無 session 時先選取並進 restoring，失敗留在復原頁。 */
  activateTab: (key: string) => Promise<void>;
  /** 對既有 remote recovery 分頁原地重走 handshake，不改主視窗焦點。 */
  retryRemoteWorkspace: (key: string) => Promise<void>;
  /** 由 Tray 顯式開啟問題詳情：選取既有 recovery destination，但不隱含重試。 */
  showRemoteWorkspaceRecovery: (key: string) => void;
  closeTab: (key: string) => void;
  /** 專案層檔案系統動作（design D5）：作用於本機根或 remote checkout；無本機目錄時不動作。
   * 成功靜默、失敗 toast（i18n 鍵查表，否則原文）。 */
  revealProject: (key: string) => Promise<void>;
  openProjectInTerminal: (key: string) => Promise<void>;
  openProjectInEditor: (key: string) => Promise<void>;
  copyProjectPath: (key: string) => Promise<void>;
  /** 詳情頁「開啟 ▾」的文件定位（design D4）：活躍專案有本機目錄時由 core 解析磁碟位置
   * （與讀文件同一套：worktree 副本、spec 目錄名、已封存討論）；remote 無 checkout、
   * 查不到或 core 回報錯誤時為 null。 */
  locateDocument: (doc: DocumentRef) => Promise<DocumentLocation | null>;
  /** 對已定位文件的動作：成功靜默、失敗以失敗 toast 呈現（主詞為相對路徑）。 */
  openDocumentDefault: (location: DocumentLocation) => Promise<void>;
  revealDocument: (location: DocumentLocation) => Promise<void>;
  copyDocumentPath: (location: DocumentLocation) => Promise<void>;
  /** 把分頁已載入的文件原文寫入剪貼簿（remote 無 checkout 時唯一的文件動作）；失敗同上。 */
  copyDocumentContent: (text: string) => Promise<void>;
  /** 在檔案管理員顯示活躍專案內的相對路徑（提案影響段的路徑籤）：沒有本機目錄時不動作；
   * 失敗以失敗 toast 呈現（主詞為相對路徑）。 */
  revealProjectPath: (relative: string) => Promise<void>;
  confirmInit: (tools: string[]) => Promise<void>;
  cancelInit: () => void;
  confirmAdopt: (tools: string[]) => Promise<void>;
  cancelAdopt: () => void;
  /** 啟動：還原持久化分頁、依持久化 activeKey 切回最後活躍專案（完成即 resolve）；
   * 背景 local 分頁各探測一次路徑有效性，不等它們完成。 */
  restoreTabs: () => Promise<void>;
  /** Ctrl+Tab：循環切至下一分頁（走開啟專案語意）。 */
  cycleTab: () => Promise<void>;
  /** Ctrl+1..9：直達第 N 個分頁（1-based；超界不動作）。 */
  gotoTab: (n: number) => Promise<void>;

  // --- 技能檔過期提示（desktop-instruction-staleness-prompt；決策 4/6/7） ---
  /** 各分頁上次探測的提示（locator key → 值；null＝不提示：現版、無法判定或已略過同版）。
   * 只在分頁活躍時探測，切走後保留上次結果供圖示列琥珀點用；活躍分頁的提示以
   * `selectAssetPrompt` 推算（desktop-notice-relocation design D1）。 */
  assetPrompts: Record<string, AssetPromptState | null>;
  /** 更新失敗的單行訊息（呈現於提示原位、可重試）；成功或重查即清空。 */
  assetUpdateError: string | null;
  /** 更新進行中（動作停用、避免重複觸發）。 */
  assetUpdating: boolean;
  /** 上次更新的規格資料夾遷移結果與套用它的分頁（確認框的完成態；desktop-spec-dir-migration
   * D2）；null＝沒有待讀的完成態。以 `selectAssetMigrated` 取活躍分頁的那一份，關框才清空。 */
  assetMigrated: (AssetUpdateResult["migrated"] & { key: string }) | null;
  /** 對活躍本地分頁重跑探測並裁決是否提示；remote 分頁與無 adapter 時無動作。 */
  refreshAssetPrompt: () => Promise<void>;
  /** 主動作（更新／安裝）：經引擎既有再生入口整套再生，成功後重查。按下前重探一次：
   * 遷移狀態與確認框所寫的不同時不更新，改顯示最新內容。 */
  applyAssetUpdate: () => Promise<void>;
  /** 收起確認框的遷移完成態。 */
  closeAssetMigrated: () => void;
  /** 保留現狀：記下此專案已略過當前產物層版號並收合提示，不寫入專案任何檔案。 */
  dismissAssetPrompt: () => void;

  // --- 自動更新（desktop-app「桌面自動更新」；design D6） ---
  /** 更新狀態機現值（core/updater reducer 驅動；執行期狀態、不持久化）。 */
  updater: UpdaterState;
  /** 檢查更新（manual＝手動入口）：自動失敗靜默、手動失敗浮出無法檢查。 */
  checkForUpdates: (manual: boolean) => Promise<void>;
  /** 關於頁的版本資訊（desktop-about-page design D1）；null＝尚未取得或取得失敗。 */
  appInfo: AppInfo | null;
  /** 首次進關於頁時取得並快取：已取得或取得中不重取；失敗維持 null，下次進頁再取。 */
  loadAppInfo: () => Promise<void>;
  /**
   * 主視窗回到前景時的重檢（desktop-app「回到前景逾一小時即重檢」）：距上次
   * 檢查（自動或手動皆計）滿 1 小時才走自動檢查；now 未給時取現在時刻。
   */
  recheckOnFocus: (now?: number) => Promise<void>;
  /** 使用者同意：下載並套用；簽章驗證失敗轉錯誤態、既有安裝不受影響。 */
  acceptUpdate: () => Promise<void>;
  /** 使用者稍後：回閒置、不下載。 */
  dismissUpdate: () => void;
  /** 套用完成後重啟為新版。 */
  relaunchToUpdate: () => Promise<void>;
  /** 設定頁軟體更新卡的聚焦旗標（圖示列更新鈕、toast「查看」、較新態「更新 Speclink」舉旗；
   * AppSettingsView 捲到卡後清回 false）。執行期狀態、不持久化。 */
  focusUpdater: boolean;
  /** 進設定模式的更新頁並聚焦（desktop-settings-mode design D1／D6）。 */
  openSettingsUpdate: () => void;
  clearFocusUpdater: () => void;
  /** 啟動時與回到前景的背景檢查開關（預設開、存 app 本機）：關閉時兩者都不發出，手動檢查照常。 */
  updaterAutoCheck: boolean;
  setUpdaterAutoCheck: (on: boolean) => void;

  // --- 安裝 CLI 指令（desktop-app「安裝 CLI 指令到 PATH」；design D5） ---
  /** CLI 佈署狀態視圖（null＝尚未探測或無 adapter；執行期狀態、不持久化）。 */
  cliInstall: CliInstallView | null;
  /** 探測狀態並執行 AppImage 版本不符的啟動自我修復；App 啟動與動作後呼叫。 */
  refreshCliInstall: () => Promise<void>;
  /** 顯式佈署動作（macOS symlink／AppImage 複製；其餘平台為 no-op）。 */
  installCli: () => Promise<void>;

  // --- 系統匣樣式（平台決定；tray 接線層訂閱分流） ---
  /** 系統匣樣式現值：macOS 與 Windows＝panel、Linux＝native-menu；執行期狀態、不持久化。 */
  trayStyle: TrayStyle;
  /** 面板建立失敗的單行錯誤（設定頁本機設定簽以獨立警示行浮出）。 */
  trayPanelError: string | null;
  /** 面板建立失敗的退回（spec：退回原生選單並浮出單行錯誤）。 */
  panelFallback: (message: string) => void;

  // --- server 連線（desktop-connections）：app 全域、不經 session 綁定 ---
  /** saved servers 清單（registry 檢視＋由 Keychain 推導的登入狀態）。 */
  connections: ConnectionView[];
  /** 逐連線互動狀態（keyed by origin；執行期狀態、不持久化）。 */
  connectionPhases: Record<string, ConnectionPhase>;
  /** needs-reauth 導向伺服器頁時要聚焦的 connection id。 */
  reauthConnectionId: string | null;
  openConnectionReauth: (connectionId: string) => void;
  /** 新增遠端專案時預設使用的連線（null＝不預選；存 app 本機）。 */
  defaultConnectionId: string | null;
  setDefaultConnectionId: (connectionId: string | null) => void;
  /** 重整連線清單。回傳讀取是否成功——失敗時清單保留現值，呼叫端據此區分
   * 「清單真的空」與「讀不到」（chooser 的最近開啟列靠它判定連線已移除）。 */
  refreshConnections: () => Promise<boolean>;
  /** 新增（同 origin 即更新顯示名）並隨即開始登入（決策 7）；登入不等到終態——
   * 等待面要在登入進行中就地顯示。無效輸入上拋、由表單就地呈現。回傳正規化
   * origin（決策三——供發起登入的介面追蹤該連線的互動狀態）；無 adapter 時回 null。 */
  addConnection: (baseUrl: string, name: string) => Promise<string | null>;
  /** 登入到終態：途中的等待階段原樣放進 connectionPhases；需要存取金鑰時轉
   * patInput、連線錯誤浮為可讀狀態。 */
  loginConnection: (origin: string) => Promise<void>;
  /** 取消等待中的登入：通知 Rust 結束等待、立即回未登入。 */
  cancelLogin: (origin: string) => void;
  /** PAT 單次過境提交；無效 PAT 留在輸入面並就地浮錯。 */
  submitPat: (origin: string, pat: string) => Promise<void>;
  logoutConnection: (origin: string) => Promise<void>;
  /** 移除連線（Rust 側先登出再刪條目——決策 6）。 */
  removeConnection: (id: string) => Promise<void>;
}

type WorkspaceSnapshot = Pick<
  AppState,
  | "changes"
  | "planError"
  | "planNext"
  | "unpromotedCuts"
  | "specs"
  | "archived"
  | "discussions"
  | "loaded"
  | "loadFailed"
>;

type CliProbe = Awaited<ReturnType<CliInstallAdapter["probe"]>>;

/** 探測結果 → 三態判定（版本解析與比對歸 core）。 */
function statusFromProbe(probe: CliProbe): CliInstallStatus {
  const deployed = probe.deployedVersionOutput
    ? parseCliVersion(probe.deployedVersionOutput)
    : null;
  return cliInstallStatus(deployed, probe.appVersion);
}

/** 探測＋判定 → 設定頁 CLI 卡視圖（PATH 提示只對 ~/.local/bin 佈署平台）。 */
function cliViewFrom(probe: CliProbe, status: CliInstallStatus): CliInstallView {
  const deploysToLocalBin = probe.platform === "macos" || probe.platform === "linux-appimage";
  const deployDir = deploysToLocalBin && probe.home ? `${probe.home}/.local/bin` : null;
  return {
    platform: probe.platform,
    status,
    canDeploy: deployDir !== null && probe.bundledCliPath !== null,
    pathHint:
      deployDir !== null &&
      status.kind !== "not-installed" &&
      !isDirOnPath(deployDir, probe.pathEnv, probe.pathDelimiter),
    deployDir,
    busy: false,
    error: null,
  };
}

/** createAppStore 的注入面（workspace-session 決策 6）：session 工廠取代全域
 * dataSource；workspace 為探測面（開專案／init／統計／選資料夾／監看重掛）。 */
export interface AppStoreDeps {
  /** local session 工廠（root、顯示名）；測試注入假 session。 */
  createSession: (root: string, name: string) => WorkspaceSession;
  /** remote session 工廠（remote-data-source 決策 6/7）：以 connectionId 與
   * workspace 識別（project 或 project/repo）走 handshake，成功回 session、
   * 失敗上拋——未注入時 remote 開啟入口不啟用。 */
  openRemote?: (
    connectionId: string,
    target: string,
    checkoutRoot?: string,
  ) => Promise<WorkspaceSession>;
  /** workspace 探測面；未注入時對應 UI 不啟用。 */
  workspace?: WorkspaceAdapter;
  /** server 連線面（desktop-connections）；未注入時伺服器頁籤不啟用。 */
  connections?: ConnectionsAdapter;
  /** local→remote 遷移與「採用 server」本機備份面。 */
  migration?: MigrationAdapter;
  /** 自動更新面（tauri-plugin-updater 委派）；未注入時更新入口不啟用。 */
  updater?: UpdaterAdapter;
  /** CLI 佈署面（探測與計畫執行）；未注入時安裝 CLI 卡不啟用。 */
  cliInstall?: CliInstallAdapter;
  /** 專案層檔案系統動作面（design D5）；未注入時四個動作不動作。 */
  fsActions?: FsActionsAdapter;
  /** 關於頁的版本資訊來源（Tauri `app_info`）；未注入時版本列顯示「—」。 */
  loadAppInfo?: () => Promise<AppInfo>;
}

/**
 * 待封存 change 上還沒處置的品質站工單（spec「封存入口三選項擴及驗證工單」）。
 * 順序固定：審查站在前、驗證站在後——雙工單並存時彈框順序不隨資料抖動。
 * 兩站都已處置、或本就無未結工單時回 null（走一般封存確認）。
 */
export function openTicketStation(
  changes: ChangeItem[],
  change: string,
  settled: { review: boolean; verify: boolean },
): "review" | "verify" | null {
  const item = changes.find((c) => c.name === change);
  if (!item) return null;
  if (!settled.review && item.reviewStatus === "inReview") return "review";
  if (!settled.verify && item.verifyStatus === "inVerify") return "verify";
  return null;
}

/** 封存守門的閒置狀態：無待封存目標，兩站都未處置、未帶走。 */
function idleArchiveGate(): Pick<AppState, "pendingArchive" | "pendingArchiveSettled" | "pendingArchiveCarry"> {
  return {
    pendingArchive: null,
    pendingArchiveSettled: { review: false, verify: false },
    pendingArchiveCarry: { review: false, verify: false },
  };
}

/**
 * 可取消浮層的歸零片段（spec「detail 抽屜互斥」）：變更詳情與討論抽屜開啟時展開
 * 進同一次 set，語意等同使用者按各浮層的「取消」或「關閉」。站別處置隨封存守門
 * 一起還原，下一次封存入口不沿用上一輪。之後新增可取消浮層只改這裡。
 */
function cancelableOverlaysCleared(): Partial<AppState> {
  return {
    workspaceChooser: null,
    pendingInit: null,
    pendingAdopt: null,
    pendingAdoptImport: false,
    ...idleArchiveGate(),
    pendingArchiveDiscussion: null,
    pendingDelete: null,
    pendingRevert: null,
    revertBlocked: null,
  };
}

/** 不可取消浮層（遷移、遠端衝突）開啟中——變更詳情與討論的開啟動作此時不改任何狀態；
 * speclink 網址（deepLink.ts）此時也不切換專案。 */
export function uncancelableOverlayOpen(s: Pick<AppState, "migrationRoot" | "pendingRemoteConflict">): boolean {
  return s.migrationRoot !== null || s.pendingRemoteConflict !== null;
}

/** 活躍專案清單中的變更——openDetail 與 speclink 網址共用的查找。 */
export function findChange(s: Pick<AppState, "changes">, name: string): ChangeItem | undefined {
  return s.changes.find((x) => x.name === name);
}

/** 活躍專案清單中的討論（進行中先於已封存）——openDiscussion 與 speclink 網址共用的查找。 */
export function findDiscussion(
  s: Pick<AppState, "discussions">,
  slug: string,
): AppState["discussions"]["active"][number] | undefined {
  return s.discussions.active.find((x) => x.slug === slug) ?? s.discussions.archived.find((x) => x.slug === slug);
}

/** 活躍分頁的遷移完成態：更新途中切走的分頁，切回來才顯示。 */
export function selectAssetMigrated(
  state: Pick<AppState, "activeKey" | "assetMigrated">,
): AppState["assetMigrated"] {
  return state.assetMigrated && state.assetMigrated.key === state.activeKey ? state.assetMigrated : null;
}

/** 活躍分頁的技能檔提示：`assetPrompts[activeKey]` 的推算值（null＝不提示）。 */
export function selectAssetPrompt(
  state: Pick<AppState, "activeKey" | "assetPrompts">,
): AssetPromptState | null {
  return state.activeKey ? (state.assetPrompts[state.activeKey] ?? null) : null;
}

/**
 * 建立 app 狀態 store（Zustand）。狀態集中此處、留在 apps/desktop；共用元件
 * （packages/ui）不依賴 store，仍經 props 取資料——守住資料源解耦。資料載入
 * 一律經活躍 session 的 dataSource（單活躍載入語意不變）。
 */
export function createAppStore(deps: AppStoreDeps): UseBoundStore<StoreApi<AppState>> {
  const {
    createSession,
    openRemote,
    workspace,
    connections: connectionsAdapter,
    migration,
    updater: updaterAdapter,
    cliInstall: cliInstallAdapter,
    fsActions: fsActionsAdapter,
    loadAppInfo: fetchAppInfo,
  } = deps;
  const store = create<AppState>((set, get) => {
    /** 切回看板頁、離開詳情頁並顯示指定的檢視，同時收掉可取消浮層；不可取消浮層開啟中不改任何狀態。 */
    const showBoardMode = (boardMode: BoardMode) => {
      if (uncancelableOverlayOpen(get())) return;
      get().setBoardView("board");
      set({ boardMode, ...cancelableOverlaysCleared() });
    };
    /** 分頁的本機目錄：local 為專案根、remote 為 checkout；remote 無 checkout 時為 null。 */
    const localDirOf = (key: string | null): string | null => {
      const tab = get().tabs.find((entry) => locatorKey(entry.locator) === key);
      return tab ? projectDirOf(tab.locator) : null;
    };
    /** 對分頁的本機目錄執行檔案系統動作；remote 無 checkout 時沒有本機目錄、不動作。 */
    const runOnProjectDir = async (
      key: string,
      action: "reveal" | "openTerminal" | "openEditor" | "copyText",
    ) => {
      const dir = localDirOf(key);
      if (!fsActionsAdapter || dir === null) return;
      try {
        await fsActionsAdapter[action](dir);
      } catch (e) {
        // appT 對未知鍵回原字串：i18n 鍵（fs.noEditor）查表、opener 原文照舊。
        toast.error(appT(String(e)));
      }
    };
    /** 文件動作的單槽失敗 toast：i18n 鍵（fs.notDocument）查表、opener 原文照舊。 */
    const runOnDocument = async (subject: string, run: () => Promise<void>) => {
      try {
        await run();
      } catch (e) {
        showFailureToast(subject, "store.documentActionFailed", appT(String(e)));
      }
    };
    // 全文查詢的去抖與 latest-wins 狀態（design D6）——閉包層、不進 store state。
    let searchSeq = 0;
    let searchTimer: ReturnType<typeof setTimeout> | null = null;
    // check 找到的待套用更新（承載 plugin 的下載句柄）——閉包層、不進 store state。
    let pendingUpdate: PendingUpdate | null = null;
    // 上次真正進入檢查中的時刻（前景重檢的節流依據；design D2）——閉包層、不持久化。
    let lastCheckedAt: number | null = null;
    // 還在檢查中的 connection：同一條 connection 的檢查不重疊——閉包層、不進 store state。
    const checkingConnections = new Set<string>();
    // 每條 connection 的狀態世代：登出或移除連線時遞增，之前送出的檢查回傳就作廢。
    const connectionGenerations = new Map<string, number>();
    /** 登出或移除連線後，Rust 端的連線狀態跟著消失：前端記的那份也拿掉，進行中的檢查回傳不再寫回。 */
    const forgetConnectionStates = (ids: string[]) => {
      const states = { ...get().connectionStates };
      for (const id of ids) {
        delete states[id];
        connectionGenerations.set(id, (connectionGenerations.get(id) ?? 0) + 1);
      }
      set({ connectionStates: states });
    };
    // 關於頁版本資訊的取得中 promise：併發進頁只發一次。
    let appInfoInFlight: Promise<void> | null = null;
    // 已以 toast 提示過的目標版本（desktop-notice-relocation design D4：同一版本於 app 執行期間
    // 只發一次）——閉包層、執行期記憶、不持久化。
    let notifiedVersion: string | null = null;
    // 最後一次 CLI 佈署探測（installCli 取 home 與 sidecar 路徑）——閉包層。
    let lastCliProbe: Awaited<ReturnType<CliInstallAdapter["probe"]>> | null = null;
    // remote handshake 世代只屬目前 app 執行期；同 locator 僅最新結果可落地。
    const remoteOpenGeneration = new Map<string, number>();
    // 看板最後成功內容只活在本次 app 執行期，依 locator 隔離且不進 localStorage。
    const workspaceSnapshots = new Map<string, WorkspaceSnapshot>();
    const latestRefreshGeneration = new Map<string, number>();
    let nextRefreshGeneration = 0;
    // 手冊索引的 latest-wins 世代——閉包層、不進 store state。
    let manualGeneration = 0;
    // 每個 workspace 的整批載入在途筆數（design D1）：refresh 進場 +1、settle -1，
    // 歸零即刪 key。「載入中」由這裡導出，沒有任何入口／出口需要自己記帳。
    // 非 React 狀態——讀取端一律看導出的 loadingActive。
    const inflightRefreshes = new Map<string, number>();

    function emptyWorkspaceSnapshot(): WorkspaceSnapshot {
      return {
        changes: [],
        planError: null,
        planNext: null,
        unpromotedCuts: [],
        specs: [],
        archived: [],
        discussions: { active: [], archived: [] },
        loaded: false,
        loadFailed: false,
      };
    }

    function visibleWorkspaceSnapshot(key: string): WorkspaceSnapshot {
      return workspaceSnapshots.get(key) ?? emptyWorkspaceSnapshot();
    }

    function resetWorkspaceTransientState(): Partial<AppState> {
      if (searchTimer !== null) {
        clearTimeout(searchTimer);
        searchTimer = null;
      }
      searchSeq++;
      return {
        searchHits: [],
        expandedName: null,
        detailChange: null,
        detailDiscussion: null,
        detailSpec: null,
        detailArchived: null,
        ...idleArchiveGate(),
        pendingDelete: null,
        pendingRevert: null,
        revertBlocked: null,
        pendingArchiveDiscussion: null,
        detailVerb: null,
        manual: null,
      };
    }

    /** 技能檔探測的對象：本機專案（探測它的專案根），或有 checkout 的 remote 專案（基準是
     * Server 提供的技能）。`skipKey` 是略過記憶的鍵：本機專案是專案根，remote 專案是分頁的鍵。 */
    type AssetSubject =
      | { kind: "local"; root: string; skipKey: string }
      | { kind: "remote"; checkout: RemoteCheckout; skipKey: string };

    /** 探測 `subject` 的技能檔並裁決提示；探測失敗照樣拋出，由呼叫端決定怎麼呈現。
     * Server 沒有提供技能（null）時沒有可比的基準：不提示。 */
    async function promptAt(ws: WorkspaceAdapter, subject: AssetSubject): Promise<AssetPromptState | null> {
      const probe =
        subject.kind === "remote" ? await ws.probeRemoteAssets(subject.checkout) : await ws.probeAssets(subject.root);
      return probe ? assetPrompt(probe, subject.skipKey, readAssetSkips()) : null;
    }

    /** 探測指定分頁的技能檔並記進該分頁的記憶（結果屬於探測時的分頁，期間切走也不錯置）。 */
    async function probeAssetPromptFor(ws: WorkspaceAdapter, key: string, subject: AssetSubject): Promise<void> {
      let next: AssetPromptState | null;
      try {
        next = await promptAt(ws, subject);
      } catch {
        // 探測不可用（remote 專案連不上也是）等同無法判定：靜默不提示，開專案不受影響。
        next = null;
      }
      set({ assetPrompts: { ...get().assetPrompts, [key]: next } });
    }

    /** 活躍分頁的技能檔探測對象：本機專案，或有 checkout 的 remote 專案。沒有 checkout
     * 的 remote 分頁（只看規格）與零分頁回 null——沒有受管的技能檔可查。 */
    function activeAssetSubject(): AssetSubject | null {
      const key = get().activeKey;
      const locator = key ? get().sessions[key]?.locator : undefined;
      if (!key || !locator) return null;
      if (locator.kind === "local") return { kind: "local", root: locator.root, skipKey: locator.root };
      if (!locator.checkoutRoot) return null;
      return {
        kind: "remote",
        skipKey: key,
        checkout: {
          connectionId: locator.connectionId,
          project: locator.projectId,
          repo: locator.repoId,
          checkout: locator.checkoutRoot,
        },
      };
    }

    /** 指定 workspace 是否有整批載入在途（loadingActive 的唯一真相）。 */
    function loadingActiveFor(key: string | null): boolean {
      return key !== null && (inflightRefreshes.get(key) ?? 0) > 0;
    }

    /** refresh 進場：在第一個 await 前 +1，並重算導出旗標。 */
    function beginInflight(key: string): void {
      inflightRefreshes.set(key, (inflightRefreshes.get(key) ?? 0) + 1);
      syncLoadingActive();
    }

    /** refresh settle（成功、失敗、世代過期皆同一條路）：-1，歸零即刪 key。 */
    function endInflight(key: string): void {
      const next = (inflightRefreshes.get(key) ?? 1) - 1;
      if (next > 0) inflightRefreshes.set(key, next);
      else inflightRefreshes.delete(key);
      syncLoadingActive();
    }

    /** 計數變動後重算導出值；未變動不寫 state（避免無謂重渲染）。 */
    function syncLoadingActive(): void {
      const next = loadingActiveFor(get().activeKey);
      if (get().loadingActive !== next) set({ loadingActive: next });
    }

    /** 翻頁到某 workspace 時的可見狀態：其快照＋（換 workspace 時）暫態重置。
     * 載入中不由入口表態——導出自該 key 的在途計數，接載入的入口在同一同步段內
     * 起 refresh（計數 +1）故與 activeKey 同批落下，不接載入的入口天然為 false。 */
    function workspaceActivationState(key: string): Partial<AppState> {
      const snapshot = visibleWorkspaceSnapshot(key);
      return {
        ...snapshot,
        ...(get().activeKey === key ? {} : resetWorkspaceTransientState()),
        loadingActive: loadingActiveFor(key),
      };
    }

    function beginRefresh(key: string): number {
      const generation = ++nextRefreshGeneration;
      latestRefreshGeneration.set(key, generation);
      return generation;
    }

    function isCurrentRefresh(key: string, generation: number): boolean {
      return latestRefreshGeneration.get(key) === generation;
    }

    function pruneWorkspaceSnapshots(live: Set<string>): void {
      for (const key of workspaceSnapshots.keys()) {
        if (!live.has(key)) workspaceSnapshots.delete(key);
      }
      for (const key of latestRefreshGeneration.keys()) {
        if (!live.has(key)) latestRefreshGeneration.delete(key);
      }
    }

    function bumpRemoteOpenGeneration(key: string): number {
      const generation = (remoteOpenGeneration.get(key) ?? 0) + 1;
      remoteOpenGeneration.set(key, generation);
      return generation;
    }

    function isCurrentRemoteOpen(key: string, generation: number): boolean {
      return remoteOpenGeneration.get(key) === generation;
    }

    /** 活躍 session；零分頁空狀態回 null。 */
    function activeSession(): WorkspaceSession | null {
      const { activeKey, sessions } = get();
      return (activeKey && sessions[activeKey]) || null;
    }

    /** 活躍 session 的 dataSource；零分頁空狀態回 null（資料操作一律早退）。 */
    function activeDataSource(): SpeclinkDataSource | null {
      return activeSession()?.dataSource ?? null;
    }

    /** 封存終局的共同收尾（D1）：成功由畫面表達（關抽屜、不發 toast），失敗以
     * 單槽 toast 呈現 core 的訊息；兩條路都重載。`archive` 動詞與「照樣帶走」
     * 都是封存終局，收尾只此一份。 */
    async function settleArchive(
      change: string,
      run: () => Promise<unknown>,
      failKey: FailureMessageKey = "store.archiveFailed",
    ) {
      try {
        await run();
        set({ detailChange: null });
      } catch (e) {
        showFailureToast(change, failKey, e);
      }
      await get().refresh();
    }

    /** 三選項處置進行中——連點守門（對話框按鈕未鎖，await 期間再點直接忽略）。 */
    let ticketSettling = false;

    /**
     * 封存守門的一站處置收尾（spec「封存入口三選項擴及驗證工單」）：記下本站
     * 已處置與是否帶走，另一站仍有未結工單就留在守門流程（App 會彈該站的對話
     * 框），否則帶著累積的旗標真正封存。工單在 discard 已刪且不可回復——封存
     * 此後失敗的提示由「已放棄了哪些站」導出，不得退化成單純「封存失敗」。
     *
     * `prior` 是按下處置當下的守門快照：discard 在途時守門可能已被收掉（開抽屜）或
     * 換了目標（另一個封存入口），已送出的處置照快照走完，守門狀態只在仍屬本
     * change 時回寫。
     */
    async function settleStation(
      change: string,
      station: "review" | "verify",
      carry: boolean,
      prior: Pick<AppState, "pendingArchiveSettled" | "pendingArchiveCarry">,
    ) {
      const settled = { ...prior.pendingArchiveSettled, [station]: true };
      const carried = { ...prior.pendingArchiveCarry, [station]: carry };
      const stillGating = get().pendingArchive === change;
      if (stillGating) set({ pendingArchiveSettled: settled, pendingArchiveCarry: carried });
      if (openTicketStation(get().changes, change, settled)) {
        // 另一站的工單還沒處置——守門流程繼續；守門已被收掉則停在這裡，等同在下一站按取消。
        return;
      }
      if (stillGating) set({ pendingArchive: null });
      const dataSource = activeDataSource();
      if (!dataSource) {
        showFailureToast(change, "store.reviewActionUnsupported");
        return;
      }
      const discardedReview = settled.review && !carried.review;
      const discardedVerify = settled.verify && !carried.verify;
      const failKey: FailureMessageKey =
        discardedReview && discardedVerify
          ? "store.archiveAfterDiscardBothFailed"
          : discardedReview
            ? "store.archiveAfterDiscardFailed"
            : discardedVerify
              ? "store.archiveAfterDiscardVerifyFailed"
              : "store.archiveFailed";
      if (!carried.review && !carried.verify) {
        await settleArchive(change, () => dataSource.runVerb("archive", change), failKey);
        return;
      }
      const archiveCarry = dataSource.archiveCarry;
      if (!archiveCarry) {
        showFailureToast(change, "store.reviewActionUnsupported");
        return;
      }
      await settleArchive(
        change,
        () => archiveCarry(change, carried.review, carried.verify),
        failKey,
      );
    }

    /** 逐連線互動狀態的單點更新（desktop-connections）。 */
    function setConnectionPhase(origin: string, phase: ConnectionPhase) {
      set({ connectionPhases: { ...get().connectionPhases, [origin]: phase } });
    }

    /** 每個 origin 目前這一輪登入的編號：取消或重按登入就換新一輪，前一輪晚到的
     * 階段與結果一律作廢，不得復活等待面或蓋掉新一輪的狀態。 */
    const loginRuns = new Map<string, number>();
    function nextLoginRun(origin: string): number {
      const run = (loginRuns.get(origin) ?? 0) + 1;
      loginRuns.set(origin, run);
      return run;
    }

    /** 登入成功後原地復活同 connection 的全部已建立 remote sessions：逐一
     * handshake、保留失敗 session／分頁並標 tab error，最後重查與重掛 worker。 */
    async function recoverRemoteSessions(origin: string) {
      if (!openRemote) return;
      const connectionId = get().connections.find((entry) => entry.origin === origin)?.id;
      if (!connectionId) return;
      const targets = Object.entries(get().sessions).filter(
        ([, session]) =>
          session.locator.kind === "remote" && session.locator.connectionId === connectionId,
      );
      const recoveryKeys = get()
        .tabs.filter(
          (tab) =>
            tab.locator.kind === "remote" &&
            tab.locator.connectionId === connectionId &&
            !get().sessions[locatorKey(tab.locator)],
        )
        .map((tab) => locatorKey(tab.locator));
      if (targets.length === 0 && recoveryKeys.length === 0) return;

      const sessions = { ...get().sessions };
      const tabErrors = { ...get().tabErrors };
      for (const [key, session] of targets) {
        const locator = session.locator;
        if (locator.kind !== "remote") continue;
        try {
          const target = `${locator.projectId}/${locator.repoId}`;
          const fresh = locator.checkoutRoot
            ? await openRemote(connectionId, target, locator.checkoutRoot)
            : await openRemote(connectionId, target);
          if (fresh.id !== key) throw new Error("重新連線後專案身分不一致");
          sessions[key] = fresh;
          delete tabErrors[key];
        } catch (error) {
          tabErrors[key] = String(error);
        }
      }
      set({ sessions, tabErrors });
      for (const key of recoveryKeys) await reconnectRemoteTab(key, false);
      await get().refresh();
      set((state) => ({
        sessionEpoch: state.sessionEpoch + 1,
        boardView: "board",
        reauthConnectionId: null,
      }));
    }

    function pathName(path: string): string {
      const trimmed = path.replace(/[\\/]+$/, "");
      return trimmed.split(/[\\/]/).pop() || path;
    }

    /** 成功開啟的共同記入（design D2）：算出記到最前的新清單。dropKey 用於
     * 本機資料夾轉 remote 的路徑——同一資料夾不留 local 與 remote 兩筆。
     * 純計算不落地——持久化由呼叫端在 set 之後與 persistTabs 一起做，
     * 兩者之間拋錯才不會留下「已寫檔、狀態沒進去」的分歧。 */
    function recordRecent(entry: RecentEntry, dropKey?: string): RecentEntry[] {
      const base = dropKey ? removeRecent(get().recents, dropKey) : get().recents;
      return upsertRecent(base, entry);
    }

    /** 命中專案的共同尾聲：upsert session 與分頁（去重）、設 activeKey、清對話框、
     * persist、顯式重掛監看、整批 refresh。probe 為純探測，其回報值即後端真相。
     * 回傳該分頁的 locator key。 */
    async function enterProject(root: string, name: string): Promise<string> {
      const locator = { kind: "local", root } as const;
      const key = locatorKey(locator);
      const tabs = upsertTab(get().tabs, { locator, name });
      const recents = recordRecent({ locator, name });
      const sessions = { ...get().sessions };
      if (!sessions[key]) sessions[key] = createSession(root, name);
      // 淘汰出分頁列的 session 一併回收（上限丟最舊）。
      const live = new Set(tabs.map((t) => locatorKey(t.locator)));
      for (const k of Object.keys(sessions)) if (!live.has(k)) delete sessions[k];
      pruneWorkspaceSnapshots(live);
      const tabErrors = { ...get().tabErrors };
      delete tabErrors[key];
      set({
        tabs,
        recents,
        sessions,
        tabErrors,
        activeKey: key,
        pendingInit: null,
        pendingAdopt: null,
        ...workspaceActivationState(key),
      });
      persistTabs(tabs, key);
      persistRecents(recents);
      // 整批載入在翻頁的同一同步段內起跑（其計數 +1 在第一個 await 之前）——
      // 監看掛載可達秒級，先等它就會留下「已翻頁、尚未起載入」的空窗假空態。
      const loading = get().refresh();
      // 佔位 handler：await 之前的拒絕不觸發 unhandledrejection（下方 await 照樣取得結果）。
      loading.catch(() => {});
      // 監看顯式跟隨活躍 session（決策 5）；不可用僅失去自動刷新、app 照常。
      let watched = true;
      try {
        await workspace?.watchWorkspace(root);
      } catch {
        watched = false; /* 降級：無自動刷新 */
      }
      await loading;
      // 首批讀取先於掛載完成，窗口內的變動無事件也不在首批結果內——掛載成功後
      // 補一發蓋掉靜默過時窗口（降級模式本就無自動刷新，不補）。
      if (watched && get().activeKey === key) await get().refresh();
      return key;
    }

    /** remote session 的入列尾聲（remote-data-source 決策 6）：upsert 分頁與
     * session、設 activeKey、persist、整批 refresh。無檔案監看——事件面由
     * session 的 remote-workspace-changed 訂閱承擔。 */
    async function adoptRemoteSession(session: WorkspaceSession, dropRecentKey?: string) {
      const key = session.id;
      const tabs = upsertTab(get().tabs, {
        locator: session.locator,
        name: session.descriptor.name,
      });
      const recents = recordRecent(
        { locator: session.locator, name: session.descriptor.name },
        dropRecentKey,
      );
      const sessions = { ...get().sessions, [key]: session };
      const live = new Set(tabs.map((t) => locatorKey(t.locator)));
      for (const k of Object.keys(sessions)) if (!live.has(k)) delete sessions[k];
      pruneWorkspaceSnapshots(live);
      const tabErrors = { ...get().tabErrors };
      delete tabErrors[key];
      const remoteRecovery = { ...get().remoteRecovery };
      delete remoteRecovery[key];
      set({
        tabs,
        recents,
        sessions,
        tabErrors,
        remoteRecovery,
        activeKey: key,
        pendingInit: null,
        pendingAdopt: null,
        ...workspaceActivationState(key),
      });
      persistTabs(tabs, key);
      persistRecents(recents);
      await get().refresh();
    }

    /** 對已存在的 remote tab 重走 handshake。activate=true 只在使用者選取分頁時
     * 同步更新 activeKey；Tray／retry 使用 false，不得搶走目前作用中分頁。 */
    async function reconnectRemoteTab(key: string, activate: boolean) {
      if (!openRemote) return;
      const tab = get().tabs.find((candidate) => locatorKey(candidate.locator) === key);
      if (!tab || tab.locator.kind !== "remote") return;

      const generation = bumpRemoteOpenGeneration(key);
      set((state) => {
        const tabErrors = { ...state.tabErrors };
        delete tabErrors[key];
        return {
          ...(activate
            ? {
                activeKey: key,
                boardView: "board" as const,
                ...workspaceActivationState(key),
              }
            : {}),
          tabErrors,
          remoteRecovery: {
            ...state.remoteRecovery,
            [key]: { status: "restoring", failure: null },
          },
        };
      });
      if (activate) persistTabs(get().tabs, key);

      const { connectionId, projectId, repoId, checkoutRoot } = tab.locator;
      try {
        const session = checkoutRoot
          ? await openRemote(connectionId, `${projectId}/${repoId}`, checkoutRoot)
          : await openRemote(connectionId, `${projectId}/${repoId}`);
        if (!isCurrentRemoteOpen(key, generation)) return;
        if (!get().tabs.some((candidate) => locatorKey(candidate.locator) === key)) return;
        if (session.id !== key) throw new Error("重新連線後專案身分不一致");

        const tabs = get().tabs.map((candidate) =>
          locatorKey(candidate.locator) === key
            ? {
                ...candidate,
                locator: session.locator,
                name: session.descriptor.name,
              }
            : candidate,
        );
        const tabErrors = { ...get().tabErrors };
        delete tabErrors[key];
        const remoteRecovery = { ...get().remoteRecovery };
        delete remoteRecovery[key];
        set((state) => ({
          tabs,
          sessions: { ...state.sessions, [key]: session },
          tabErrors,
          remoteRecovery,
          // activeKey 先於 session 成立時，必須顯式觸發事件訂閱重新掛載。
          sessionEpoch: state.sessionEpoch + 1,
        }));
        // 重連是一次成功開啟（design D2）——remote 分頁的順序不得停在舊值。
        const recents = recordRecent({
          locator: session.locator,
          name: session.descriptor.name,
        });
        set({ recents });
        persistTabs(tabs, get().activeKey);
        persistRecents(recents);
        if (get().activeKey === key) await get().refresh();
      } catch (error) {
        if (!isCurrentRemoteOpen(key, generation)) return;
        if (!get().tabs.some((candidate) => locatorKey(candidate.locator) === key)) return;
        const failure = normalizeRemoteOpenFailure(error);
        set((state) => ({
          tabErrors: { ...state.tabErrors, [key]: failure.message },
          remoteRecovery: {
            ...state.remoteRecovery,
            [key]: { status: "error", failure },
          },
        }));
      }
    }

    return {
    changes: [],
    planError: null,
    planNext: null,
    unpromotedCuts: [],
    specs: [],
    archived: [],
    discussions: { active: [], archived: [] },
    loaded: false,
    loadingActive: false,
    loadFailed: false,
    refreshGen: 0,
    manual: null,
    boardView: "board",
    boardMode: "cards",
    settingsSection: "general",
    settingsReturnView: "board",
    projectSettingsSection: "context",
    view: "active",
    query: "",
    boardQuery: "",
    promotedExpanded: readPromotedExpanded(),
    pageSizes: readPageSizes(),
    searchHits: [],
    expandedName: null,
    detailChange: null,
    detailDiscussion: null,
    detailSpec: null,
    detailArchived: null,
    ...idleArchiveGate(),
    pendingDelete: null,
    pendingRevert: null,
    revertBlocked: null,
    pendingArchiveDiscussion: null,
    detailVerb: null,

    async refresh() {
      const sourceKey = get().activeKey;
      const session = sourceKey ? get().sessions[sourceKey] : null;
      if (!sourceKey || !session) return;
      const generation = beginRefresh(sourceKey);
      // 手冊視圖活躍時同批重取索引（外部寫入手冊目錄走的是同一個 workspace-changed）。
      if (get().boardView === "manual") void get().refreshManual();
      try {
        // 在途 +1 在第一個 await 之前；三條離開路徑（成功、失敗、世代過期）共用
        // 同一個 finally 遞減——沒有任何出口需要判斷「這面旗標歸不歸我收」。
        // +1 先落 Map 再重算導出值：重算的 set 即使被訂閱者炸掉，finally 仍會遞減。
        beginInflight(sourceKey);
        const dataSource = session.dataSource;
        // capability 驅動（remote-data-source 決策 2）：server 未提供的讀取跳過、
        // 以空集呈現（archived 頁另有提示卡），不讓整批 refresh 失敗。
        let loaded: [ChangeListPayload, SpecItem[], ArchivedItem[], DiscussionLists];
        try {
          loaded = await Promise.all([
            // 清單與頂層 planError 同一次 IO（add-change-plan-desktop design D1）。
            dataSource.listChanges(),
            dataSource.listSpecs(),
            session.capabilities.listArchived ? dataSource.listArchived() : Promise.resolve([]),
            dataSource.listDiscussions(),
          ]);
        } catch {
          // remote 壞天氣：最後一次成功 snapshot 是唯讀真值；任一 reload 失敗
          // 都不得用空集或部分結果覆蓋。連線呈現只由 Rust 狀態事件決定。
          // loaded 維持 false——讀不到不等於「確認是空的」；骨架的終止由在途計數負責。
          // 失敗終態隨快照存續（切走再切回仍記得）；只有現任世代寫得進去——
          // 先發的失敗不得蓋掉後發剛落地的成功。
          if (isCurrentRefresh(sourceKey, generation)) {
            workspaceSnapshots.set(sourceKey, {
              ...visibleWorkspaceSnapshot(sourceKey),
              loadFailed: true,
            });
            set((state) => (state.activeKey === sourceKey ? { loadFailed: true } : {}));
          }
          return;
        }
        const [{ changes, planError, next, unpromotedCuts }, specs, archived, discussions] = loaded;
        const snapshot: WorkspaceSnapshot = {
          changes,
          planError,
          planNext: next,
          unpromotedCuts,
          specs,
          archived,
          discussions,
          loaded: true,
          loadFailed: false,
        };
        if (!isCurrentRefresh(sourceKey, generation)) {
          // 世代過期＝同 key 有更新的 refresh 在途（或已自行收尾）——先發的資料已
          // 過時，不得覆蓋後發的結果。
          return;
        }
        workspaceSnapshots.set(sourceKey, snapshot);
        set((state) => (state.activeKey === sourceKey ? snapshot : {}));
        if (get().activeKey !== sourceKey) return;
        // 詳情開著時同步其資料（如任務數更新）
        const cur = get().detailChange;
        if (cur) {
          set({ detailChange: changes.find((c) => c.name === cur.name) ?? null });
        }
        // 討論抽屜開著時同步（輪數更新、轉出後 promotedTo 增長；封存則關閉）
        const curD = get().detailDiscussion;
        if (curD) {
          set({ detailDiscussion: discussions.active.find((d) => d.slug === curD.slug) ?? null });
        }
        // 清單就緒後遞增刷新世代——開著的內容檢視據此重載至磁碟現況。
        set((st) => ({ refreshGen: st.refreshGen + 1 }));
      } finally {
        endInflight(sourceKey);
      }
    },

    async rearmWatch() {
      const st = get();
      const locator = st.activeKey ? st.sessions[st.activeKey]?.locator : undefined;
      if (!locator) return;
      try {
        if (locator.kind === "local") await workspace?.watchWorkspace(locator.root);
        // 有 checkout 的 remote 專案：監看 checkout 的技能檔，供提示卡自動更新。
        else if (locator.checkoutRoot) await workspace?.watchCheckoutSkills(locator.checkoutRoot);
      } catch {
        /* 降級：無自動刷新 */
      }
    },

    async refreshManual() {
      const key = get().activeKey;
      const session = key ? get().sessions[key] : null;
      if (!key || !session) return;
      const generation = ++manualGeneration;
      let index: ManualIndex;
      try {
        index = await session.dataSource.listManualPages();
      } catch {
        // 讀不到不等於「確認是空的」：有舊索引沿用；首訪才落成尚無手冊的空索引。
        if (get().manual) return;
        index = emptyManualIndex(null);
      }
      // 交錯回應以最新為準；分頁已切走的結果丟棄（索引屬於當時的 workspace）。
      if (generation !== manualGeneration || get().activeKey !== key) return;
      set({ manual: index });
    },

    setBoardView(boardView) {
      const from = get().boardView;
      // 切換主區頁面＝離開詳情頁：四種詳情頁都疊在宿主頁上，不關就會蓋住新頁。
      set({
        boardView,
        ...(isSettingsView(boardView) && !isSettingsView(from) ? { settingsReturnView: from } : {}),
        reauthConnectionId: null,
        detailChange: null,
        detailDiscussion: null,
        detailSpec: null,
        detailArchived: null,
        detailVerb: null,
      });
      if (boardView === "manual") void get().refreshManual();
    },

    setBoardMode(boardMode) {
      set({ boardMode });
    },

    openRoadmap() {
      showBoardMode("roadmap");
    },

    openBoard() {
      showBoardMode("cards");
    },

    leaveSettings() {
      get().setBoardView(get().settingsReturnView);
    },

    setSettingsSection(settingsSection) {
      set({ settingsSection });
    },

    setProjectSettingsSection(projectSettingsSection) {
      set({ projectSettingsSection });
    },

    setView(view) {
      set({ view });
    },

    setQuery(query) {
      set({ query });
    },

    setPromotedExpanded(promotedExpanded) {
      set({ promotedExpanded });
      try {
        localStorage.setItem(PROMOTED_EXPANDED_STORAGE_KEY, String(promotedExpanded));
      } catch {
        // 寫不進 app 本機（私密模式、配額）只失去跨啟動記憶，本次執行期照常展開。
      }
    },

    setPageSize(list, size) {
      const pageSizes = { ...get().pageSizes, [list]: size };
      set({ pageSizes });
      try {
        localStorage.setItem(PAGE_SIZES_STORAGE_KEY, JSON.stringify(pageSizes));
      } catch {
        // 寫不進 app 本機（私密模式、配額）只失去跨啟動記憶，本次執行期照常生效。
      }
    },

    setBoardQuery(boardQuery) {
      set({ boardQuery });
      // 全文查詢（design D6）：200ms 去抖、latest-wins 序號防交錯；空 query 清
      // 命中並作廢在途；失敗靜默退回欄位比對（spec）——不彈錯、不阻斷輸入。
      if (searchTimer !== null) clearTimeout(searchTimer);
      const seq = ++searchSeq;
      if (!boardQuery.trim()) {
        set({ searchHits: [] });
        return;
      }
      searchTimer = setTimeout(() => {
        const dataSource = activeDataSource();
        if (!dataSource) return;
        void dataSource
          .searchWorkspace(boardQuery)
          .then((hits) => {
            if (seq === searchSeq) set({ searchHits: hits });
          })
          .catch(() => {
            if (seq === searchSeq) set({ searchHits: [] });
          });
      }, 200);
    },

    disposeSearch() {
      if (searchTimer !== null) {
        clearTimeout(searchTimer);
        searchTimer = null;
      }
      // 前進序號作廢任何已開火、在途的查詢回填（latest-wins 語意）。
      searchSeq++;
    },

    toggleExpand(name) {
      set({ expandedName: get().expandedName === name ? null : name });
    },

    // 詳情頁互斥（spec「詳情頁互斥」）：每個 open* 清除其他三個 detail 欄位，後開者
    // 取代先開者；互斥由此層保證，呼叫端入口（含 ‹ › 切換）不需自行先關再開。
    // 宿主歸位（spec「變更與討論詳情頁的宿主為看板」）：變更與討論詳情頁疊在看板上，
    // 開啟時同一次 set 內把宿主切回看板，一個落點涵蓋全部入口（系統匣、頁內跳轉、
    // 封存前「去蓋章」）；openSpec／openArchived 不在此列——其宿主本就是規格頁與
    // 已封存頁。兩者同時收掉可取消浮層（cancelableOverlaysCleared）；不可取消浮層
    // 開啟中則不改任何狀態（系統匣仍會把主視窗帶到前景）。
    openDetail(name) {
      if (uncancelableOverlayOpen(get())) return;
      const c = findChange(get(), name);
      // 換 change 清掉上一個 change 的動詞結果（detailVerb keyed by change）。
      if (c)
        set({
          detailChange: c,
          boardView: "board",
          detailVerb: null,
          detailDiscussion: null,
          detailSpec: null,
          detailArchived: null,
          ...cancelableOverlaysCleared(),
        });
    },

    openDiscussion(slug) {
      if (uncancelableOverlayOpen(get())) return;
      const d = findDiscussion(get(), slug);
      // 取代變更詳情頁時 detailVerb 一併清空（比照 closeDetailPage）。
      if (d)
        set({
          detailDiscussion: d,
          boardView: "board",
          detailChange: null,
          detailVerb: null,
          detailSpec: null,
          detailArchived: null,
          ...cancelableOverlaysCleared(),
        });
    },

    openSpec(capability) {
      set({
        detailSpec: capability,
        detailChange: null,
        detailVerb: null,
        detailDiscussion: null,
        detailArchived: null,
      });
    },

    openArchived(target) {
      set({
        detailArchived: target,
        detailChange: null,
        detailVerb: null,
        detailDiscussion: null,
        detailSpec: null,
      });
    },

    closeDetailPage() {
      set({
        detailChange: null,
        detailDiscussion: null,
        detailSpec: null,
        detailArchived: null,
        detailVerb: null,
      });
    },

    requestArchive(name) {
      set({ ...idleArchiveGate(), pendingArchive: name });
    },

    async confirmArchive() {
      const name = get().pendingArchive;
      set({ pendingArchive: null });
      if (name) await get().runVerb("archive", name);
    },

    cancelArchive() {
      set({ pendingArchive: null });
    },

    async confirmArchiveDiscardTicket(station) {
      const gate = get();
      const name = gate.pendingArchive;
      if (!name || ticketSettling) return;
      const dataSource = activeDataSource();
      const discard = station === "review" ? dataSource?.discardReview : dataSource?.discardVerify;
      if (!dataSource || !discard) {
        set({ pendingArchive: null });
        showFailureToast(name, "store.reviewActionUnsupported");
        return;
      }
      ticketSettling = true;
      try {
        try {
          await discard(name);
        } catch (e) {
          set({ pendingArchive: null });
          showFailureToast(
            name,
            station === "review" ? "store.discardReviewFailed" : "store.discardVerifyFailed",
            e,
          );
          await get().refresh();
          return;
        }
        await settleStation(name, station, false, gate);
      } finally {
        ticketSettling = false;
      }
    },

    async confirmArchiveCarryTicket(station) {
      const gate = get();
      const name = gate.pendingArchive;
      if (!name || ticketSettling) return;
      ticketSettling = true;
      try {
        await settleStation(name, station, true, gate);
      } finally {
        ticketSettling = false;
      }
    },

    async claimChange(name) {
      const dataSource = activeDataSource();
      if (!dataSource?.claim) return;
      try {
        await dataSource.claim(name);
      } catch (e) {
        // 已被他人持有時 server 的訊息帶持有人與建議動作——原樣入 toast 尾綴。
        showFailureToast(name, "store.claimFailed", e);
      }
      await get().refresh();
    },

    requestDelete(name) {
      set({ pendingDelete: name });
    },

    async confirmDelete() {
      const name = get().pendingDelete;
      set({ pendingDelete: null });
      if (!name) return;
      const dataSource = activeDataSource();
      if (!dataSource) return;
      try {
        await dataSource.deleteChange(name);
        set({ detailChange: null });
      } catch (e) {
        showFailureToast(name, "store.deleteFailed", e);
      }
      await get().refresh();
    },

    cancelDelete() {
      set({ pendingDelete: null });
    },

    requestRevert(name) {
      set({ pendingRevert: name });
    },

    async confirmRevert() {
      const name = get().pendingRevert;
      set({ pendingRevert: null });
      if (!name) return;
      const dataSource = activeDataSource();
      if (!dataSource) return;
      try {
        // UI 不預判守門——引擎是唯一裁決點;成功後不手動搬卡,重載後
        // startedAt 為空、勾選為 0,卡片依派生自然回提案中欄。
        await dataSource.revertChangeToProposed(name);
      } catch (e) {
        if (e instanceof RevertBlockedError) {
          set({
            revertBlocked: {
              change: name,
              checkedTasks: e.checkedTasks,
              touchedFiles: e.touchedFiles,
            },
          });
        } else {
          showFailureToast(name, "store.revertFailed", e);
        }
      }
      await get().refresh();
    },

    cancelRevert() {
      set({ pendingRevert: null });
    },

    dismissRevertBlocked() {
      set({ revertBlocked: null });
    },

    requestArchiveDiscussion(slug) {
      set({ pendingArchiveDiscussion: slug });
    },

    async confirmArchiveDiscussion() {
      const slug = get().pendingArchiveDiscussion;
      set({ pendingArchiveDiscussion: null });
      if (!slug) return;
      const dataSource = activeDataSource();
      if (!dataSource) return;
      try {
        await dataSource.archiveDiscussion(slug);
        set({ detailDiscussion: null });
      } catch (e) {
        showFailureToast(slug, "store.discussionArchiveFailed", e);
      }
      await get().refresh();
    },

    cancelArchiveDiscussion() {
      set({ pendingArchiveDiscussion: null });
    },

    async runVerb(verb, change) {
      const dataSource = activeDataSource();
      if (!dataSource) return;
      // archive 屬看板全域操作：成功由畫面表達，失敗以單槽 toast 呈現（D1）。
      if (verb === "archive") {
        await settleArchive(change, () => dataSource.runVerb(verb, change));
        return;
      }
      // 「分析」一鍵雙動詞（design D1）：validate＋analyze 併發執行、合併為
      // 單一結構化抽屜結果，不佔頂列。任一失敗即整批以 error 呈現、不靜默。
      try {
        const [v, a] = await Promise.all([
          dataSource.runVerb("validate", change),
          dataSource.runVerb("analyze", change),
        ]);
        const o = (v ?? {}) as { valid?: boolean; errors?: string[] };
        set({
          detailVerb: {
            change,
            validate: { valid: !!o.valid, errors: o.errors ?? [] },
            analyze: a as AnalyzeReport,
          },
        });
      } catch (e) {
        set({ detailVerb: { change, error: String(e) } });
      }
      await get().refresh();
    },

    clearDetailVerb() {
      set({ detailVerb: null });
    },

    async reorderCard(kind, id, prevId, nextId) {
      const dataSource = activeDataSource();
      if (!dataSource) return;
      const sourceKey = get().activeKey;
      const session = activeSession();
      let previousSnapshot: WorkspaceSnapshot | null = null;
      if (sourceKey && session?.locator.kind === "remote") {
        const current = get();
        previousSnapshot = workspaceSnapshots.get(sourceKey) ?? {
          changes: current.changes,
          planError: current.planError,
          planNext: current.planNext,
          unpromotedCuts: current.unpromotedCuts,
          specs: current.specs,
          archived: current.archived,
          discussions: current.discussions,
          loaded: current.loaded,
          loadFailed: current.loadFailed,
        };
        const optimistic: WorkspaceSnapshot =
          kind === "change"
            ? {
                ...previousSnapshot,
                changes: moveBetweenNeighbors(
                  previousSnapshot.changes,
                  (change) => change.name,
                  id,
                  prevId,
                  nextId,
                ),
              }
            : {
                ...previousSnapshot,
                discussions: {
                  ...previousSnapshot.discussions,
                  active: moveBetweenNeighbors(
                    previousSnapshot.discussions.active,
                    (discussion) => discussion.slug,
                    id,
                    prevId,
                    nextId,
                  ),
                },
              };
        workspaceSnapshots.set(sourceKey, optimistic);
        set((state) => (state.activeKey === sourceKey ? optimistic : {}));
      }
      try {
        await dataSource.reorderCard(kind, id, prevId, nextId);
      } catch (e) {
        // 寫回失敗不留假象（spec）：先復原最後成功 snapshot，再 refresh server 現況。
        if (sourceKey && previousSnapshot) {
          workspaceSnapshots.set(sourceKey, previousSnapshot);
          set((state) => (state.activeKey === sourceKey ? previousSnapshot! : {}));
        }
        showFailureToast(id, "store.reorderFailed", e);
      }
      await get().refresh();
    },

    async setDepends(change, on, remove) {
      const dataSource = activeDataSource();
      if (!dataSource) return;
      try {
        await dataSource.setDepends(change, on, remove);
      } catch (e) {
        // 引擎拒絕（自依賴、不存在、已封存、成環）：單行呈現引擎訊息，畫面不變。
        showFailureToast(change, "store.setDependsFailed", e);
        return;
      }
      await get().refresh();
    },

    // --- workspace／專案分頁列 ---
    tabs: [],
    sessions: {},
    sessionEpoch: 0,
    connectionStates: {},
    applyConnectionStateEvent(event) {
      const known = get().connectionStates[event.connectionId];
      if (known?.state !== event.state || known.message !== event.message) {
        set({ connectionStates: { ...get().connectionStates, [event.connectionId]: event } });
      }
      get().applyRemoteConnectionState(event);
    },
    async checkRemoteConnections() {
      if (!connectionsAdapter) return;
      const ids = new Set<string>();
      for (const { locator } of get().tabs) {
        if (locator.kind === "remote" && !checkingConnections.has(locator.connectionId)) {
          ids.add(locator.connectionId);
        }
      }
      await Promise.all(
        [...ids].map(async (id) => {
          checkingConnections.add(id);
          const generation = connectionGenerations.get(id) ?? 0;
          try {
            const current = await connectionsAdapter.checkConnection(id);
            if ((connectionGenerations.get(id) ?? 0) === generation) get().applyConnectionStateEvent(current);
          } catch {
            // 狀態由事件決定：命令被拒（連線已移除、非 Tauri 環境）不呈現。
          } finally {
            checkingConnections.delete(id);
          }
        }),
      );
    },
    startConnectionChecks() {
      const timer = setInterval(() => void get().checkRemoteConnections(), CONNECTION_CHECK_INTERVAL_MS);
      return () => clearInterval(timer);
    },
    applyRemoteConnectionState(event) {
      let changed = false;
      const sessions = Object.fromEntries(
        Object.entries(get().sessions).map(([key, session]) => {
          const next = applyRemoteConnectionState(session, event);
          if (next !== session) changed = true;
          return [key, next];
        }),
      );
      if (changed) set({ sessions });
    },
    applyRemoteAccessState(event) {
      const session = get().sessions[event.key];
      if (!session) return;
      const next = applyRemoteAccessState(session, event);
      if (next !== session) set({ sessions: { ...get().sessions, [event.key]: next } });
    },
    activeKey: null,
    pendingTabKey: null,
    pendingInit: null,
    pendingAdopt: null,
    pendingAdoptImport: false,
    tabErrors: {},
    recents: [],
    remoteRecovery: {},
    workspaceChooser: null,
    pendingRemoteConflict: null,
    migrationRoot: null,

    openWorkspaceChooser(intent = {}) {
      set({ workspaceChooser: intent });
    },

    closeWorkspaceChooser() {
      set({ workspaceChooser: null });
    },

    async requestMigration(root) {
      if (!workspace) throw new Error("此環境未提供本機 workspace 功能");
      const probe = await workspace.openProject(root);
      if (probe.status !== "project") {
        throw new Error(`無法準備本機遷移分頁：${root} 不再是本機 Speclink 專案`);
      }
      // 遷移確認前先建立 local session／分頁。如此 import 失敗時仍有原 local
      // 分頁可留在原位，成功時 replaceLocalWorkspaceWithRemote 才有明確取代目標。
      await enterProject(probe.root, probe.name);
      set({ migrationRoot: probe.root, workspaceChooser: null });
    },

    cancelMigration() {
      set({ migrationRoot: null });
    },

    async continueLocalFromConflict() {
      const conflict = get().pendingRemoteConflict;
      if (!conflict) return;
      set({ pendingRemoteConflict: null });
      await enterProject(conflict.path, pathName(conflict.path));
    },

    async useServerFromConflict() {
      const conflict = get().pendingRemoteConflict;
      if (!conflict) return;
      if (!openRemote) throw new Error("此環境未提供 remote workspace 功能");
      if (!migration) throw new Error("此環境未提供本機 workspace 備份功能");
      if (!connectionsAdapter) throw new Error("此環境未提供 remote workspace 功能");

      // marker 的伺服器根與專案代號由 Rust 算（位址規則只有那一份，和連線的 `origin`
      // 同一條），這裡不自己切網址：拿回來的伺服器根逐字比對連線的位址。
      const marker = await connectionsAdapter.markerLocation(conflict.url);
      const available = await connectionsAdapter.list();
      set({ connections: available });
      const connection = available.find(
        (entry) => entry.loggedIn && entry.origin === marker.serverRoot,
      );
      if (!connection) throw new Error(`尚未登入 ${marker.serverRoot}，無法採用 server 內容`);
      const target = conflict.repo ? `${marker.project}/${conflict.repo}` : marker.project;

      // 資料夾轉為 checkout 前先收斂既有工具選集（spec「以 server 為準」＝備份後棄用
      // 本機、完成工具 reconciliation 後開啟）。同步在建立分頁之前完成。
      if (conflict.repo) {
        const inspection = await connectionsAdapter.inspectCheckout(
          conflict.path,
          connection.origin,
          marker.project,
          conflict.repo,
        );
        if (inspection.tools.length > 0) {
          await connectionsAdapter.bindCheckout(
            conflict.path,
            connection.origin,
            marker.project,
            conflict.repo,
            inspection.tools,
          );
        }
      }

      // 先完成只讀 handshake，再改名本機 openspec/；任一步失敗都不建立 remote 分頁。
      const session = await openRemote(connection.id, target, conflict.path);
      await migration.adoptRemote(conflict.path);
      await adoptRemoteSession(session, locatorKey({ kind: "local", root: conflict.path }));
      set({ pendingRemoteConflict: null, boardView: "board" });
    },

    async migrateLocalFromConflict() {
      const conflict = get().pendingRemoteConflict;
      if (!conflict) return;
      await enterProject(conflict.path, pathName(conflict.path));
      set({ pendingRemoteConflict: null, migrationRoot: conflict.path });
    },

    cancelRemoteConflict() {
      set({ pendingRemoteConflict: null });
    },

    // --- 自動更新（desktop-app「桌面自動更新」；design D6） ---
    updater: initialUpdaterState,
    appInfo: null,
    loadAppInfo() {
      if (!fetchAppInfo || get().appInfo) return Promise.resolve();
      appInfoInFlight ??= fetchAppInfo()
        .then((appInfo) => set({ appInfo }))
        .catch(() => {})
        .finally(() => {
          appInfoInFlight = null;
        });
      return appInfoInFlight;
    },
    async checkForUpdates(manual) {
      if (!updaterAdapter) return;
      // 自動檢查關閉：背景檢查（啟動、前景重檢）不發出、節流時間戳不動；手動照常。
      if (!manual && !get().updaterAutoCheck) return;
      const before = get().updater;
      const checking = reduceUpdater(before, { type: "checkStarted", manual });
      if (checking === before) return; // 下載中／待重啟不可重檢
      lastCheckedAt = Date.now();
      set({ updater: checking });
      try {
        const update = await updaterAdapter.check();
        pendingUpdate = update;
        set({
          updater: reduceUpdater(
            get().updater,
            update ? { type: "updateFound", version: update.version } : { type: "noUpdate" },
          ),
        });
        // 背景檢查（啟動或前景重檢）發現新版本：toast 一次，「查看」進設定頁軟體更新卡；手動
        // 檢查的結果在卡內行內呈現、不發；同版本第二次不再發（spec「背景檢查的 toast 只發一次」）。
        if (update && !manual && notifiedVersion !== update.version) {
          notifiedVersion = update.version;
          toast(appT("updater.toast.available").replace("{version}", update.version), {
            id: "updater-available",
            action: { label: appT("updater.toast.view"), onClick: () => get().openSettingsUpdate() },
          });
        }
      } catch {
        // 離線／端點不可達：reducer 決定靜默（自動）或浮出（手動）。
        set({ updater: reduceUpdater(get().updater, { type: "checkFailed" }) });
      }
    },
    async recheckOnFocus(now) {
      // now 供測試注入，未給取現在時刻（design D2）；狀態守門讓待同意的提示與
      // 安裝失敗的錯誤留到使用者處置，不被自動重檢清掉。
      if (!focusRecheckAllowed(get().updater)) return;
      if (!focusRecheckDue(lastCheckedAt, now ?? Date.now())) return;
      await get().checkForUpdates(false);
    },
    async acceptUpdate() {
      const pending = pendingUpdate;
      if (!pending) return;
      set({ updater: reduceUpdater(get().updater, { type: "accepted" }) });
      // 這次同意是否仍有效：使用者取消（回閒置）或重新檢查換掉了待套用項之後，晚到的下載
      // 結果一律不落地——不安裝、不推進狀態、不清掉新的待套用項（desktop-app「取消下載回到閒置」）。
      const stillAccepted = () => pendingUpdate === pending && get().updater.phase === "downloading";
      try {
        await pending.download();
        if (!stillAccepted()) return;
        await pending.install();
        if (!stillAccepted()) return;
        set({ updater: reduceUpdater(get().updater, { type: "downloaded" }) });
      } catch (error) {
        if (!stillAccepted()) return;
        // 簽章驗證失敗等：轉錯誤態、清掉待套用項；既有安裝不受影響。
        pendingUpdate = null;
        set({
          updater: reduceUpdater(get().updater, {
            type: "installFailed",
            message: error instanceof Error ? error.message : String(error),
          }),
        });
      }
    },
    dismissUpdate() {
      set({ updater: reduceUpdater(get().updater, { type: "dismissed" }) });
    },
    async relaunchToUpdate() {
      await updaterAdapter?.relaunch();
    },
    focusUpdater: false,
    openSettingsUpdate() {
      get().setBoardView("settings");
      set({ settingsSection: "updates", focusUpdater: true });
    },
    clearFocusUpdater() {
      set({ focusUpdater: false });
    },
    updaterAutoCheck: readUpdaterAutoCheck(),
    setUpdaterAutoCheck(updaterAutoCheck) {
      set({ updaterAutoCheck });
      try {
        localStorage.setItem(UPDATER_AUTO_CHECK_STORAGE_KEY, String(updaterAutoCheck));
      } catch {
        // 寫不進 app 本機只失去跨啟動記憶，本次執行期照常生效。
      }
    },

    // --- 安裝 CLI 指令（desktop-app「安裝 CLI 指令到 PATH」；design D5） ---
    cliInstall: null,
    async refreshCliInstall() {
      if (!cliInstallAdapter) return;
      try {
        let probe = await cliInstallAdapter.probe();
        let status = statusFromProbe(probe);
        // 啟動自動佈署（spec 修訂：macOS 未安裝／版本不符皆自動、AppImage 版本
        // 不符自我修復）；失敗不阻斷啟動，錯誤浮到卡片。
        let startupError: string | null = null;
        if (needsRedeploy(probe.platform, status) && probe.home && probe.bundledCliPath) {
          const plan = cliDeployPlan(probe.platform, {
            home: probe.home,
            bundledCliPath: probe.bundledCliPath,
          });
          if (plan.action !== "none") {
            try {
              await cliInstallAdapter.deploy(plan);
              probe = await cliInstallAdapter.probe();
              status = statusFromProbe(probe);
            } catch (error) {
              startupError = error instanceof Error ? error.message : String(error);
            }
          }
        }
        // macOS PATH 冪等追加（design D12）：佈署完成而 ~/.local/bin 不在 PATH
        // 且 zprofile 無識別行才寫；最佳努力，失敗不擋。
        if (probe.platform === "macos" && status.kind !== "not-installed" && probe.home) {
          const onPath = isDirOnPath(
            `${probe.home}/.local/bin`,
            probe.pathEnv,
            probe.pathDelimiter,
          );
          const plan = zprofilePlan(onPath, probe.zprofile);
          if (plan.action === "append") {
            try {
              await cliInstallAdapter.appendZprofile(plan.line);
            } catch {
              // 寫 zprofile 失敗：介面仍有 pathHint 供手動加入。
            }
          }
        }
        lastCliProbe = probe;
        const view = cliViewFrom(probe, status);
        set({ cliInstall: startupError ? { ...view, error: startupError } : view });
      } catch {
        // 探測失敗（殼層異常）：不顯示卡——探測是最佳努力，不擋其他設定。
      }
    },
    async installCli() {
      const view = get().cliInstall;
      const probe = lastCliProbe;
      if (!cliInstallAdapter || !view?.canDeploy || view.busy) return;
      if (!probe?.home || !probe.bundledCliPath) return;
      set({ cliInstall: { ...view, busy: true, error: null } });
      try {
        const plan = cliDeployPlan(probe.platform, {
          home: probe.home,
          bundledCliPath: probe.bundledCliPath,
        });
        if (plan.action === "none") return; // canDeploy 平台不會走到；供型別收窄
        await cliInstallAdapter.deploy(plan);
        // 重探測呈現已安裝與 PATH 提示（spec：動作後偵測 PATH）。
        await get().refreshCliInstall();
      } catch (error) {
        const current = get().cliInstall;
        if (current) {
          set({
            cliInstall: {
              ...current,
              busy: false,
              error: error instanceof Error ? error.message : String(error),
            },
          });
        }
      }
    },

    // --- 系統匣樣式（平台決定、不持久化） ---
    trayStyle: detectPlatform() === "linux" ? "native-menu" : "panel",
    trayPanelError: null,
    panelFallback(message) {
      set({ trayStyle: "native-menu", trayPanelError: message });
    },

    // --- server 連線（desktop-connections；決策 5/6/7） ---
    connections: [],
    connectionPhases: {},
    reauthConnectionId: null,
    openConnectionReauth(connectionId) {
      // 經 setBoardView 切頁：連線失效橫幅在主區外、詳情頁開著時仍點得到，詳情頁要一併關閉。
      get().setBoardView("settings");
      set({ settingsSection: "servers", reauthConnectionId: connectionId });
    },
    defaultConnectionId: readDefaultConnectionId(),
    setDefaultConnectionId(defaultConnectionId) {
      set({ defaultConnectionId });
      try {
        if (defaultConnectionId === null) localStorage.removeItem(DEFAULT_CONNECTION_STORAGE_KEY);
        else localStorage.setItem(DEFAULT_CONNECTION_STORAGE_KEY, defaultConnectionId);
      } catch {
        // 寫不進 app 本機只失去跨啟動記憶，本次執行期照常生效。
      }
    },
    async refreshConnections() {
      if (!connectionsAdapter) return false;
      try {
        set({ connections: await connectionsAdapter.list() });
        return true;
      } catch {
        // 清單讀取失敗保留現值——registry 壞檔在 Rust 側已歸零，走到這裡
        // 多半是暫時性環境問題，不清空使用者眼前的清單。
        return false;
      }
    },
    async addConnection(baseUrl, name) {
      if (!connectionsAdapter) return null;
      const entry = await connectionsAdapter.add(baseUrl, name);
      // 規格「新增後清單即時反映」：條目先上清單、再進入登入流程。登入會一直
      // 等到使用者完成或取消，呼叫端拿到 origin 後就地追蹤它的互動狀態。
      await get().refreshConnections();
      void get().loginConnection(entry.origin);
      return entry.origin;
    },
    async loginConnection(origin) {
      if (!connectionsAdapter) return;
      // 重按登入＝重來一次：Rust 端會取消前一輪，這裡讓它晚到的結果作廢。
      const run = nextLoginRun(origin);
      const current = () => loginRuns.get(origin) === run;
      setConnectionPhase(origin, { kind: "busy" });
      try {
        const result = await connectionsAdapter.loginStart(origin, (phase) => {
          if (current()) setConnectionPhase(origin, phase);
        });
        if (!current()) return;
        if (result.status === "loggedIn") {
          await get().refreshConnections();
          await recoverRemoteSessions(origin);
          setConnectionPhase(origin, { kind: "idle" });
        } else if (result.status === "patRequired") {
          setConnectionPhase(origin, { kind: "patInput", error: null });
        } else if (result.status === "denied") {
          setConnectionPhase(origin, {
            kind: "error",
            message: appT(result.method === "browser" ? "servers.browserDenied" : "servers.denied"),
          });
        } else if (result.status === "expired") {
          setConnectionPhase(origin, {
            kind: "error",
            message: appT(result.method === "browser" ? "servers.browserExpired" : "servers.expired"),
          });
        } else {
          setConnectionPhase(origin, { kind: "idle" });
        }
      } catch (e) {
        if (current()) setConnectionPhase(origin, { kind: "error", message: String(e) });
      }
    },
    cancelLogin(origin) {
      // 立即回未登入；Rust 端結束等待、關掉回呼的埠，不留任何 credential。
      nextLoginRun(origin);
      void connectionsAdapter?.loginCancel(origin);
      setConnectionPhase(origin, { kind: "idle" });
    },
    async submitPat(origin, pat) {
      if (!connectionsAdapter) return;
      setConnectionPhase(origin, { kind: "busy" });
      try {
        await connectionsAdapter.patLogin(origin, pat);
        await get().refreshConnections();
        await recoverRemoteSessions(origin);
        setConnectionPhase(origin, { kind: "idle" });
      } catch (e) {
        // 無效 PAT：留在輸入面、就地浮出錯誤。
        setConnectionPhase(origin, { kind: "patInput", error: String(e) });
      }
    },
    async logoutConnection(origin) {
      if (!connectionsAdapter) return;
      setConnectionPhase(origin, { kind: "busy" });
      try {
        const outcome = await connectionsAdapter.logout(origin);
        // Rust 丟掉了這個 origin 的連線狀態，重新登入後不一定有事件：舊狀態一併清掉。
        forgetConnectionStates(get().connections.filter((c) => c.origin === origin).map((c) => c.id));
        setConnectionPhase(
          origin,
          outcome.patNotice
            ? { kind: "notice", message: appT("servers.patNotice") }
            : { kind: "idle" },
        );
        await get().refreshConnections();
      } catch (e) {
        setConnectionPhase(origin, { kind: "error", message: String(e) });
      }
    },
    async removeConnection(id) {
      if (!connectionsAdapter) return;
      const origin = get().connections.find((c) => c.id === id)?.origin;
      if (origin) {
        // 條目要消失了：等待中的登入不得再回填它的狀態（Rust 端同時取消它）。
        nextLoginRun(origin);
        setConnectionPhase(origin, { kind: "busy" });
      }
      try {
        await connectionsAdapter.remove(id);
        forgetConnectionStates([id]);
        if (origin) {
          const phases = { ...get().connectionPhases };
          delete phases[origin];
          set({ connectionPhases: phases });
        }
        await get().refreshConnections();
      } catch (e) {
        if (origin) setConnectionPhase(origin, { kind: "error", message: String(e) });
      }
    },

    async openProjectAt(path, options) {
      if (!workspace) return null;
      try {
        const probe = await workspace.openProject(path);
        if (probe.status === "project") {
          const key = await enterProject(probe.root, probe.name);
          return get().activeKey === key && !get().loadFailed ? key : null;
        } else if (probe.status === "uninitialized") {
          set({ pendingInit: probe.dir });
        } else if (probe.status === "unadopted") {
          // 有規格資料但未啟用（spec「未啟用資料夾經確認後補齊啟用」）：
          // 錨定探測回報的專案根開啟用確認框，確認前零寫入。
          set({ pendingAdopt: probe.root, pendingAdoptImport: probe.needsImport });
        } else if (probe.hasLocalOpenspec) {
          set({
            pendingRemoteConflict: {
              path,
              url: probe.url,
              repo: probe.repo ?? null,
            },
          });
        } else {
          if (!connectionsAdapter) throw new Error("此環境未提供 remote workspace 功能");
          // 伺服器根與專案代號由 Rust 算，這裡不自己切網址（理由同 useServerFromConflict）。
          const marker = await connectionsAdapter.markerLocation(probe.url);
          const available = await connectionsAdapter.list();
          set({ connections: available });
          const connection = available.find(
            (entry) => entry.loggedIn && entry.origin === marker.serverRoot,
          );
          const target = probe.repo ? `${marker.project}/${probe.repo}` : marker.project;
          if (!connection) {
            set({ workspaceChooser: { initialServerUrl: marker.serverRoot } });
          } else if (options?.remoteViaChooser) {
            // speclink 網址入口（desktop-deep-link）：不自動同步技能檔、不自動連線——
            // 預選好連線、scope 與 checkout，交給使用者在選擇器確認。
            set({
              workspaceChooser: {
                initialConnectionId: connection.id,
                initialScope: probe.repo ? { projectKey: marker.project, repoKey: probe.repo } : null,
                initialCheckoutPath: path,
              },
            });
          } else if (probe.repo) {
            // 開啟前先收斂本機 Agent 工具（spec「remote marker 資料夾的探測分流」）：
            // 有既有選集就自動 reconciliation 後才 handshake；缺選集則導回 chooser
            // checkout 步驟由使用者明示選擇，同步成功前不建立 remote session。
            const inspection = await connectionsAdapter.inspectCheckout(
              path,
              connection.origin,
              marker.project,
              probe.repo,
            );
            if (inspection.tools.length === 0) {
              set({
                workspaceChooser: {
                  initialConnectionId: connection.id,
                  initialScope: { projectKey: marker.project, repoKey: probe.repo },
                  initialCheckoutPath: path,
                },
              });
            } else {
              await connectionsAdapter.bindCheckout(
                path,
                connection.origin,
                marker.project,
                probe.repo,
                inspection.tools,
              );
              await get().openRemoteWorkspace(connection.id, target, path, path);
            }
          } else {
            await get().openRemoteWorkspace(connection.id, target, path, path);
          }
        }
      } catch (e) {
        // 開啟失敗（spec：顯示帶所選路徑的單行錯誤並維持原專案）。
        showFailureToast(path, "store.openProjectFailed", e);
      }
      return null;
    },

    async openProjectViaDialog() {
      if (!workspace) return;
      const picked = await workspace.pickFolder();
      if (picked) await get().openProjectAt(picked);
    },

    async openRemoteWorkspace(connectionId, target, checkoutRoot, dropLocalRoot) {
      if (!openRemote) return;
      // handshake fail-closed（決策 6）：失敗原樣上拋、不建分頁不建 session。
      const session = checkoutRoot
        ? await openRemote(connectionId, target, checkoutRoot)
        : await openRemote(connectionId, target);
      await adoptRemoteSession(
        session,
        dropLocalRoot ? locatorKey({ kind: "local", root: dropLocalRoot }) : undefined,
      );
      // 開啟 workspace 的意圖是看板——自伺服器頁切回看板呈現 server 資料。
      set({ boardView: "board", workspaceChooser: null });
    },

    async replaceLocalWorkspaceWithRemote(root, connectionId, target) {
      if (!openRemote) throw new Error("此環境未提供 remote workspace 功能");
      const localKey = locatorKey({ kind: "local", root });
      if (!get().tabs.some((tab) => locatorKey(tab.locator) === localKey)) {
        throw new Error(`找不到待轉換的本機分頁：${root}`);
      }

      // handshake 成功前不改 store；若開啟 remote 失敗，原 local 分頁與 session 保留。
      const session = await openRemote(connectionId, target, root);
      const remoteKey = session.id;
      const replacement = {
        locator: session.locator,
        name: session.descriptor.name,
      };
      const tabs: ProjectTab[] = [];
      for (const tab of get().tabs) {
        const key = locatorKey(tab.locator);
        if (key === localKey) tabs.push(replacement);
        else if (key !== remoteKey) tabs.push(tab);
      }

      const sessions = { ...get().sessions, [remoteKey]: session };
      delete sessions[localKey];
      const live = new Set(tabs.map((tab) => locatorKey(tab.locator)));
      for (const key of Object.keys(sessions)) if (!live.has(key)) delete sessions[key];
      workspaceSnapshots.delete(localKey);
      pruneWorkspaceSnapshots(live);
      const tabErrors = { ...get().tabErrors };
      delete tabErrors[localKey];
      delete tabErrors[remoteKey];
      const recents = recordRecent(replacement, localKey);
      set({
        tabs,
        recents,
        sessions,
        tabErrors,
        activeKey: remoteKey,
        boardView: "board",
        workspaceChooser: null,
        ...workspaceActivationState(remoteKey),
      });
      persistTabs(tabs, remoteKey);
      persistRecents(recents);
      await get().refresh();
    },

    async activateTab(key) {
      if (!workspace) return;
      const tab = get().tabs.find((t) => locatorKey(t.locator) === key);
      if (!tab) return;
      if (tab.locator.kind === "remote") {
        const existing = get().sessions[key];
        if (existing) {
          bumpRemoteOpenGeneration(key);
          const tabErrors = { ...get().tabErrors };
          delete tabErrors[key];
          const remoteRecovery = { ...get().remoteRecovery };
          delete remoteRecovery[key];
          const recents = recordRecent({ locator: tab.locator, name: tab.name });
          set({
            activeKey: key,
            tabErrors,
            remoteRecovery,
            recents,
            ...workspaceActivationState(key),
          });
          persistTabs(get().tabs, key);
          persistRecents(recents);
          await get().refresh();
        } else {
          await reconnectRemoteTab(key, true);
        }
        return;
      }
      // 探測擋在翻頁前（可達秒級）：標出切換中，畫面留在原 workspace 且照常可互動。
      // 切換中只涵蓋探測本身——翻頁後的整批載入由清單 skeleton 承擔，兩者並存會讓
      // 已切換完成的分頁持續掛「正在切換」。
      set({ pendingTabKey: key });
      let probe: ProjectProbe | null = null;
      let coexistsAtRoot = false;
      try {
        probe = await workspace.openProject(tab.locator.root);
        // 並存時探測不帶根：沿用背景檢查的根比對，子目錄或巢狀專案的分頁不得開出上層的內容。
        // 這一步也算探測，要在清掉切換中標記之前跑完。
        if (probe.status === "remoteBinding" && probe.hasLocalOpenspec) {
          coexistsAtRoot = await workspace.projectStats(tab.locator.root).then(
            () => true,
            () => false,
          );
        }
      } catch (e) {
        set({ tabErrors: { ...get().tabErrors, [key]: String(e) } });
      } finally {
        // 後發切換覆寫先發時，先發的收尾不得清掉後發的標記。
        if (get().pendingTabKey === key) set({ pendingTabKey: null });
      }
      if (!probe) return;
      try {
        if (probe.status === "project") {
          await enterProject(probe.root, probe.name);
        } else if (coexistsAtRoot) {
          // 本機分頁存在即視為選了本機（含資料夾在分頁建立後才加上 remote 區段的情況）：
          // 並存照樣以本機開啟，不再跳三出口對話框（continue-local-tab-reactivation 決策一）。
          await enterProject(tab.locator.root, tab.name);
        } else {
          // openspec/ 已刪但目錄還在：分頁轉錯誤態，不開初始化對話框。
          set({ tabErrors: { ...get().tabErrors, [key]: appT("store.tabInvalid") } });
        }
      } catch (e) {
        set({ tabErrors: { ...get().tabErrors, [key]: String(e) } });
      }
    },

    async retryRemoteWorkspace(key) {
      await reconnectRemoteTab(key, false);
    },

    showRemoteWorkspaceRecovery(key) {
      const tab = get().tabs.find((candidate) => locatorKey(candidate.locator) === key);
      if (tab?.locator.kind !== "remote" || !get().remoteRecovery[key]) return;
      set({
        activeKey: key,
        boardView: "board",
        ...workspaceActivationState(key),
      });
      persistTabs(get().tabs, key);
    },

    forgetRecent(key) {
      const recents = removeRecent(get().recents, key);
      set({ recents });
      persistRecents(recents);
    },

    revealProject: (key) => runOnProjectDir(key, "reveal"),
    openProjectInTerminal: (key) => runOnProjectDir(key, "openTerminal"),
    openProjectInEditor: (key) => runOnProjectDir(key, "openEditor"),
    copyProjectPath: (key) => runOnProjectDir(key, "copyText"),
    async locateDocument(doc) {
      const dir = localDirOf(get().activeKey);
      if (!fsActionsAdapter || dir === null) return null;
      try {
        return await fsActionsAdapter.locate(dir, doc);
      } catch {
        return null;
      }
    },
    openDocumentDefault: (location) =>
      runOnDocument(location.relative, async () => fsActionsAdapter?.openDefault(location.path)),
    revealDocument: (location) =>
      runOnDocument(location.relative, async () => fsActionsAdapter?.reveal(location.path)),
    copyDocumentPath: (location) =>
      runOnDocument(location.relative, async () => fsActionsAdapter?.copyText(location.path)),
    copyDocumentContent: (text) =>
      runOnDocument(appT("detail.copyContent"), async () => fsActionsAdapter?.copyText(text)),
    async revealProjectPath(relative) {
      const dir = localDirOf(get().activeKey);
      if (!fsActionsAdapter || dir === null) return;
      // 相對路徑為正斜線；Windows 的 reveal 接受混合分隔符（Rust std::path 吸收）。
      await runOnDocument(relative, async () => fsActionsAdapter.reveal(`${dir}/${relative}`));
    },

    closeTab(key) {
      bumpRemoteOpenGeneration(key);
      const tabs = removeTab(get().tabs, key);
      const sessions = { ...get().sessions };
      delete sessions[key];
      const tabErrors = { ...get().tabErrors };
      delete tabErrors[key];
      const remoteRecovery = { ...get().remoteRecovery };
      delete remoteRecovery[key];
      const wasActive = get().activeKey === key;
      const activeKey = wasActive ? null : get().activeKey;
      workspaceSnapshots.delete(key);
      latestRefreshGeneration.delete(key);
      set({
        tabs,
        sessions,
        tabErrors,
        remoteRecovery,
        activeKey,
        ...(wasActive
          ? {
              ...emptyWorkspaceSnapshot(),
              ...resetWorkspaceTransientState(),
              // 關掉的分頁若還有在途載入，它會自行 settle；此刻的載入中看新的
              // activeKey（零分頁即 null）——不是清誰的旗標，是重算導出值。
              loadingActive: loadingActiveFor(activeKey),
            }
          : {}),
      });
      persistTabs(tabs, activeKey);
      // 關掉 active 分頁：切到最近的剩餘分頁（走完整開啟語意）；零分頁則空狀態。
      if (wasActive) {
        const next = tabs.at(-1);
        if (next) void get().activateTab(locatorKey(next.locator));
      }
    },

    async confirmInit(tools) {
      const dir = get().pendingInit;
      set({ pendingInit: null });
      if (!dir || !workspace) return;
      try {
        const probe = await workspace.initProject(dir, tools);
        if (probe.status === "project") await enterProject(probe.root, probe.name);
      } catch (e) {
        // 初始化失敗：顯示帶所選目錄的單行錯誤、不切換 root（spec）。
        showFailureToast(dir, "store.initFailed", e);
      }
    },

    cancelInit() {
      set({ pendingInit: null });
    },

    async confirmAdopt(tools) {
      const root = get().pendingAdopt;
      set({ pendingAdopt: null });
      if (!root || !workspace) return;
      try {
        const probe = await workspace.adoptProject(root, tools);
        if (probe.status === "project") await enterProject(probe.root, probe.name);
      } catch (e) {
        // 啟用失敗：顯示帶專案根的單行錯誤、不切換 root（spec）。
        showFailureToast(root, "store.adoptFailed", e);
      }
    },

    cancelAdopt() {
      set({ pendingAdopt: null });
    },

    async cycleTab() {
      const { tabs, activeKey } = get();
      if (tabs.length < 2) return;
      const idx = tabs.findIndex((t) => locatorKey(t.locator) === activeKey);
      const next = tabs[(idx + 1) % tabs.length];
      await get().activateTab(locatorKey(next.locator));
    },

    async gotoTab(n) {
      const target = get().tabs[n - 1];
      if (!target || locatorKey(target.locator) === get().activeKey) return;
      await get().activateTab(locatorKey(target.locator));
    },

    assetPrompts: {},
    assetUpdateError: null,
    assetUpdating: false,
    assetMigrated: null,

    async refreshAssetPrompt() {
      const key = get().activeKey;
      const subject = activeAssetSubject();
      set({ assetUpdateError: null });
      // 沒有 checkout 的 remote 分頁無受管技能檔可查；無 adapter 時 UI 不啟用。
      if (!workspace || !subject || !key) return;
      await probeAssetPromptFor(workspace, key, subject);
    },

    async applyAssetUpdate() {
      const key = get().activeKey;
      const subject = activeAssetSubject();
      if (!workspace || !subject || !key || get().assetUpdating) return;
      set({ assetUpdating: true, assetUpdateError: null });
      // 確認框寫的遷移內容是承諾（例如「資料夾不動」）：按下前狀態變了就改顯示最新內容。
      const shown = get().assetPrompts[key]?.migration.state ?? "none";
      let fresh: AssetPromptState | null;
      try {
        fresh = await promptAt(workspace, subject);
      } catch (error) {
        set({ assetUpdateError: String(error), assetUpdating: false });
        return;
      }
      if ((fresh?.migration.state ?? "none") !== shown) {
        set({ assetPrompts: { ...get().assetPrompts, [key]: fresh }, assetUpdating: false });
        return;
      }
      let result: AssetUpdateResult;
      try {
        result =
          subject.kind === "remote"
            ? await workspace.updateRemoteAssets(subject.checkout)
            : await workspace.updateAssets(subject.root);
      } catch (error) {
        // 失敗留在原位可重試——update() 冪等，重試即收斂（決策 5）。
        set({ assetUpdateError: String(error), assetUpdating: false });
        // 更新期間監看已暫停（Windows 上監看會擋住資料夾改名）。
        await get().rearmWatch();
        return;
      }
      const { migrated } = result;
      set({
        assetUpdating: false,
        assetMigrated: migrated.movedFolder || migrated.renamed > 0 ? { ...migrated, key } : null,
      });
      // 資料夾改名後監看依新的規格資料夾重新解析；重掛不發事件，資料改從 speclink/ 讀要整批重載。
      await get().rearmWatch();
      if (migrated.movedFolder && get().activeKey === key) await get().refresh();
      // 重探套用的那個分頁：使用者途中切走，它的提示與琥珀點仍要收合。
      await probeAssetPromptFor(workspace, key, subject);
    },

    closeAssetMigrated() {
      set({ assetMigrated: null });
    },

    dismissAssetPrompt() {
      const key = get().activeKey;
      const subject = activeAssetSubject();
      const prompt = selectAssetPrompt(get());
      if (!key || !subject || !prompt) return;
      writeAssetSkip(subject.skipKey, prompt.version);
      set({ assetPrompts: { ...get().assetPrompts, [key]: null }, assetUpdateError: null });
    },

    async restoreTabs() {
      if (!workspace) return;
      const persisted = readPersistedTabs();
      const tabs: ProjectTab[] = persisted.tabs.map((t) => ({ ...t }));
      // 最近開啟（design D5）：鍵缺席即升級後首次啟動，以分頁反序（最後開啟在最前）
      // 補種一次；鍵已存在（含空清單與壞資料歸零）照用、不補種。
      const storedRecents = readPersistedRecents();
      const recents =
        storedRecents ?? [...tabs].reverse().map(({ locator, name }) => ({ locator, name }));
      if (storedRecents === null) persistRecents(recents);
      set({ tabs, recents });
      // 遠端分頁所屬的 connection 先各檢查一次（不等待）：沒點過的分頁也能呈現離線。
      void get().checkRemoteConnections();
      // 首啟活躍專案由持久化 activeKey 決定（決策 4/6）。
      const activeTab = persisted.activeKey
        ? tabs.find((t) => locatorKey(t.locator) === persisted.activeKey)
        : undefined;
      if (activeTab) {
        // 切回上次活躍專案（完整開啟語意；失效即轉錯誤態、維持空狀態）。
        await get().activateTab(locatorKey(activeTab.locator));
      } else if (tabs.length === 0) {
        // 首啟無持久化分頁：啟動目錄（cwd 探索）若是專案即自動記入。
        try {
          const dir = await workspace.startupDir();
          const probe = await workspace.openProject(dir);
          if (probe.status === "project") await enterProject(probe.root, probe.name);
        } catch {
          // 非專案目錄啟動：維持零分頁空狀態。
        }
      }
      // 背景 local 分頁啟動時各探測一次路徑有效性；失效轉錯誤態（design D11）。
      // 不等它們完成：restoreTabs 是 speclink 網址的就緒訊號，卡住的背景分頁不得拖住它。
      const active = get().activeKey;
      void Promise.all(
        get()
          .tabs.filter((t) => locatorKey(t.locator) !== active)
          .map(async (t) => {
            const key = locatorKey(t.locator);
            if (t.locator.kind !== "local") return;
            try {
              await workspace.projectStats(t.locator.root);
            } catch (e) {
              set({ tabErrors: { ...get().tabErrors, [key]: String(e) } });
            }
          }),
      );
    },
    };
  });
  if (workspace) {
    // 清單在很多地方會變，在這裡一起把副本寫給 Speclink Herd。一次寫一份，晚到的舊清單才不會蓋掉新的。
    let writing = Promise.resolve();
    store.subscribe(({ recents }, before) => {
      if (recents === before.recents) return;
      writing = writing
        .then(() => workspace.saveRecentProjects(recentFolders(recents)))
        .catch((e) => console.error("recent projects copy failed", e));
    });
  }
  return store;
}
