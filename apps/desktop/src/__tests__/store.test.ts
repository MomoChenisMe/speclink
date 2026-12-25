import { afterEach, beforeEach, describe, it, expect, vi } from "vitest";
import type {
  ChangeItem,
  ChangeListPayload,
  ManualIndex,
  SearchHit,
  SpeclinkDataSource,
  StatusReport,
  UnpromotedCutItem,
} from "@speclink/ui";

import { createAppStore, openTicketStation, selectAssetMigrated, selectAssetPrompt, type AppState } from "../store";
import { assetPrompt } from "../assetPrompt";
import type { ConnectionsAdapter, LoginPhase, LoginResult } from "../adapter/connections";
import type { FsActionsAdapter } from "../adapter/fsActions";
import { APP_MESSAGES } from "../i18n/messages";
import { persistRecents, readPersistedRecents } from "../recents";
import fsActionsRs from "../../core/src/fs_actions.rs?raw";
import type { WorkspaceAdapter } from "../adapter/workspace";
import { LOCAL_CAPABILITIES, type WorkspaceSession } from "../session";
import { REMOTE_CHECKOUT, REMOTE_STALE_PROBE, STALE_PROBE } from "./helpers/assetFixtures";
import { changeList } from "./helpers/changeList";
import { fakeConnectionsAdapter, fakeMarkerLocation } from "./helpers/adapterFakes";

// sonner 雙面 mock：toast() 本體（背景檢查發現新版本的提示）與 toast.error（失敗路徑）。
const { toastError, toastFn } = vi.hoisted(() => ({ toastError: vi.fn(), toastFn: vi.fn() }));
vi.mock("sonner", () => ({ toast: Object.assign(toastFn, { error: toastError }) }));

const STATUS: StatusReport = {
  changeName: "x",
  schemaName: "spec-driven",
  isComplete: false,
  applyRequires: ["tasks"],
  artifacts: [],
};

/** 兩站工單並存的 change——封存守門要連過兩站的測試共用這筆。 */
const BOTH_TICKETS_CHANGE = {
  name: "desktop-shell-and-browser",
  status: "in-progress",
  totalTasks: 26,
  completedTasks: 26,
  reviewStatus: "inReview" as const,
  verifyStatus: "inVerify" as const,
};

function fakeDataSource(over: Partial<SpeclinkDataSource> = {}): SpeclinkDataSource {
  return {
    listChanges: vi.fn().mockResolvedValue(changeList([
      { name: "desktop-shell-and-browser", status: "in-progress", totalTasks: 26, completedTasks: 24 },
    ])),
    listSpecs: vi.fn().mockResolvedValue([{ id: "desktop-app" }]),
    listArchived: vi.fn().mockResolvedValue([{ datedName: "2026-07-04-x", date: "2026-07-04", name: "x" }]),
    status: vi.fn().mockResolvedValue(STATUS),
    changeMeta: vi.fn().mockResolvedValue(null),
    deleteChange: vi.fn().mockResolvedValue(undefined),
    setTaskDone: vi.fn().mockResolvedValue(undefined),
    moveTask: vi.fn().mockResolvedValue(undefined),
    getDocument: vi.fn().mockResolvedValue("## Why\nhello"),
    getSpecDocument: vi.fn().mockResolvedValue("# spec"),
    searchWorkspace: vi.fn().mockResolvedValue([]),
    changeCapabilities: vi.fn().mockResolvedValue(["desktop-app"]),
    runVerb: vi.fn().mockResolvedValue({ valid: true }),
    getArchivedDocument: vi.fn().mockResolvedValue(null),
    archivedCapabilities: vi.fn().mockResolvedValue([]),
    listDiscussions: vi.fn().mockResolvedValue({ active: [], archived: [] }),
    getDiscussionDocument: vi.fn().mockResolvedValue(null),
    promoteDiscussion: vi.fn().mockResolvedValue({ change: "promoted-change" }),
    archiveDiscussion: vi.fn().mockResolvedValue(undefined),
    reorderCard: vi.fn().mockResolvedValue(undefined),
    setDepends: vi.fn().mockResolvedValue(undefined),
    listManualPages: vi
      .fn()
      .mockResolvedValue({ present: false, reason: null, pages: [], uncoveredNew: [], malformed: [] }),
    getManualPage: vi.fn().mockResolvedValue(null),
    ...over,
  };
}

/** 帶一則 active 討論 topic-a 的資料源（討論抽屜相關測試共用）。 */
function withTopicA(over: Partial<SpeclinkDataSource> = {}): SpeclinkDataSource {
  return fakeDataSource({
    listDiscussions: vi.fn().mockResolvedValue({
      active: [
        { slug: "topic-a", topic: "t", status: "open", rounds: 1, created: "2026-07-17", promotedTo: [] },
      ],
      archived: [],
    }),
    ...over,
  });
}

/** 假 session（workspace-session 決策 6）：資料載入一律經活躍 session 的 dataSource。 */
function fakeSession(ds: SpeclinkDataSource, root = "A", name = "a"): WorkspaceSession {
  return {
    id: `local:${root}`,
    locator: { kind: "local", root },
    descriptor: { name },
    dataSource: ds,
    settings: {
      kind: "local",
      policyWrite: true,
      readSettings: vi.fn(),
      writeAppTools: vi.fn(),
      writeWorkflowConfig: vi.fn(),
      writeWorkflowContext: vi.fn(),
      writeWorkflowRules: vi.fn(),
    },
    events: { subscribe: () => () => {} },
    capabilities: LOCAL_CAPABILITIES,
  };
}

/** 以活躍 session 預置 store（注入 session 工廠、無 workspace 探測面）。 */
function storeWith(ds: SpeclinkDataSource) {
  const store = trackedAppStore({ createSession: (root, name) => fakeSession(ds, root, name) });
  const session = fakeSession(ds);
  store.setState({ sessions: { [session.id]: session }, activeKey: session.id });
  return store;
}

function remoteSession(ds: SpeclinkDataSource, repoId: string): WorkspaceSession {
  const locator = { kind: "remote" as const, connectionId: "c1", projectId: "demo", repoId };
  return {
    id: `remote:c1/demo/${repoId}`,
    locator,
    descriptor: { name: `Demo/${repoId}` },
    dataSource: ds,
    settings: {
      kind: "remote",
      policyWrite: true,
      readSettings: vi.fn(),
      writeAppTools: vi.fn(),
      writeWorkflowConfig: vi.fn(),
      writeWorkflowContext: vi.fn(),
      writeWorkflowRules: vi.fn(),
    },
    events: { subscribe: () => () => {} },
    capabilities: LOCAL_CAPABILITIES,
  };
}

function storeWithRemoteSessions(a: WorkspaceSession, b: WorkspaceSession) {
  const store = trackedAppStore({
    createSession: () => {
      throw new Error("remote session 測試不得建立 local session");
    },
    workspace: {} as WorkspaceAdapter,
  });
  store.setState({
    tabs: [
      { locator: a.locator, name: a.descriptor.name },
      { locator: b.locator, name: b.descriptor.name },
    ],
    sessions: { [a.id]: a, [b.id]: b },
    activeKey: a.id,
  });
  return store;
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

beforeEach(() => {
  toastError.mockClear();
  toastFn.mockClear();
  localStorage.clear();
});

// 追蹤本檔建立的每個 store，測後統一清掉搜尋去抖計時器：測試結束後才開火的
// 200ms 計時器會打在已拆除的 mock 上（searchWorkspace 回 undefined），成為整包
// 測試的 unhandled error flake——535 全過仍紅整個 run。
const trackedStores: ReturnType<typeof createAppStore>[] = [];
function trackedAppStore(...args: Parameters<typeof createAppStore>) {
  const store = createAppStore(...args);
  trackedStores.push(store);
  return store;
}
afterEach(() => {
  for (const store of trackedStores.splice(0)) store.getState().disposeSearch();
});

describe("app store (Zustand)", () => {
  it("refresh loads changes, specs and archived", async () => {
    const store = storeWith(fakeDataSource());
    await store.getState().refresh();
    expect(store.getState().changes).toHaveLength(1);
    expect(store.getState().specs).toHaveLength(1);
    expect(store.getState().archived).toHaveLength(1);
    expect(store.getState().loaded).toBe(true);
  });

  it("refresh increments the refreshGen generation (initial 0)", async () => {
    // 刷新世代：內容元件據此重載已載入的文件（design D1）。
    const store = storeWith(fakeDataSource());
    expect(store.getState().refreshGen).toBe(0);
    await store.getState().refresh();
    expect(store.getState().refreshGen).toBe(1);
    await store.getState().refresh();
    expect(store.getState().refreshGen).toBe(2);
  });

  it("switches back to each remote session's own last-success snapshot when refresh fails", async () => {
    const aChanges = vi
      .fn()
      .mockResolvedValue(changeList([{ name: "a-change", status: "in-progress", totalTasks: 1, completedTasks: 0 }]));
    const bChanges = vi
      .fn()
      .mockResolvedValue(changeList([{ name: "b-change", status: "in-progress", totalTasks: 1, completedTasks: 0 }]));
    const a = remoteSession(fakeDataSource({ listChanges: aChanges }), "alpha");
    const b = remoteSession(fakeDataSource({ listChanges: bChanges }), "beta");
    const store = storeWithRemoteSessions(a, b);

    await store.getState().refresh();
    await store.getState().activateTab(b.id);
    expect(store.getState().changes.map((change) => change.name)).toEqual(["b-change"]);

    aChanges.mockRejectedValue(new Error("alpha offline"));
    bChanges.mockRejectedValue(new Error("beta offline"));
    await store.getState().activateTab(a.id);
    const afterReturningToA = store.getState().changes.map((change) => change.name);
    await store.getState().activateTab(b.id);
    const afterReturningToB = store.getState().changes.map((change) => change.name);

    expect([afterReturningToA, afterReturningToB]).toEqual([["a-change"], ["b-change"]]);
    const persisted = JSON.parse(localStorage.getItem("speclink.projectTabs") ?? "{}");
    expect(Object.keys(persisted).sort()).toEqual(["activeKey", "tabs", "version"]);
    expect(JSON.stringify(persisted)).not.toContain("a-change");
    expect(JSON.stringify(persisted)).not.toContain("b-change");
  });

  it("clears the previous workspace when a never-loaded needs-reauth session cannot refresh", async () => {
    const a = remoteSession(
      fakeDataSource({
        listChanges: vi
          .fn()
          .mockResolvedValue(changeList([{ name: "a-change", status: "in-progress", totalTasks: 1, completedTasks: 0 }])),
        listSpecs: vi.fn().mockResolvedValue([{ id: "a-spec" }]),
      }),
      "alpha",
    );
    const b = remoteSession(
      fakeDataSource({ listChanges: vi.fn().mockRejectedValue(new Error("login required")) }),
      "beta",
    );
    b.connectionState = {
      connectionId: "c1",
      state: "needs-reauth",
      message: "請重新登入",
    };
    const store = storeWithRemoteSessions(a, b);
    await store.getState().refresh();

    await store.getState().activateTab(b.id);

    const state = store.getState();
    expect(state.activeKey).toBe(b.id);
    expect(state.changes).toEqual([]);
    expect(state.specs).toEqual([]);
    expect(state.archived).toEqual([]);
    expect(state.discussions).toEqual({ active: [], archived: [] });
    expect(state.loaded).toBe(false);
  });

  it("clears a closed active session's content instead of retaining its runtime snapshot", async () => {
    const a = remoteSession(
      fakeDataSource({
        listChanges: vi
          .fn()
          .mockResolvedValue(changeList([{ name: "a-change", status: "in-progress", totalTasks: 1, completedTasks: 0 }])),
      }),
      "alpha",
    );
    const store = trackedAppStore({
      createSession: () => {
        throw new Error("remote session 測試不得建立 local session");
      },
      workspace: {} as WorkspaceAdapter,
    });
    store.setState({
      tabs: [{ locator: a.locator, name: a.descriptor.name }],
      sessions: { [a.id]: a },
      activeKey: a.id,
    });
    await store.getState().refresh();

    store.getState().closeTab(a.id);

    expect(store.getState().activeKey).toBeNull();
    expect(store.getState().changes).toEqual([]);
    expect(store.getState().loaded).toBe(false);
  });

  it("does not let a late refresh from workspace A overwrite active workspace B", async () => {
    const pendingA = deferred<ChangeListPayload>();
    const a = remoteSession(
      fakeDataSource({ listChanges: vi.fn(() => pendingA.promise) }),
      "alpha",
    );
    const b = remoteSession(
      fakeDataSource({
        listChanges: vi
          .fn()
          .mockResolvedValue(changeList([{ name: "b-change", status: "in-progress", totalTasks: 1, completedTasks: 0 }])),
      }),
      "beta",
    );
    const store = storeWithRemoteSessions(a, b);

    const aRefresh = store.getState().refresh();
    await store.getState().activateTab(b.id);
    expect(store.getState().changes.map((change) => change.name)).toEqual(["b-change"]);

    pendingA.resolve(changeList([
      { name: "a-late", status: "in-progress", totalTasks: 1, completedTasks: 0 },
    ]));
    await aRefresh;

    expect(store.getState().activeKey).toBe(b.id);
    expect(store.getState().changes.map((change) => change.name)).toEqual(["b-change"]);
  });

  it("keeps the latest refresh result when an older request for the same session finishes last", async () => {
    const older = deferred<ChangeListPayload>();
    const latest = deferred<ChangeListPayload>();
    const listChanges = vi
      .fn()
      .mockImplementationOnce(() => older.promise)
      .mockImplementationOnce(() => latest.promise);
    const b = remoteSession(fakeDataSource({ listChanges }), "beta");
    const other = remoteSession(fakeDataSource(), "other");
    const store = storeWithRemoteSessions(b, other);

    const olderRefresh = store.getState().refresh();
    const latestRefresh = store.getState().refresh();
    latest.resolve(changeList([
      { name: "newer", status: "in-progress", totalTasks: 1, completedTasks: 0 },
    ]));
    await latestRefresh;
    older.resolve(changeList([
      { name: "older", status: "in-progress", totalTasks: 1, completedTasks: 0 },
    ]));
    await olderRefresh;

    expect(store.getState().changes.map((change) => change.name)).toEqual(["newer"]);
  });

  it("invalidates workspace A search and detail state when switching to needs-reauth B", async () => {
    vi.useFakeTimers();
    const pendingSearch = deferred<SearchHit[]>();
    const a = remoteSession(
      fakeDataSource({
        listChanges: vi
          .fn()
          .mockResolvedValue(changeList([{ name: "a-change", status: "in-progress", totalTasks: 1, completedTasks: 0 }])),
        searchWorkspace: vi.fn(() => pendingSearch.promise),
      }),
      "alpha",
    );
    const b = remoteSession(
      fakeDataSource({ listChanges: vi.fn().mockRejectedValue(new Error("login required")) }),
      "beta",
    );
    b.connectionState = {
      connectionId: "c1",
      state: "needs-reauth",
      message: "請重新登入",
    };
    const store = storeWithRemoteSessions(a, b);

    try {
      await store.getState().refresh();
      store.getState().openDetail("a-change");
      store.setState({
        detailSpec: "a-spec",
        pendingArchive: "a-change",
        pendingDelete: "a-change",
        pendingArchiveDiscussion: "a-topic",
      });
      store.getState().setBoardQuery("a");
      await vi.advanceTimersByTimeAsync(200);

      await store.getState().activateTab(b.id);

      expect(store.getState()).toMatchObject({
        activeKey: b.id,
        searchHits: [],
        detailChange: null,
        detailDiscussion: null,
        detailSpec: null,
        detailArchived: null,
        pendingArchive: null,
        pendingDelete: null,
        pendingArchiveDiscussion: null,
        detailVerb: null,
      });

      pendingSearch.resolve([
        { kind: "change", id: "a-change", artifact: "design.md", snippet: "A only" },
      ]);
      await Promise.resolve();
      await Promise.resolve();
      expect(store.getState().searchHits).toEqual([]);
      expect(store.getState().boardQuery).toBe("a");
    } finally {
      store.getState().disposeSearch();
      vi.useRealTimers();
    }
  });

  it("setView, setQuery and toggleExpand update UI state", () => {
    const store = storeWith(fakeDataSource());
    store.getState().setView("archived");
    store.getState().setQuery("desk");
    store.getState().toggleExpand("a");
    expect(store.getState().view).toBe("archived");
    expect(store.getState().query).toBe("desk");
    expect(store.getState().expandedName).toBe("a");
    // 再次 toggle 同一名稱收合
    store.getState().toggleExpand("a");
    expect(store.getState().expandedName).toBeNull();
  });

  it("boardView can switch to the specs page and keeps the specs list state", async () => {
    // spec「規格頁提供清單、搜尋與展開檢視」：主視圖新增 specs 態
    // （與看板、已封存、設定並列），切換不動已載入的 specs 清單。
    const store = storeWith(fakeDataSource());
    await store.getState().refresh();
    store.getState().setBoardView("specs");
    expect(store.getState().boardView).toBe("specs");
    expect(store.getState().specs).toHaveLength(1);
    store.getState().setBoardView("board");
    expect(store.getState().boardView).toBe("board");
  });

  it("boardQuery starts empty and setBoardQuery updates it", () => {
    // 看板搜尋字串：純 UI 狀態、不入任何 persist 機制（spec「不跨啟動保留」）。
    const store = storeWith(fakeDataSource());
    expect(store.getState().boardQuery).toBe("");
    store.getState().setBoardQuery("desk");
    expect(store.getState().boardQuery).toBe("desk");
  });

  it("boardQuery triggers the debounced full-text search (latest wins); clearing resets hits", async () => {
    // design D6：200ms 去抖、latest-wins；空 query 清命中並取消在途。
    vi.useFakeTimers();
    const hits = [{ kind: "change", id: "demo", artifact: "design.md", snippet: "…x…" }];
    const ds = fakeDataSource({ searchWorkspace: vi.fn().mockResolvedValue(hits) });
    const store = storeWith(ds);
    store.getState().setBoardQuery("d");
    store.getState().setBoardQuery("di");
    expect(ds.searchWorkspace).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(200);
    expect(ds.searchWorkspace).toHaveBeenCalledTimes(1);
    expect(ds.searchWorkspace).toHaveBeenCalledWith("di");
    expect(store.getState().searchHits).toEqual(hits);
    store.getState().setBoardQuery("");
    expect(store.getState().searchHits).toEqual([]);
    await vi.advanceTimersByTimeAsync(300);
    expect(ds.searchWorkspace).toHaveBeenCalledTimes(1);
    vi.useRealTimers();
  });

  it("full-text search failure falls back to field matching silently", async () => {
    // spec「全文查詢失敗靜默退回欄位比對」：不彈錯、不阻斷輸入。
    vi.useFakeTimers();
    const ds = fakeDataSource({ searchWorkspace: vi.fn().mockRejectedValue(new Error("ipc down")) });
    const store = storeWith(ds);
    store.getState().setBoardQuery("x");
    await vi.advanceTimersByTimeAsync(200);
    expect(store.getState().searchHits).toEqual([]);
    expect(toastError).not.toHaveBeenCalled();
    vi.useRealTimers();
  });

  it("disposeSearch cancels the pending debounced search（卸載後在途去抖不觸發）", async () => {
    // 生命週期清理：元件卸載時取消漏出的去抖 timer 並作廢在途回填，
    // 杜絕搜尋在擁有它的 store 卸載後才開火所致的未處理例外。
    vi.useFakeTimers();
    const ds = fakeDataSource({ searchWorkspace: vi.fn().mockResolvedValue([]) });
    const store = storeWith(ds);
    store.getState().setBoardQuery("di");
    store.getState().disposeSearch();
    await vi.advanceTimersByTimeAsync(300);
    expect(ds.searchWorkspace).not.toHaveBeenCalled();
    vi.useRealTimers();
  });

  it("boardQuery and the archived-page query are independent", () => {
    // spec「搜尋字串…與已封存頁獨立」：各自設值互不覆蓋。
    const store = storeWith(fakeDataSource());
    store.getState().setBoardQuery("kanban");
    store.getState().setQuery("archived");
    expect(store.getState().boardQuery).toBe("kanban");
    expect(store.getState().query).toBe("archived");
    store.getState().setQuery("other");
    expect(store.getState().boardQuery).toBe("kanban");
  });

  it("archive confirm flow: request sets pending, confirm runs archive and clears", async () => {
    const ds = fakeDataSource();
    const store = storeWith(ds);
    store.getState().requestArchive("desktop-shell-and-browser");
    expect(store.getState().pendingArchive).toBe("desktop-shell-and-browser");
    await store.getState().confirmArchive();
    expect(store.getState().pendingArchive).toBeNull();
    expect(ds.runVerb).toHaveBeenCalledWith("archive", "desktop-shell-and-browser");
  });

  it("cancelArchive clears pending without running", () => {
    const ds = fakeDataSource();
    const store = storeWith(ds);
    store.getState().requestArchive("x");
    store.getState().cancelArchive();
    expect(store.getState().pendingArchive).toBeNull();
    expect(ds.runVerb).not.toHaveBeenCalled();
  });

  it("刪除、封存變更與封存討論成功時皆不發出 toast", async () => {
    const ds = fakeDataSource({
      runVerb: vi.fn().mockResolvedValue({ datedName: "2026-07-17-desktop-shell-and-browser" }),
    });
    const store = storeWith(ds);

    store.getState().requestDelete("desktop-shell-and-browser");
    await store.getState().confirmDelete();
    await store.getState().runVerb("archive", "desktop-shell-and-browser");
    store.getState().requestArchiveDiscussion("desktop-feedback-surface");
    await store.getState().confirmArchiveDiscussion();

    expect(toastError).not.toHaveBeenCalled();
  });

  it("四條 store 失敗路徑皆發出含主詞、core 錯誤與相同固定 id 的 error toast", async () => {
    const ds = fakeDataSource({
      deleteChange: vi.fn().mockRejectedValue(new Error("delete locked")),
      runVerb: vi.fn().mockRejectedValue(new Error("archive blocked")),
      archiveDiscussion: vi.fn().mockRejectedValue(new Error("discussion locked")),
      reorderCard: vi.fn().mockRejectedValue(new Error("order locked")),
    });
    const store = storeWith(ds);

    store.getState().requestDelete("delete-me");
    await store.getState().confirmDelete();
    await store.getState().runVerb("archive", "archive-me");
    store.getState().requestArchiveDiscussion("discussion-me");
    await store.getState().confirmArchiveDiscussion();
    await store.getState().reorderCard("change", "reorder-me", null, "next-change");

    expect(toastError).toHaveBeenCalledTimes(4);
    const expected = [
      ["delete-me", "delete locked"],
      ["archive-me", "archive blocked"],
      ["discussion-me", "discussion locked"],
      ["reorder-me", "order locked"],
    ];
    for (const [index, [subject, coreError]] of expected.entries()) {
      const [message, options] = toastError.mock.calls[index] as [string, { id?: string }];
      expect(message).toContain(subject);
      expect(message).toContain(coreError);
      expect(options.id).toEqual(expect.any(String));
    }
    expect(new Set(toastError.mock.calls.map((call) => call[1]?.id)).size).toBe(1);
    expect(ds.listChanges).toHaveBeenCalled();
  });

  it("refresh：清單與頂層 planError 來自同一次 listChanges；無成環時 planError 為 null", async () => {
    // add-change-plan-desktop design D1／D5：planError 隨清單 payload 進 store，
    // 宿主據此讓看板出成環提示。
    const cyclic = fakeDataSource({
      listChanges: vi.fn().mockResolvedValue(
        changeList(
          [{ name: "a", status: "in-progress", totalTasks: 1, completedTasks: 0 }],
          "dependency cycle: a -> b -> a",
        ),
      ),
    });
    const store = storeWith(cyclic);
    await store.getState().refresh();
    expect(store.getState().changes.map((c) => c.name)).toEqual(["a"]);
    expect(store.getState().planError).toBe("dependency cycle: a -> b -> a");

    const plain = storeWith(fakeDataSource());
    await plain.getState().refresh();
    expect(plain.getState().planError).toBeNull();
  });

  // desktop-roadmap：路線圖的 next 與尚未轉出的刀隨同一次 listChanges 進 store。
  const PANEL_CUT: UnpromotedCutItem = {
    discussion: "panel",
    cut: "cut 3",
    title: "路線圖",
    changes: ["add-z"],
    unpromoted: ["add-z"],
  };

  it("refresh：清單回應的 next 與 unpromotedCuts 進 store 的 planNext 與 unpromotedCuts", async () => {
    const store = storeWith(
      fakeDataSource({
        listChanges: vi.fn().mockResolvedValue({
          ...changeList([{ name: "add-a", status: "proposed", totalTasks: 1, completedTasks: 0 }]),
          next: "add-a",
          unpromotedCuts: [PANEL_CUT],
        }),
      }),
    );
    await store.getState().refresh();
    expect(store.getState().planNext).toBe("add-a");
    expect(store.getState().unpromotedCuts).toEqual([PANEL_CUT]);
  });

  it("refresh：清單回應的 next 為 null、unpromotedCuts 為空陣列時照樣寫入", async () => {
    const store = storeWith(fakeDataSource());
    await store.getState().refresh();
    expect(store.getState().planNext).toBeNull();
    expect(store.getState().unpromotedCuts).toEqual([]);
  });

  it("切到另一個 workspace 再切回時 planNext 與 unpromotedCuts 由快照還原", async () => {
    const aChanges = vi.fn().mockResolvedValue({
      ...changeList([{ name: "a-change", status: "proposed", totalTasks: 1, completedTasks: 0 }]),
      next: "a-change",
      unpromotedCuts: [PANEL_CUT],
    });
    const a = remoteSession(fakeDataSource({ listChanges: aChanges }), "alpha");
    const b = remoteSession(fakeDataSource(), "beta");
    const store = storeWithRemoteSessions(a, b);

    await store.getState().refresh();
    await store.getState().activateTab(b.id);
    expect(store.getState().planNext).toBeNull();
    expect(store.getState().unpromotedCuts).toEqual([]);

    // 切回 A 時重載失敗：畫面上的兩欄只能來自 A 的快照。
    aChanges.mockRejectedValue(new Error("alpha offline"));
    await store.getState().activateTab(a.id);
    expect(store.getState().planNext).toBe("a-change");
    expect(store.getState().unpromotedCuts).toEqual([PANEL_CUT]);
  });

  // spec desktop-roadmap「看板頁的路線圖檢視」：卡片／路線圖是看板頁的兩種檢視。
  it("boardMode 預設為 cards", () => {
    expect(storeWith(fakeDataSource()).getState().boardMode).toBe("cards");
  });

  it("openDetail、openDiscussion 與關閉詳情頁都不改變 boardMode（自路線圖開詳情、關閉後回到路線圖）", async () => {
    const store = storeWith(withTopicA());
    await store.getState().refresh();
    store.getState().setBoardMode("roadmap");
    store.getState().openDetail("desktop-shell-and-browser");
    expect(store.getState().detailChange?.name).toBe("desktop-shell-and-browser");
    expect(store.getState().boardMode).toBe("roadmap");
    store.getState().closeDetailPage();
    expect(store.getState().boardMode).toBe("roadmap");
    store.getState().openDiscussion("topic-a");
    expect(store.getState().detailDiscussion?.slug).toBe("topic-a");
    expect(store.getState().boardMode).toBe("roadmap");
    store.getState().closeDetailPage();
    expect(store.getState().boardView).toBe("board");
    expect(store.getState().boardMode).toBe("roadmap");
  });

  it("切到其他頁再回到看板頁時維持上次選的檢視（Scenario「切到其他頁再回來維持路線圖」）", () => {
    const store = storeWith(fakeDataSource());
    store.getState().setBoardMode("roadmap");
    store.getState().setBoardView("specs");
    store.getState().setBoardView("board");
    expect(store.getState().boardMode).toBe("roadmap");
  });

  it("openRoadmap 關閉開著的詳情頁、切回看板頁並顯示路線圖（Scenario「以網址開啟路線圖」）", async () => {
    const store = storeWith(withTopicA());
    await store.getState().refresh();
    store.getState().openDetail("desktop-shell-and-browser");
    store.getState().openRoadmap();
    expect(store.getState().detailChange).toBeNull();
    expect(store.getState().boardView).toBe("board");
    expect(store.getState().boardMode).toBe("roadmap");
    store.getState().setBoardView("specs");
    store.getState().openRoadmap();
    expect(store.getState().boardView).toBe("board");
    expect(store.getState().boardMode).toBe("roadmap");
  });

  it("openBoard 從詳情頁、規格頁與路線圖檢視都回到看板頁的卡片檢視（Scenario「以網址切到專案並顯示看板」）", async () => {
    const store = storeWith(withTopicA());
    await store.getState().refresh();
    const expectBoardCards = () =>
      expect(store.getState()).toMatchObject({
        boardView: "board",
        boardMode: "cards",
        detailChange: null,
        detailDiscussion: null,
      });
    // 開著變更詳情頁，而且上次選的是路線圖。
    store.getState().setBoardMode("roadmap");
    store.getState().openDetail("desktop-shell-and-browser");
    store.getState().openBoard();
    expectBoardCards();
    // 開著討論詳情頁。
    store.getState().setBoardMode("roadmap");
    store.getState().openDiscussion("topic-a");
    store.getState().openBoard();
    expectBoardCards();
    // 規格頁。
    store.getState().setBoardView("specs");
    store.getState().openBoard();
    expectBoardCards();
    // 路線圖檢視。
    store.getState().openRoadmap();
    store.getState().openBoard();
    expectBoardCards();
  });

  it("boardMode 不寫進 localStorage", async () => {
    const store = storeWith(withTopicA());
    await store.getState().refresh();
    store.getState().setBoardMode("roadmap");
    store.getState().setBoardView("specs");
    store.getState().setBoardView("board");
    store.getState().openDetail("desktop-shell-and-browser");
    store.getState().closeDetailPage();
    for (let i = 0; i < localStorage.length; i++) {
      const key = localStorage.key(i)!;
      expect(`${key}=${localStorage.getItem(key)}`).not.toMatch(/roadmap|boardMode/);
    }
  });

  it("setDepends：成功後刷新清單，失敗以同一單槽 toast 呈現引擎訊息", async () => {
    // add-change-plan-desktop design D6：寫入經資料源 setDepends，成功刷新、
    // 失敗單行錯誤（引擎拒絕文字）且畫面不變。
    const ds = fakeDataSource({
      setDepends: vi
        .fn()
        .mockResolvedValueOnce(undefined)
        .mockRejectedValueOnce(new Error("dependency cycle: b -> a -> b")),
    });
    const store = storeWith(ds);
    const listed = (ds.listChanges as ReturnType<typeof vi.fn>).mock.calls.length;

    await store.getState().setDepends("b", ["a"], false);
    expect(ds.setDepends).toHaveBeenCalledWith("b", ["a"], false);
    expect(toastError).not.toHaveBeenCalled();
    expect((ds.listChanges as ReturnType<typeof vi.fn>).mock.calls.length).toBe(listed + 1);

    await store.getState().setDepends("b", ["a"], false);
    expect(toastError).toHaveBeenCalledTimes(1);
    const [message] = toastError.mock.calls[0] as [string];
    expect(message).toContain("b");
    expect(message).toContain("dependency cycle: b -> a -> b");
  });

  it("core 錯誤為空、超長或 HTML-like 字串時皆安全交給 sonner", async () => {
    const longError = "x".repeat(20_000);
    const htmlLikeError = '<img src="x" onerror="globalThis.pwned=true">';
    const deleteChange = vi
      .fn()
      .mockRejectedValueOnce("")
      .mockRejectedValueOnce(longError)
      .mockRejectedValueOnce(htmlLikeError);
    const store = storeWith(fakeDataSource({ deleteChange }));

    for (const subject of ["empty-error", "long-error", "html-error"]) {
      store.getState().requestDelete(subject);
      await store.getState().confirmDelete();
    }

    expect(toastError).toHaveBeenCalledTimes(3);
    const messages = toastError.mock.calls.map(([message]) => message as string);
    expect(messages[0]).toContain("empty-error");
    expect(messages[0]).toContain("✗ ");
    expect(messages[1]).toContain(longError);
    expect(messages[2]).toContain(htmlLikeError);
    expect(messages.every((message) => typeof message === "string")).toBe(true);
  });

  it("runVerb analyze runs validate and analyze together into one drawer result", async () => {
    // design D1：「分析」單鍵雙動詞——validate＋analyze 合併為單一結構化抽屜結果。
    const report = {
      change_id: "x",
      dimensions: [{ dimension: "Ambiguity", status: "1 issue(s) found", finding_count: 1 }],
      findings: [
        { id: "AMB-1", dimension: "Ambiguity", severity: "Suggestion", location: "specs", summary: "s", recommendation: "r" },
      ],
      artifacts_analyzed: [],
      artifacts_missing: [],
    };
    const runVerb = vi.fn().mockImplementation((verb: string) =>
      Promise.resolve(verb === "validate" ? { valid: true, errors: [] } : report),
    );
    const ds = fakeDataSource({ runVerb });
    const store = storeWith(ds);
    await store.getState().runVerb("analyze", "desktop-shell-and-browser");
    expect(runVerb).toHaveBeenCalledWith("validate", "desktop-shell-and-browser");
    expect(runVerb).toHaveBeenCalledWith("analyze", "desktop-shell-and-browser");
    expect(store.getState().detailVerb).toMatchObject({
      change: "desktop-shell-and-browser",
      validate: { valid: true },
      analyze: { findings: [{ dimension: "Ambiguity" }] },
    });
    expect(toastError).not.toHaveBeenCalled();
    expect(ds.listChanges).toHaveBeenCalled();
  });

  it("runVerb analyze failure surfaces the error in the drawer result", async () => {
    // 任一動詞失敗不靜默：error 進抽屜結果呈現 core 訊息。
    const ds = fakeDataSource({ runVerb: vi.fn().mockRejectedValue(new Error("parse boom")) });
    const store = storeWith(ds);
    await store.getState().runVerb("analyze", "desktop-shell-and-browser");
    expect(store.getState().detailVerb?.change).toBe("desktop-shell-and-browser");
    expect(store.getState().detailVerb?.error).toContain("parse boom");
  });

  it("clearDetailVerb closes the analysis result; switching change still clears it", async () => {
    // design D2：分析面板可關閉——clearDetailVerb 收合；既有「換 change 清空」不回歸。
    const ds = fakeDataSource();
    const store = storeWith(ds);
    await store.getState().refresh();
    await store.getState().runVerb("analyze", "desktop-shell-and-browser");
    expect(store.getState().detailVerb).not.toBeNull();
    store.getState().clearDetailVerb();
    expect(store.getState().detailVerb).toBeNull();
    // 換 change 清空行為保留
    await store.getState().runVerb("analyze", "desktop-shell-and-browser");
    store.getState().openDetail("desktop-shell-and-browser");
    expect(store.getState().detailVerb).toBeNull();
  });

  it("runVerb archive 成功維持靜默", async () => {
    const ds = fakeDataSource({ runVerb: vi.fn().mockResolvedValue({ datedName: "2026-07-09-x" }) });
    const store = storeWith(ds);
    await store.getState().runVerb("archive", "desktop-shell-and-browser");
    expect(toastError).not.toHaveBeenCalled();
    expect(store.getState().detailVerb).toBeNull();
    expect(ds.listChanges).toHaveBeenCalled();
  });

  it("詳情抽屜中的封存成功會關閉抽屜，失敗則保留 change 上下文", async () => {
    const successStore = storeWith(fakeDataSource());
    await successStore.getState().refresh();
    successStore.getState().openDetail("desktop-shell-and-browser");
    successStore.getState().requestArchive("desktop-shell-and-browser");
    await successStore.getState().confirmArchive();
    expect(successStore.getState().detailChange).toBeNull();

    const failureStore = storeWith(fakeDataSource({
      runVerb: vi.fn().mockRejectedValue(new Error("archive prerequisites missing")),
    }));
    await failureStore.getState().refresh();
    failureStore.getState().openDetail("desktop-shell-and-browser");
    failureStore.getState().requestArchive("desktop-shell-and-browser");
    await failureStore.getState().confirmArchive();
    expect(failureStore.getState().detailChange?.name).toBe("desktop-shell-and-browser");
  });

  it("三選項「放棄審查」先刪工單再走既有封存流程", async () => {
    // spec「封存入口的未結工單三選項」：等同 review discard 後封存——工單先刪，
    // 之後照既有 archive 動詞走（含成功靜默與重載）。
    const discardReview = vi.fn().mockResolvedValue(undefined);
    const ds = fakeDataSource({ discardReview });
    const store = storeWith(ds);
    store.getState().requestArchive("desktop-shell-and-browser");
    await store.getState().confirmArchiveDiscardTicket("review");
    expect(discardReview).toHaveBeenCalledWith("desktop-shell-and-browser");
    expect(ds.runVerb).toHaveBeenCalledWith("archive", "desktop-shell-and-browser");
    expect(store.getState().pendingArchive).toBeNull();
    expect(toastError).not.toHaveBeenCalled();
  });

  it("「放棄審查」刪工單失敗即不封存，且提示說的是刪工單而非封存", async () => {
    const ds = fakeDataSource({
      discardReview: vi.fn().mockRejectedValue(new Error("offline")),
    });
    const store = storeWith(ds);
    store.getState().requestArchive("desktop-shell-and-browser");
    await store.getState().confirmArchiveDiscardTicket("review");
    expect(ds.runVerb).not.toHaveBeenCalledWith("archive", "desktop-shell-and-browser");
    expect(toastError).toHaveBeenCalledWith(
      expect.stringContaining("放棄審查失敗"),
      expect.anything(),
    );
  });

  it("後端不支援三選項處置時出聲，不靜默吞掉", async () => {
    // remote 等未實作的後端：對話框關掉卻什麼都沒發生，使用者無從得知。
    for (const action of ["confirmArchiveDiscardTicket", "confirmArchiveCarryTicket"] as const) {
      toastError.mockClear();
      const store = storeWith(fakeDataSource());
      store.getState().requestArchive("desktop-shell-and-browser");
      await store.getState()[action]("review");
      expect(store.getState().pendingArchive).toBeNull();
      expect(toastError).toHaveBeenCalled();
    }
  });

  it("不支援處置的提示不含工程方法名", async () => {
    // openspec/LANGUAGE.md：工程詞不出現在使用者可見文案。
    for (const [action, method] of [
      ["confirmArchiveDiscardTicket", "discardReview"],
      ["confirmArchiveCarryTicket", "archiveCarry"],
    ] as const) {
      toastError.mockClear();
      const store = storeWith(fakeDataSource());
      store.getState().requestArchive("desktop-shell-and-browser");
      await store.getState()[action]("review");
      const [message] = toastError.mock.calls[0] as [string];
      expect(message).not.toContain(method);
    }
  });

  it("「放棄審查」後封存失敗的提示點名審查已放棄，而非單純封存失敗", async () => {
    // 工單在 discard 已刪；封存此後被拒時，使用者必須知道審查紀錄已不在。
    const ds = fakeDataSource({
      discardReview: vi.fn().mockResolvedValue(undefined),
      runVerb: vi.fn().mockRejectedValue(new Error("tasks incomplete")),
    });
    const store = storeWith(ds);
    store.getState().requestArchive("desktop-shell-and-browser");
    await store.getState().confirmArchiveDiscardTicket("review");
    expect(toastError).toHaveBeenCalledWith(
      expect.stringContaining("審查已放棄"),
      expect.anything(),
    );
  });

  it("處置按鈕連點只發一次處置，不重複封存也不誤報失敗", async () => {
    // 對話框在 await 期間保持開啟且按鈕未鎖——連點的第二擊必須被忽略，否則
    // 第二次 discard 對已刪的工單失敗，錯誤提示配上「其實已封存」的矛盾。
    const discardReview = vi.fn().mockResolvedValue(undefined);
    const ds = fakeDataSource({ discardReview });
    const store = storeWith(ds);
    store.getState().requestArchive("desktop-shell-and-browser");
    await Promise.all([
      store.getState().confirmArchiveDiscardTicket("review"),
      store.getState().confirmArchiveDiscardTicket("review"),
    ]);
    expect(discardReview).toHaveBeenCalledTimes(1);
    const archiveCalls = (ds.runVerb as ReturnType<typeof vi.fn>).mock.calls.filter(
      ([verb]) => verb === "archive",
    );
    expect(archiveCalls).toHaveLength(1);
    expect(toastError).not.toHaveBeenCalled();
  });

  it("先放棄審查、驗證照樣帶走：封存失敗仍點名審查紀錄已不在", async () => {
    // 混合處置：review.md 已刪且不可回復——最終封存無論由哪站收尾，失敗提示
    // 都不得退化成單純「封存失敗」。
    const ds = fakeDataSource({
      discardReview: vi.fn().mockResolvedValue(undefined),
      archiveCarry: vi.fn().mockRejectedValue(new Error("refused")),
      listChanges: vi.fn().mockResolvedValue(changeList([BOTH_TICKETS_CHANGE])),
    });
    const store = storeWith(ds);
    await store.getState().refresh();
    store.getState().requestArchive("desktop-shell-and-browser");
    await store.getState().confirmArchiveDiscardTicket("review");
    await store.getState().confirmArchiveCarryTicket("verify");
    expect(toastError).toHaveBeenCalledWith(
      expect.stringContaining("審查已放棄"),
      expect.anything(),
    );
  });

  it("兩站都放棄後封存失敗：提示點名兩站紀錄都已不在", async () => {
    const ds = fakeDataSource({
      discardReview: vi.fn().mockResolvedValue(undefined),
      discardVerify: vi.fn().mockResolvedValue(undefined),
      runVerb: vi.fn().mockRejectedValue(new Error("refused")),
      listChanges: vi.fn().mockResolvedValue(changeList([BOTH_TICKETS_CHANGE])),
    });
    const store = storeWith(ds);
    await store.getState().refresh();
    store.getState().requestArchive("desktop-shell-and-browser");
    await store.getState().confirmArchiveDiscardTicket("review");
    await store.getState().confirmArchiveDiscardTicket("verify");
    expect(toastError).toHaveBeenCalledWith(
      expect.stringContaining("審查與驗證已放棄"),
      expect.anything(),
    );
  });

  it("處置途中工作區分頁已關閉：出聲而非靜默結束", async () => {
    // settleStation 的 dataSource 早退不得靜默——其他處置路徑此情境都會出聲。
    const store = storeWith(fakeDataSource());
    store.getState().requestArchive("desktop-shell-and-browser");
    store.setState({ sessions: {}, activeKey: null });
    await store.getState().confirmArchiveCarryTicket("review");
    expect(store.getState().pendingArchive).toBeNull();
    expect(toastError).toHaveBeenCalled();
  });

  it("「照樣帶走」封存成功會關閉抽屜，失敗則保留 change 上下文", async () => {
    // 三選項的第三條與既有 archive 同為封存終局——抽屜不得停在已封存的 change。
    const archiveCarry = vi.fn().mockResolvedValue(undefined);
    const successStore = storeWith(fakeDataSource({ archiveCarry }));
    await successStore.getState().refresh();
    successStore.getState().openDetail("desktop-shell-and-browser");
    successStore.getState().requestArchive("desktop-shell-and-browser");
    await successStore.getState().confirmArchiveCarryTicket("review");
    expect(archiveCarry).toHaveBeenCalledWith("desktop-shell-and-browser", true, false);
    expect(successStore.getState().pendingArchive).toBeNull();
    expect(successStore.getState().detailChange).toBeNull();

    const failureStore = storeWith(fakeDataSource({
      archiveCarry: vi.fn().mockRejectedValue(new Error("archive refused")),
    }));
    await failureStore.getState().refresh();
    failureStore.getState().openDetail("desktop-shell-and-browser");
    failureStore.getState().requestArchive("desktop-shell-and-browser");
    await failureStore.getState().confirmArchiveCarryTicket("review");
    expect(toastError).toHaveBeenCalled();
    expect(failureStore.getState().detailChange?.name).toBe("desktop-shell-and-browser");
  });

  it("雙工單並存時兩站分別處置後才封存（旗標一次帶齊）", async () => {
    // spec desktop-app Scenario「雙工單並存的封存」：處置第一站不封存，兩站
    // 都處置完才真的封存，且兩個帶走旗標一起上路。
    const archiveCarry = vi.fn().mockResolvedValue(undefined);
    const ds = fakeDataSource({
      archiveCarry,
      listChanges: vi.fn().mockResolvedValue(changeList([
        {
          name: "desktop-shell-and-browser",
          status: "in-progress",
          totalTasks: 26,
          completedTasks: 26,
          reviewStatus: "inReview",
          verifyStatus: "inVerify",
        },
      ])),
    });
    const store = storeWith(ds);
    await store.getState().refresh();
    store.getState().requestArchive("desktop-shell-and-browser");

    await store.getState().confirmArchiveCarryTicket("review");
    expect(archiveCarry).not.toHaveBeenCalled();
    expect(store.getState().pendingArchive).toBe("desktop-shell-and-browser");
    expect(
      openTicketStation(
        store.getState().changes,
        "desktop-shell-and-browser",
        store.getState().pendingArchiveSettled,
      ),
    ).toBe("verify");

    await store.getState().confirmArchiveCarryTicket("verify");
    expect(archiveCarry).toHaveBeenCalledWith("desktop-shell-and-browser", true, true);
    expect(store.getState().pendingArchive).toBeNull();
  });

  it("兩站都選「放棄」時不帶旗標，走一般封存動詞", async () => {
    const discardReview = vi.fn().mockResolvedValue(undefined);
    const discardVerify = vi.fn().mockResolvedValue(undefined);
    const ds = fakeDataSource({
      discardReview,
      discardVerify,
      listChanges: vi.fn().mockResolvedValue(changeList([
        {
          name: "desktop-shell-and-browser",
          status: "in-progress",
          totalTasks: 26,
          completedTasks: 26,
          reviewStatus: "inReview",
          verifyStatus: "inVerify",
        },
      ])),
    });
    const store = storeWith(ds);
    await store.getState().refresh();
    store.getState().requestArchive("desktop-shell-and-browser");
    await store.getState().confirmArchiveDiscardTicket("review");
    expect(ds.runVerb).not.toHaveBeenCalledWith("archive", "desktop-shell-and-browser");
    await store.getState().confirmArchiveDiscardTicket("verify");
    expect(discardReview).toHaveBeenCalledWith("desktop-shell-and-browser");
    expect(discardVerify).toHaveBeenCalledWith("desktop-shell-and-browser");
    expect(ds.runVerb).toHaveBeenCalledWith("archive", "desktop-shell-and-browser");
  });

  it("放棄工單途中開啟抽屜：已送出的處置照常走完封存，不遺失前一站的處置", async () => {
    // 規格「detail 抽屜互斥」收掉的是未送出的確認；工單已刪、不可回復，封存不得默默不做。
    const verifyDiscard = deferred<void>();
    const ds = fakeDataSource({
      discardReview: vi.fn().mockResolvedValue(undefined),
      discardVerify: vi.fn().mockReturnValue(verifyDiscard.promise),
      listChanges: vi.fn().mockResolvedValue(changeList([BOTH_TICKETS_CHANGE])),
    });
    const store = storeWith(ds);
    await store.getState().refresh();
    store.getState().requestArchive("desktop-shell-and-browser");
    await store.getState().confirmArchiveDiscardTicket("review");
    const settling = store.getState().confirmArchiveDiscardTicket("verify");

    store.getState().openDetail("desktop-shell-and-browser");
    verifyDiscard.resolve();
    await settling;

    expect(ds.runVerb).toHaveBeenCalledWith("archive", "desktop-shell-and-browser");
  });

  it("放棄工單途中封存目標換成別的 change：不改寫新目標的守門狀態", async () => {
    const reviewDiscard = deferred<void>();
    const ds = fakeDataSource({ discardReview: vi.fn().mockReturnValue(reviewDiscard.promise) });
    const store = storeWith(ds);
    store.getState().requestArchive("desktop-shell-and-browser");
    const settling = store.getState().confirmArchiveDiscardTicket("review");

    store.getState().requestArchive("other-change");
    reviewDiscard.resolve();
    await settling;

    expect(ds.runVerb).toHaveBeenCalledWith("archive", "desktop-shell-and-browser");
    expect(store.getState()).toMatchObject({
      pendingArchive: "other-change",
      pendingArchiveSettled: { review: false, verify: false },
      pendingArchiveCarry: { review: false, verify: false },
    });
  });

  it("openTicketStation 的順序固定：審查站在前、驗證站在後", () => {
    const both = [
      {
        name: "c",
        status: "in-progress",
        totalTasks: 1,
        completedTasks: 1,
        reviewStatus: "inReview" as const,
        verifyStatus: "inVerify" as const,
      },
    ];
    const none = { review: false, verify: false };
    expect(openTicketStation(both, "c", none)).toBe("review");
    expect(openTicketStation(both, "c", { review: true, verify: false })).toBe("verify");
    expect(openTicketStation(both, "c", { review: true, verify: true })).toBeNull();
    expect(openTicketStation(both, "ghost", none)).toBeNull();
  });

  it("reorderCard passes neighbor ids through and refreshes on success", async () => {
    // design D5：store 動作把 kind/id/prevId/nextId 原樣交給 data source，成功後整批 refresh。
    const ds = fakeDataSource();
    const store = storeWith(ds);
    await store.getState().reorderCard("discussion", "slug-a", "prev-s", null);
    expect(ds.reorderCard).toHaveBeenCalledWith("discussion", "slug-a", "prev-s", null);
    expect(ds.listChanges).toHaveBeenCalled();
    expect(toastError).not.toHaveBeenCalled();
  });

  it("remote reorder 在 server 寫回完成前先更新可見卡片順序", async () => {
    const writing = deferred<void>();
    const listed: ChangeItem[] = [
      { name: "alpha", status: "proposed", totalTasks: 0, completedTasks: 0 },
      { name: "beta", status: "proposed", totalTasks: 0, completedTasks: 0 },
    ];
    const ds = fakeDataSource({
      listChanges: vi.fn().mockResolvedValue(changeList(listed)),
      reorderCard: vi.fn().mockReturnValue(writing.promise),
    });
    const active = remoteSession(ds, "backend");
    const other = remoteSession(fakeDataSource(), "other");
    const store = storeWithRemoteSessions(active, other);
    await store.getState().refresh();

    const saving = store.getState().reorderCard("change", "beta", null, "alpha");

    expect(store.getState().changes.map((change) => change.name)).toEqual(["beta", "alpha"]);
    writing.resolve();
    await saving;
  });

  it("remote reorder 寫回失敗且 refresh 失敗時仍立即還原最後成功順序", async () => {
    const writing = deferred<void>();
    const listed: ChangeItem[] = [
      { name: "alpha", status: "proposed", totalTasks: 0, completedTasks: 0 },
      { name: "beta", status: "proposed", totalTasks: 0, completedTasks: 0 },
    ];
    const listChanges = vi.fn().mockResolvedValueOnce(changeList(listed)).mockRejectedValue(new Error("offline"));
    const ds = fakeDataSource({ listChanges, reorderCard: vi.fn().mockReturnValue(writing.promise) });
    const active = remoteSession(ds, "backend");
    const other = remoteSession(fakeDataSource(), "other");
    const store = storeWithRemoteSessions(active, other);
    await store.getState().refresh();

    const saving = store.getState().reorderCard("change", "beta", null, "alpha");
    expect(store.getState().changes.map((change) => change.name)).toEqual(["beta", "alpha"]);
    writing.reject(new Error("write failed"));
    await saving;

    expect(store.getState().changes.map((change) => change.name)).toEqual(["alpha", "beta"]);
    expect(toastError).toHaveBeenCalledTimes(1);
  });

  // 回退 fallback 快照必須是完整的 WorkspaceSnapshot：缺 loadFailed 鍵的快照
  // 進了 Map，之後的翻頁 spread 不會覆蓋該欄位，前一個 workspace 的失敗記號
  // 就漏進來——沒失敗過的 workspace 顯示失敗提示。
  it("remote reorder 寫回失敗的回退快照保留 loadFailed 欄位，不受他 workspace 汙染", async () => {
    const gate = deferred<ChangeListPayload>();
    const dsA = fakeDataSource({
      listChanges: vi.fn(() => gate.promise),
      reorderCard: vi.fn().mockRejectedValue(new Error("write failed")),
    });
    const dsB = fakeDataSource({
      listChanges: vi.fn().mockRejectedValue(new Error("offline")),
    });
    const a = remoteSession(dsA, "repo-a");
    const b = remoteSession(dsB, "repo-b");
    const store = storeWithRemoteSessions(a, b);

    // A 的首批載入在途（尚無快照）時拖排失敗 → 回退走 fallback 字面量。
    void store.getState().refresh();
    const saving = store.getState().reorderCard("change", "alpha", null, null);

    // 翻到 B 且 B 載入失敗 → 現任 loadFailed 為 true。
    await store.getState().activateTab(b.id);
    expect(store.getState().loadFailed).toBe(true);

    // 切回 A：A 從未失敗過，翻頁當下不得顯示失敗記號。
    const back = store.getState().activateTab(a.id);
    expect(store.getState().loadFailed).toBe(false);

    gate.resolve(changeList([]));
    await Promise.all([saving, back]);
  });

  it("local reorder 維持既有流程，不在資料源寫回前改動可見順序", async () => {
    const writing = deferred<void>();
    const listed: ChangeItem[] = [
      { name: "alpha", status: "proposed", totalTasks: 0, completedTasks: 0 },
      { name: "beta", status: "proposed", totalTasks: 0, completedTasks: 0 },
    ];
    const ds = fakeDataSource({
      listChanges: vi.fn().mockResolvedValue(changeList(listed)),
      reorderCard: vi.fn().mockReturnValue(writing.promise),
    });
    const store = storeWith(ds);
    await store.getState().refresh();

    const saving = store.getState().reorderCard("change", "beta", null, "alpha");

    expect(store.getState().changes.map((change) => change.name)).toEqual(["alpha", "beta"]);
    writing.resolve();
    await saving;
  });

  it("detailSpec 開閉 action 比照 detailChange（spec-archive-drawer design D2）", async () => {
    const store = storeWith(fakeDataSource());
    await store.getState().refresh();
    expect(store.getState().detailSpec).toBeNull();
    store.getState().openSpec("desktop-app");
    expect(store.getState().detailSpec).toBe("desktop-app");
    store.getState().closeDetailPage();
    expect(store.getState().detailSpec).toBeNull();
  });

  it("detailArchived 開閉 action：change 與 discussion 兩型 discriminated target", () => {
    const store = storeWith(fakeDataSource());
    expect(store.getState().detailArchived).toBeNull();
    store.getState().openArchived({ kind: "change", datedName: "2026-07-04-x" });
    expect(store.getState().detailArchived).toEqual({ kind: "change", datedName: "2026-07-04-x" });
    store.getState().openArchived({ kind: "discussion", slug: "old-topic" });
    expect(store.getState().detailArchived).toEqual({ kind: "discussion", slug: "old-topic" });
    store.getState().closeDetailPage();
    expect(store.getState().detailArchived).toBeNull();
  });

  it("detail 抽屜互斥：任一 open* 動作清除其他三個 detail 欄位（後開者取代先開者）", async () => {
    // 規格「detail 抽屜互斥」Example 表：討論→變更詳情→規格→封存→討論。
    const ds = withTopicA();
    const store = storeWith(ds);
    await store.getState().refresh();

    store.getState().openDiscussion("topic-a");
    expect(store.getState().detailDiscussion?.slug).toBe("topic-a");
    store.getState().openDetail("desktop-shell-and-browser");
    expect(store.getState().detailChange?.name).toBe("desktop-shell-and-browser");
    expect(store.getState().detailDiscussion).toBeNull();

    store.getState().openSpec("desktop-app");
    expect(store.getState().detailSpec).toBe("desktop-app");
    expect(store.getState().detailChange).toBeNull();

    store.getState().openArchived({ kind: "change", datedName: "2026-07-04-x" });
    expect(store.getState().detailArchived).toEqual({ kind: "change", datedName: "2026-07-04-x" });
    expect(store.getState().detailSpec).toBeNull();

    store.getState().openDiscussion("topic-a");
    expect(store.getState().detailDiscussion?.slug).toBe("topic-a");
    expect(store.getState().detailArchived).toBeNull();
  });

  it("切換主區頁面先關閉變更／討論詳情頁（連同分析結果）", async () => {
    const store = storeWith(withTopicA());
    await store.getState().refresh();
    store.getState().openDetail("desktop-shell-and-browser");
    store.setState({ detailVerb: { change: "desktop-shell-and-browser" } as never });
    store.getState().setBoardView("specs");
    expect(store.getState().boardView).toBe("specs");
    expect(store.getState().detailChange).toBeNull();
    expect(store.getState().detailVerb).toBeNull();

    store.getState().openDiscussion("topic-a");
    store.getState().setBoardView("settings");
    expect(store.getState().boardView).toBe("settings");
    expect(store.getState().detailDiscussion).toBeNull();
  });

  it("重新登入（openConnectionReauth）切到設定頁時同樣先關閉詳情頁、聚焦該連線", async () => {
    // 連線失效橫幅在主區外，詳情頁開著時仍點得到——不關頁設定頁就被詳情頁蓋住。
    const store = storeWith(fakeDataSource());
    await store.getState().refresh();
    store.getState().openSpec("desktop-app");
    store.getState().openConnectionReauth("c1");
    expect(store.getState().boardView).toBe("settings");
    expect(store.getState().detailSpec).toBeNull();
    expect(store.getState().reauthConnectionId).toBe("c1");
  });

  it("詳情頁互斥：取代變更詳情頁時 detailVerb 一併清空（比照 closeDetailPage）", async () => {
    const store = storeWith(fakeDataSource());
    await store.getState().refresh();
    store.getState().openDetail("desktop-shell-and-browser");
    await store.getState().runVerb("analyze", "desktop-shell-and-browser");
    expect(store.getState().detailVerb).not.toBeNull();
    store.getState().openSpec("desktop-app");
    expect(store.getState().detailChange).toBeNull();
    expect(store.getState().detailVerb).toBeNull();
  });

  it("closeDetailPage 一次清空四個詳情欄位與 detailVerb（Esc、麵包屑共用）", async () => {
    const store = storeWith(fakeDataSource());
    await store.getState().refresh();
    store.getState().openDetail("desktop-shell-and-browser");
    await store.getState().runVerb("analyze", "desktop-shell-and-browser");
    // 四個欄位互斥，平常只有一個非 null；直接灌入全部非 null 以驗一次清空。
    store.setState({
      detailDiscussion: store.getState().discussions.active[0] ?? null,
      detailSpec: "desktop-app",
      detailArchived: { kind: "change", datedName: "2026-07-04-x" },
    });
    expect(store.getState().detailChange).not.toBeNull();
    expect(store.getState().detailVerb).not.toBeNull();
    store.getState().closeDetailPage();
    const st = store.getState();
    expect([st.detailChange, st.detailDiscussion, st.detailSpec, st.detailArchived, st.detailVerb]).toEqual([
      null,
      null,
      null,
      null,
      null,
    ]);
    // 宿主頁不變：關頁只拿掉頁層。
    expect(st.boardView).toBe("board");
  });

  it("openDetail 於已封存頁把底層頁面切回看板（規格「變更與討論詳情頁的宿主為看板」）", async () => {
    const store = storeWith(fakeDataSource());
    await store.getState().refresh();
    store.getState().setBoardView("archived");

    store.getState().openDetail("desktop-shell-and-browser");

    expect(store.getState().boardView).toBe("board");
    expect(store.getState().detailChange?.name).toBe("desktop-shell-and-browser");
  });

  it("openDiscussion 於規格頁把底層頁面切回看板", async () => {
    const ds = withTopicA();
    const store = storeWith(ds);
    await store.getState().refresh();
    store.getState().setBoardView("specs");

    store.getState().openDiscussion("topic-a");

    expect(store.getState().boardView).toBe("board");
    expect(store.getState().detailDiscussion?.slug).toBe("topic-a");
  });

  it("openSpec 與 openArchived 不切頁——宿主頁面即規格頁與已封存頁", async () => {
    const store = storeWith(fakeDataSource());
    await store.getState().refresh();

    store.getState().setBoardView("specs");
    store.getState().openSpec("desktop-app");
    expect(store.getState().boardView).toBe("specs");

    store.getState().setBoardView("archived");
    store.getState().openArchived({ kind: "change", datedName: "2026-07-04-x" });
    expect(store.getState().boardView).toBe("archived");
  });

  // 規格「detail 抽屜互斥」：變更詳情與討論抽屜的開啟動作同時收掉可取消浮層，
  // 語意等同按「取消」——浮層欄位歸零，封存守門的站別處置一併還原。
  const OPENERS: [string, (s: AppState) => void, (s: AppState) => boolean][] = [
    [
      "openDetail",
      (s) => s.openDetail("desktop-shell-and-browser"),
      (s) => s.detailChange?.name === "desktop-shell-and-browser",
    ],
    ["openDiscussion", (s) => s.openDiscussion("topic-a"), (s) => s.detailDiscussion?.slug === "topic-a"],
    // 路線圖網址（desktop-roadmap）與開詳情的網址一樣收掉可取消浮層。
    ["openRoadmap", (s) => s.openRoadmap(), (s) => s.boardMode === "roadmap"],
    // 專案網址（desktop-app）同樣收掉可取消浮層，並固定回到卡片檢視。
    ["openBoard", (s) => s.openBoard(), (s) => s.boardMode === "cards" && s.detailChange === null],
  ];
  describe.each(OPENERS)("open 動作清除可取消浮層：%s", (_name, open, drawerOpen) => {
    it.each<[string, Partial<AppState>]>([
      ["新增專案", { workspaceChooser: {} }],
      ["初始化確認", { pendingInit: "/tmp/new-project" }],
      ["啟用確認", { pendingAdopt: "/tmp/old-project" }],
      ["封存確認", { pendingArchive: "desktop-shell-and-browser" }],
      [
        "工單三選項框（已處置一站並選帶走）",
        {
          pendingArchive: "desktop-shell-and-browser",
          pendingArchiveSettled: { review: true, verify: false },
          pendingArchiveCarry: { review: true, verify: false },
        },
      ],
      ["封存討論確認", { pendingArchiveDiscussion: "topic-a" }],
      ["刪除確認", { pendingDelete: "desktop-shell-and-browser" }],
      ["退回提案中確認", { pendingRevert: "desktop-shell-and-browser" }],
      [
        "退回被擋說明",
        { revertBlocked: { change: "desktop-shell-and-browser", checkedTasks: 2, touchedFiles: ["a.rs"] } },
      ],
    ])("%s", async (_overlay, overlay) => {
      const ds = withTopicA({ discardReview: vi.fn(), discardVerify: vi.fn() });
      const store = storeWith(ds);
      await store.getState().refresh();
      store.getState().setBoardView("specs");
      store.setState(overlay);
      const activeKey = store.getState().activeKey;

      open(store.getState());

      const s = store.getState();
      expect(drawerOpen(s)).toBe(true);
      expect(s).toMatchObject({
        boardView: "board",
        activeKey,
        workspaceChooser: null,
        pendingInit: null,
        pendingAdopt: null,
        pendingArchive: null,
        pendingArchiveSettled: { review: false, verify: false },
        pendingArchiveCarry: { review: false, verify: false },
        pendingArchiveDiscussion: null,
        pendingDelete: null,
        pendingRevert: null,
        revertBlocked: null,
      });
      // 收掉等同按取消：沒有任何未確認的動作被送出（無封存、無刪除、工單維持未結）。
      for (const write of [ds.runVerb, ds.deleteChange, ds.archiveDiscussion, ds.discardReview, ds.discardVerify]) {
        expect(write).not.toHaveBeenCalled();
      }
    });
  });

  // 遷移與遠端衝突不可取消：開啟動作靜默 no-op，連 set 都不呼叫（state 參考不變）。
  describe.each(OPENERS)("不可取消浮層開啟中 open 動作不改狀態：%s", (_name, open) => {
    it.each<[string, Partial<AppState>]>([
      ["遷移對話框", { migrationRoot: "/tmp/migrating" }],
      ["遠端衝突對話框", { pendingRemoteConflict: { path: "/tmp/x", url: "https://example.test", repo: null } }],
    ])("%s", async (_overlay, overlay) => {
      const store = storeWith(withTopicA());
      await store.getState().refresh();
      store.getState().setBoardView("specs");
      store.setState(overlay);
      const before = store.getState();

      open(before);

      expect(store.getState()).toBe(before);
      expect(store.getState().boardView).toBe("specs");
    });
  });
});

// ---- 系統匣樣式由平台決定（tray-panel-windows：規格「系統匣圖示與原生選單」平台分流） ----

describe("系統匣樣式由平台決定", () => {
  const setUA = (value: string) =>
    Object.defineProperty(window.navigator, "userAgent", { value, configurable: true });
  const MAC_UA = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";
  const WIN_UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
  const LINUX_UA = "Mozilla/5.0 (X11; Linux x86_64)";

  it("macOS 與 Windows 初值為 panel、Linux 為 native-menu，且不讀 localStorage 舊偏好", () => {
    localStorage.setItem("speclink.trayStyle", "native-menu"); // 舊偏好殘留：不再被讀取
    setUA(MAC_UA);
    expect(storeWith(fakeDataSource()).getState().trayStyle).toBe("panel");
    setUA(WIN_UA);
    expect(storeWith(fakeDataSource()).getState().trayStyle).toBe("panel");
    setUA(LINUX_UA);
    expect(storeWith(fakeDataSource()).getState().trayStyle).toBe("native-menu");
    localStorage.removeItem("speclink.trayStyle");
  });

  it("panelFallback 退回 native-menu、浮出單行錯誤，且不寫 localStorage（規格「面板樣式」失敗退回）", () => {
    setUA(MAC_UA);
    const store = storeWith(fakeDataSource());
    store.getState().panelFallback("tray panel window creation failed: boom");
    expect(store.getState().trayStyle).toBe("native-menu");
    expect(store.getState().trayPanelError).toBe("tray panel window creation failed: boom");
    expect(localStorage.getItem("speclink.trayStyle")).toBeNull();
  });
});

// --- 登入階段（client-browser-login D7、D9）：等待的迴圈在 Rust，store 只把送來
// 的階段放進 ConnectionPhase、依終態收場；輪詢、間隔與逾時都不在前端。 ---

describe("登入階段", () => {
  const ORIGIN = "http://localhost:8080";
  const APPROVAL: LoginPhase = {
    kind: "awaitingApproval",
    userCode: "ABCD-EFGH",
    verificationUri: "http://localhost:8080/activate",
    expiresAt: Date.now() + 900_000,
  };
  const BROWSER: LoginPhase = {
    kind: "awaitingBrowser",
    url: "https://id.example.com/authorize?state=s1&code_challenge=c1&code_challenge_method=S256",
    expiresAt: Date.now() + 300_000,
  };

  /** 可控的登入：測試決定何時送階段、何時結束。 */
  function controlledLogin() {
    let onPhase: (phase: LoginPhase) => void = () => {};
    let resolve: (result: LoginResult) => void = () => {};
    const loginStart = vi.fn(
      (_origin: string, listener: (phase: LoginPhase) => void) =>
        new Promise<LoginResult>((r) => {
          onPhase = listener;
          resolve = r;
        }),
    );
    return {
      loginStart,
      phase: (phase: LoginPhase) => onPhase(phase),
      finish: (result: LoginResult) => resolve(result),
    };
  }

  function fakeConnections(over: Partial<ConnectionsAdapter> = {}): ConnectionsAdapter {
    return {
      ...fakeConnectionsAdapter(),
      list: vi.fn().mockResolvedValue([{ id: "conn_1", origin: ORIGIN, name: "本地", loggedIn: false }]),
      add: vi.fn(),
      remove: vi.fn(),
      loginStart: vi.fn(),
      loginCancel: vi.fn().mockResolvedValue(undefined),
      patLogin: vi.fn(),
      logout: vi.fn(),
      scopes: vi.fn().mockResolvedValue({ projects: [] }),
      inspectCheckout: vi.fn(),
      bindCheckout: vi.fn(),
      ...over,
    };
  }

  function storeWithConnections(adapter: ConnectionsAdapter) {
    return trackedAppStore({
      createSession: () => ({}) as WorkspaceSession,
      connections: adapter,
    });
  }

  it("收到的階段原樣成為連線的互動狀態", async () => {
    const login = controlledLogin();
    const store = storeWithConnections(fakeConnections({ loginStart: login.loginStart }));
    const done = store.getState().loginConnection(ORIGIN);

    expect(store.getState().connectionPhases[ORIGIN]).toEqual({ kind: "busy" });
    login.phase(APPROVAL);
    expect(store.getState().connectionPhases[ORIGIN]).toEqual(APPROVAL);
    login.phase(BROWSER);
    expect(store.getState().connectionPhases[ORIGIN]).toEqual(BROWSER);
    login.finish({ status: "cancelled" });
    await done;
  });

  it("登入成功即重整清單並回到 idle", async () => {
    const login = controlledLogin();
    const adapter = fakeConnections({ loginStart: login.loginStart });
    const store = storeWithConnections(adapter);
    const done = store.getState().loginConnection(ORIGIN);
    login.phase(BROWSER);
    login.finish({ status: "loggedIn", display: "Dev" });
    await done;

    expect(store.getState().connectionPhases[ORIGIN]).toEqual({ kind: "idle" });
    expect(adapter.list).toHaveBeenCalled();
  });

  it("需要存取金鑰即就地收 PAT", async () => {
    const store = storeWithConnections(
      fakeConnections({ loginStart: vi.fn().mockResolvedValue({ status: "patRequired" }) }),
    );
    await store.getState().loginConnection(ORIGIN);

    expect(store.getState().connectionPhases[ORIGIN]).toEqual({ kind: "patInput", error: null });
  });

  it("拒絕與逾時各自浮為可讀狀態，瀏覽器登入與裝置核准的說法不同", async () => {
    for (const [phase, method, status, message] of [
      [APPROVAL, "device", "denied", "已在瀏覽器拒絕授權"],
      [APPROVAL, "device", "expired", "授權逾時"],
      [BROWSER, "browser", "denied", "已在登入服務拒絕登入"],
      [BROWSER, "browser", "expired", "瀏覽器登入逾時"],
    ] as const) {
      const login = controlledLogin();
      const store = storeWithConnections(fakeConnections({ loginStart: login.loginStart }));
      const done = store.getState().loginConnection(ORIGIN);
      login.phase(phase);
      login.finish({ status, method });
      await done;

      const current = store.getState().connectionPhases[ORIGIN];
      expect(current.kind).toBe("error");
      expect(current.kind === "error" && current.message).toContain(message);
    }
  });

  it("連線錯誤浮為錯誤狀態，不進 PAT 輸入", async () => {
    const store = storeWithConnections(
      fakeConnections({ loginStart: vi.fn().mockRejectedValue("server unavailable — check the connection url") }),
    );
    await store.getState().loginConnection(ORIGIN);

    expect(store.getState().connectionPhases[ORIGIN]).toEqual({
      kind: "error",
      message: "server unavailable — check the connection url",
    });
  });

  it("取消即呼叫取消並回未登入；之後送來的階段與結果都作廢", async () => {
    const login = controlledLogin();
    const adapter = fakeConnections({ loginStart: login.loginStart });
    const store = storeWithConnections(adapter);
    const done = store.getState().loginConnection(ORIGIN);
    login.phase(BROWSER);

    store.getState().cancelLogin(ORIGIN);
    expect(adapter.loginCancel).toHaveBeenCalledWith(ORIGIN);
    expect(store.getState().connectionPhases[ORIGIN]).toEqual({ kind: "idle" });

    login.phase(APPROVAL);
    login.finish({ status: "denied", method: "device" });
    await done;
    expect(store.getState().connectionPhases[ORIGIN]).toEqual({ kind: "idle" });
  });

  it("重按登入＝重來一次：前一輪的結果不得蓋掉新一輪", async () => {
    const first = controlledLogin();
    const second = controlledLogin();
    const loginStart = vi.fn().mockImplementationOnce(first.loginStart).mockImplementationOnce(second.loginStart);
    const store = storeWithConnections(fakeConnections({ loginStart }));
    const firstDone = store.getState().loginConnection(ORIGIN);
    const secondDone = store.getState().loginConnection(ORIGIN);
    second.phase(APPROVAL);

    first.finish({ status: "cancelled" });
    await firstDone;
    expect(store.getState().connectionPhases[ORIGIN]).toEqual(APPROVAL);
    second.finish({ status: "cancelled" });
    await secondDone;
  });
});

// --- 指令檔過期提示（desktop-instruction-staleness-prompt；規格「指令檔過期提示」） ---

const MISSING_PROBE = {
  ...STALE_PROBE,
  status: "missing" as const,
  tools: [{ tool: "claude", workspaceVersion: null, stale: false, newer: false, missing: true }],
};

/** 專案檔案領先引擎：app 本體是舊版，任何改寫動作都不該被提供。 */
const NEWER_PROBE = {
  ...STALE_PROBE,
  status: "newer" as const,
  tools: [{ tool: "claude", workspaceVersion: "v1.4.0", stale: false, newer: true, missing: false }],
};

function fakeInstructionWorkspace(over: Partial<WorkspaceAdapter> = {}) {
  return {
    openProject: vi.fn().mockResolvedValue({ status: "project", root: "A", name: "a" }),
    initProject: vi.fn(),
    adoptProject: vi.fn(),
    startupDir: vi.fn().mockRejectedValue("none"),
    projectStats: vi.fn().mockResolvedValue({ pendingWrapUp: 0 }),
    probeAssets: vi.fn().mockResolvedValue(STALE_PROBE),
    updateAssets: vi.fn().mockResolvedValue({ migrated: { movedFolder: false, renamed: 0 } }),
    watchWorkspace: vi.fn().mockResolvedValue(undefined),
    pickFolder: vi.fn().mockResolvedValue(null),
    saveRecentProjects: vi.fn().mockResolvedValue(undefined),
    ...over,
  } as unknown as WorkspaceAdapter;
}

/** 以單一 local session 預置 store 並注入 workspace 探測面。 */
function storeWithAssetProbe(ws: WorkspaceAdapter, ds = fakeDataSource()) {
  const store = trackedAppStore({
    createSession: (root, name) => fakeSession(ds, root, name),
    workspace: ws,
  });
  const session = fakeSession(ds);
  store.setState({
    tabs: [{ locator: session.locator, name: session.descriptor.name }],
    sessions: { [session.id]: session },
    activeKey: session.id,
  });
  return store;
}

describe("監看重掛（rearmWatch）", () => {
  // worktree 增減會改變監看拓撲（副本 change 目錄、.git/worktrees 登記簿）；
  // workspace-changed 後由前端順手重掛，Rust 端目標集合不變時沿用原監看。
  it("活躍 local session → 對其 root 重掛監看", async () => {
    const ws = fakeInstructionWorkspace();
    const store = storeWithAssetProbe(ws);
    await store.getState().rearmWatch();
    expect(ws.watchWorkspace).toHaveBeenCalledWith("A");
  });

  it("無活躍 session → 不動", async () => {
    const ws = fakeInstructionWorkspace();
    const store = trackedAppStore({
      createSession: (root, name) => fakeSession(fakeDataSource(), root, name),
      workspace: ws,
    });
    await store.getState().rearmWatch();
    expect(ws.watchWorkspace).not.toHaveBeenCalled();
  });

  it("活躍 session 非 local → 不動", async () => {
    const ws = fakeInstructionWorkspace();
    const store = storeWithAssetProbe(ws);
    const remote = {
      ...fakeSession(fakeDataSource(), "R", "r"),
      id: "remote:R",
      locator: { kind: "remote", server: "s", projectKey: "p", repoKey: "r" },
    } as unknown as WorkspaceSession;
    store.setState({ sessions: { [remote.id]: remote }, activeKey: remote.id });
    await store.getState().rearmWatch();
    expect(ws.watchWorkspace).not.toHaveBeenCalled();
  });
});

describe("指令檔過期提示的顯示裁決", () => {
  beforeEach(() => {
    localStorage.removeItem("speclink.assetSkips");
  });

  it("過期且未略過：以更新語意提示並帶差異檔數", async () => {
    const store = storeWithAssetProbe(fakeInstructionWorkspace());
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toEqual({
      kind: "stale",
      fileCount: 2,
      version: "v1.3.0",
      projectVersion: "v0.9.0",
      migration: { state: "none" },
    });
  });

  it("缺失且未略過：以安裝語意提示", async () => {
    const store = storeWithAssetProbe(
      fakeInstructionWorkspace({ probeAssets: vi.fn().mockResolvedValue(MISSING_PROBE) }),
    );
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())?.kind).toBe("missing");
    // 從未安裝：tools 全無標記版號，確認框第一列顯示「—」的依據。
    expect(selectAssetPrompt(store.getState())?.projectVersion).toBeNull();
  });

  it("保留現狀後同版不再提示，且不寫入專案內任何檔案", async () => {
    const ws = fakeInstructionWorkspace();
    const store = storeWithAssetProbe(ws);
    await store.getState().refreshAssetPrompt();
    store.getState().dismissAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();

    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();
    expect(ws.updateAssets).not.toHaveBeenCalled();
  });

  it("領先引擎且未略過：以較新語意提示並帶差異檔數", async () => {
    const store = storeWithAssetProbe(
      fakeInstructionWorkspace({ probeAssets: vi.fn().mockResolvedValue(NEWER_PROBE) }),
    );
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toEqual({
      kind: "newer",
      fileCount: 2,
      version: "v1.3.0",
      projectVersion: "v1.4.0",
      migration: { state: "none" },
    });
  });

  it("較新態的保留現狀與過期共用同一略過記憶", async () => {
    const store = storeWithAssetProbe(
      fakeInstructionWorkspace({ probeAssets: vi.fn().mockResolvedValue(NEWER_PROBE) }),
    );
    await store.getState().refreshAssetPrompt();
    store.getState().dismissAssetPrompt();
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();
  });

  it("缺失態的保留現狀與過期共用同一略過記憶", async () => {
    const store = storeWithAssetProbe(
      fakeInstructionWorkspace({ probeAssets: vi.fn().mockResolvedValue(MISSING_PROBE) }),
    );
    await store.getState().refreshAssetPrompt();
    store.getState().dismissAssetPrompt();
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();
  });

  it("已略過舊版、產物層版號變動後重新提示", async () => {
    const probe = vi.fn().mockResolvedValue(STALE_PROBE);
    const store = storeWithAssetProbe(fakeInstructionWorkspace({ probeAssets: probe }));
    await store.getState().refreshAssetPrompt();
    store.getState().dismissAssetPrompt();

    probe.mockResolvedValue({ ...STALE_PROBE, currentVersion: "v1.4.0" });
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())?.version).toBe("v1.4.0");
  });

  it("無法判定：不提示且不記入略過（後續判過期仍提示）", async () => {
    const probe = vi.fn().mockResolvedValue({
      status: "unknown",
      currentVersion: "v1.3.0",
      tools: [],
      differingFiles: [],
    });
    const store = storeWithAssetProbe(fakeInstructionWorkspace({ probeAssets: probe }));
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();
    expect(localStorage.getItem("speclink.assetSkips")).toBeNull();

    probe.mockResolvedValue(STALE_PROBE);
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())?.kind).toBe("stale");
  });

  it("現版：不提示", async () => {
    const store = storeWithAssetProbe(
      fakeInstructionWorkspace({
        probeAssets: vi.fn().mockResolvedValue({
          status: "current",
          currentVersion: "v1.3.0",
          tools: [],
          differingFiles: [],
          migration: { state: "none" as const },
        }),
      }),
    );
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();
  });

  it("沒有 checkout 的 remote 分頁不執行探測", async () => {
    const ws = fakeInstructionWorkspace();
    const ds = fakeDataSource();
    const store = trackedAppStore({
      createSession: () => {
        throw new Error("remote 分頁不建 local session");
      },
      workspace: ws,
    });
    const remote = remoteSession(ds, "repo-a");
    store.setState({
      tabs: [{ locator: remote.locator, name: remote.descriptor.name }],
      sessions: { [remote.id]: remote },
      activeKey: remote.id,
    });

    await store.getState().refreshAssetPrompt();
    expect(ws.probeAssets).not.toHaveBeenCalled();
    expect(selectAssetPrompt(store.getState())).toBeNull();
  });

  it("更新成功：整套再生後重查，提示消失", async () => {
    const probe = vi.fn().mockResolvedValue(STALE_PROBE);
    const ws = fakeInstructionWorkspace({ probeAssets: probe });
    const store = storeWithAssetProbe(ws);
    await store.getState().refreshAssetPrompt();

    probe.mockResolvedValue({
      status: "current",
      currentVersion: "v1.3.0",
      tools: [],
      differingFiles: [],
      migration: { state: "none" as const },
    });
    await store.getState().applyAssetUpdate();

    expect(ws.updateAssets).toHaveBeenCalledWith("A");
    expect(selectAssetPrompt(store.getState())).toBeNull();
    expect(store.getState().assetUpdateError).toBeNull();
  });

  it("更新失敗：錯誤留在提示原位、提示保持可重試", async () => {
    const ws = fakeInstructionWorkspace({
      updateAssets: vi.fn().mockRejectedValue("CLAUDE.md: permission denied"),
    });
    const store = storeWithAssetProbe(ws);
    await store.getState().refreshAssetPrompt();
    await store.getState().applyAssetUpdate();

    expect(store.getState().assetUpdateError).toContain("permission denied");
    expect(selectAssetPrompt(store.getState())).not.toBeNull();
  });

  it("外部 speclink update 後（workspace-changed 重查）提示自然消失", async () => {
    const probe = vi.fn().mockResolvedValue(STALE_PROBE);
    const store = storeWithAssetProbe(fakeInstructionWorkspace({ probeAssets: probe }));
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).not.toBeNull();

    // 使用者於終端跑 speclink update：受管檔成為現版，重查即收合。
    probe.mockResolvedValue({
      status: "current",
      currentVersion: "v1.3.0",
      tools: [],
      differingFiles: [],
      migration: { state: "none" as const },
    });
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();
  });

  // --- 多分頁記憶（desktop-notice-relocation design D1）：探測結果以 locator key 為鍵
  // 保留，assetPrompt 是作用中分頁的派生值；背景分頁的值供圖示列琥珀點用。 ---

  const CURRENT_PROBE = {
    status: "current" as const,
    currentVersion: "v1.3.0",
    tools: [],
    differingFiles: [],
    migration: { state: "none" as const },
  };

  /** 兩個本地分頁 A（作用中）與 B，共用同一個 workspace 探測面。 */
  function storeWithTwoLocalTabs(ws: WorkspaceAdapter) {
    const ds = fakeDataSource();
    const store = trackedAppStore({
      createSession: (root, name) => fakeSession(ds, root, name),
      workspace: ws,
    });
    const a = fakeSession(ds, "A", "a");
    const b = fakeSession(ds, "B", "b");
    store.setState({
      tabs: [
        { locator: a.locator, name: a.descriptor.name },
        { locator: b.locator, name: b.descriptor.name },
      ],
      sessions: { [a.id]: a, [b.id]: b },
      activeKey: a.id,
    });
    return store;
  }

  it("探測後以 locator key 記下結果；projectVersion 取 tools 第一個非 null 的標記版號", async () => {
    const store = storeWithAssetProbe(fakeInstructionWorkspace());
    await store.getState().refreshAssetPrompt();
    expect(store.getState().assetPrompts["local:A"]).toEqual({
      kind: "stale",
      fileCount: 2,
      version: "v1.3.0",
      projectVersion: "v0.9.0",
      migration: { state: "none" },
    });
    expect(selectAssetPrompt(store.getState())).toEqual(store.getState().assetPrompts["local:A"]);
  });

  it("切到另一分頁後原分頁的探測結果保留；作用中提示改為新分頁的值", async () => {
    const probe = vi
      .fn()
      .mockImplementation((root: string) => Promise.resolve(root === "A" ? STALE_PROBE : CURRENT_PROBE));
    const store = storeWithTwoLocalTabs(fakeInstructionWorkspace({ probeAssets: probe }));
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())?.kind).toBe("stale");

    store.setState({ activeKey: "local:B" });
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();
    expect(store.getState().assetPrompts["local:B"]).toBeNull();
    expect(store.getState().assetPrompts["local:A"]?.kind).toBe("stale");
  });

  it("保留現狀只清作用中分頁的記憶，背景分頁的值不受影響", async () => {
    const store = storeWithTwoLocalTabs(fakeInstructionWorkspace());
    await store.getState().refreshAssetPrompt();
    store.setState({ activeKey: "local:B" });
    await store.getState().refreshAssetPrompt();
    expect(store.getState().assetPrompts["local:B"]?.kind).toBe("stale");

    store.getState().dismissAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();
    expect(store.getState().assetPrompts["local:B"]).toBeNull();
    expect(store.getState().assetPrompts["local:A"]?.kind).toBe("stale");
    // 略過記憶以專案路徑為鍵：只記 B，A 下次探測照樣提示。
    expect(JSON.parse(localStorage.getItem("speclink.instructionSkips") ?? "{}")).toEqual({
      B: "v1.3.0",
    });
  });

  it("套用途中切走分頁：完成後重探套用的那個分頁，它的提示收合、另一分頁的記憶不受影響", async () => {
    const update = deferred<{ migrated: { movedFolder: boolean; renamed: number } }>();
    const probe = vi.fn().mockResolvedValue(STALE_PROBE);
    const ws = fakeInstructionWorkspace({ probeAssets: probe, updateAssets: vi.fn(() => update.promise) });
    const store = storeWithTwoLocalTabs(ws);
    await store.getState().refreshAssetPrompt();
    store.setState({ activeKey: "local:B" });
    await store.getState().refreshAssetPrompt();
    store.setState({ activeKey: "local:A" });

    const applying = store.getState().applyAssetUpdate();
    store.setState({ activeKey: "local:B" });
    probe.mockImplementation((root: string) => Promise.resolve(root === "A" ? CURRENT_PROBE : STALE_PROBE));
    update.resolve({ migrated: { movedFolder: false, renamed: 0 } });
    await applying;

    expect(ws.updateAssets).toHaveBeenCalledWith("A");
    expect(probe).toHaveBeenLastCalledWith("A");
    expect(store.getState().assetPrompts["local:A"]).toBeNull();
    expect(store.getState().assetPrompts["local:B"]?.kind).toBe("stale");
    expect(selectAssetPrompt(store.getState())?.kind).toBe("stale");
  });

  it("projectVersion 依狀態挑工具：較新取領先的工具、過期取落後的工具、缺失為 null", () => {
    const tool = (name: string, version: string | null, flags: { stale?: boolean; newer?: boolean; missing?: boolean }) => ({
      tool: name,
      workspaceVersion: version,
      stale: flags.stale ?? false,
      newer: flags.newer ?? false,
      missing: flags.missing ?? false,
    });
    const newer = assetPrompt(
      { ...STALE_PROBE, status: "newer", tools: [tool("claude", "v0.9.0", { stale: true }), tool("codex", "v1.4.0", { newer: true })] },
      "A",
      {},
    );
    expect(newer?.projectVersion).toBe("v1.4.0");
    const stale = assetPrompt(
      { ...STALE_PROBE, status: "stale", tools: [tool("codex", "v1.3.0", {}), tool("claude", "v0.9.0", { stale: true })] },
      "A",
      {},
    );
    expect(stale?.projectVersion).toBe("v0.9.0");
    const missing = assetPrompt(
      { ...STALE_PROBE, status: "missing", tools: [tool("claude", "v1.3.0", {}), tool("codex", null, { missing: true })] },
      "A",
      {},
    );
    expect(missing?.projectVersion).toBeNull();
  });
});

// --- remote 專案的技能檔提示：基準是 Server 提供的技能（remote-skill-delivery D6） ---

describe("remote 專案的技能檔提示", () => {
  const SKIPS = "speclink.instructionSkips";
  const CURRENT = { ...REMOTE_STALE_PROBE, status: "current" as const, differingFiles: [] };

  beforeEach(() => {
    localStorage.removeItem(SKIPS);
  });

  function remoteWorkspace(over: Partial<WorkspaceAdapter> = {}) {
    return fakeInstructionWorkspace({
      probeRemoteAssets: vi.fn().mockResolvedValue(REMOTE_STALE_PROBE),
      updateRemoteAssets: vi.fn().mockResolvedValue({ migrated: { movedFolder: false, renamed: 0 } }),
      ...over,
    });
  }

  /** 有 checkout 的 remote 分頁（remote:c1/demo/backend）為作用中的 store。 */
  function storeWithRemoteCheckout(ws: WorkspaceAdapter) {
    const locator = {
      kind: "remote" as const,
      connectionId: "c1",
      projectId: "demo",
      repoId: "backend",
      checkoutRoot: "/work/demo",
    };
    const remote: WorkspaceSession = { ...remoteSession(fakeDataSource(), "backend"), locator };
    const store = trackedAppStore({
      createSession: () => {
        throw new Error("remote 分頁不建 local session");
      },
      workspace: ws,
    });
    store.setState({
      tabs: [{ locator: remote.locator, name: remote.descriptor.name }],
      sessions: { [remote.id]: remote },
      activeKey: remote.id,
    });
    return store;
  }

  it("有 checkout：向 Server 探測，和 Server 不同時提示", async () => {
    const ws = remoteWorkspace();
    const store = storeWithRemoteCheckout(ws);
    await store.getState().refreshAssetPrompt();
    expect(ws.probeRemoteAssets).toHaveBeenCalledWith(REMOTE_CHECKOUT);
    expect(ws.probeAssets).not.toHaveBeenCalled();
    expect(selectAssetPrompt(store.getState())).toEqual({
      kind: "stale",
      fileCount: 1,
      version: "v1.58.0",
      projectVersion: "v1.56.0",
      migration: { state: "none" },
      server: { appVersion: "v1.57.0", appOlder: false },
    });
  });

  it("Server 沒有提供技能：沒有提示，也沒有略過被記下", async () => {
    const store = storeWithRemoteCheckout(remoteWorkspace({ probeRemoteAssets: vi.fn().mockResolvedValue(null) }));
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();
    store.getState().dismissAssetPrompt();
    expect(localStorage.getItem(SKIPS)).toBeNull();
  });

  it("探測失敗（連不上）：沒有提示、沒有略過；連線恢復後下一次探測照常", async () => {
    const probe = vi.fn().mockRejectedValue("server unreachable");
    const store = storeWithRemoteCheckout(remoteWorkspace({ probeRemoteAssets: probe }));
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();
    expect(localStorage.getItem(SKIPS)).toBeNull();

    probe.mockResolvedValue(REMOTE_STALE_PROBE);
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())?.kind).toBe("stale");
  });

  it("更新：向 Server 取技能寫進 checkout，重查後提示消失", async () => {
    const probe = vi.fn().mockResolvedValue(REMOTE_STALE_PROBE);
    const ws = remoteWorkspace({ probeRemoteAssets: probe });
    const store = storeWithRemoteCheckout(ws);
    await store.getState().refreshAssetPrompt();

    probe.mockResolvedValue(CURRENT);
    await store.getState().applyAssetUpdate();
    expect(ws.updateRemoteAssets).toHaveBeenCalledWith(REMOTE_CHECKOUT);
    expect(ws.updateAssets).not.toHaveBeenCalled();
    expect(selectAssetPrompt(store.getState())).toBeNull();
    expect(store.getState().assetUpdateError).toBeNull();
    expect(store.getState().assetMigrated).toBeNull();
  });

  it("更新失敗：錯誤留在提示原位、可重試", async () => {
    const ws = remoteWorkspace({ updateRemoteAssets: vi.fn().mockRejectedValue("server unavailable") });
    const store = storeWithRemoteCheckout(ws);
    await store.getState().refreshAssetPrompt();
    await store.getState().applyAssetUpdate();
    expect(store.getState().assetUpdateError).toContain("server unavailable");
    expect(store.getState().assetUpdating).toBe(false);
    expect(selectAssetPrompt(store.getState())?.kind).toBe("stale");
  });

  // design D8：有 checkout 的 remote 分頁監看 checkout 的技能檔，不監看規格資料夾。
  it("監看重掛：有 checkout 的 remote 分頁掛 checkout 的監看，不掛本機的監看", async () => {
    const ws = remoteWorkspace({ watchCheckoutSkills: vi.fn().mockResolvedValue(undefined) });
    const store = storeWithRemoteCheckout(ws);
    await store.getState().rearmWatch();
    expect(ws.watchCheckoutSkills).toHaveBeenCalledWith("/work/demo");
    expect(ws.watchWorkspace).not.toHaveBeenCalled();
  });

  it("監看重掛：checkout 的監看掛不上時不拋錯（降級為沒有自動重新探測）", async () => {
    const ws = remoteWorkspace({ watchCheckoutSkills: vi.fn().mockRejectedValue("watch unavailable") });
    const store = storeWithRemoteCheckout(ws);
    await expect(store.getState().rearmWatch()).resolves.toBeUndefined();
  });

  it("監看重掛：沒有 checkout 的 remote 分頁什麼都不掛", async () => {
    const ws = remoteWorkspace({ watchCheckoutSkills: vi.fn().mockResolvedValue(undefined) });
    const remote = remoteSession(fakeDataSource(), "backend");
    const store = trackedAppStore({
      createSession: () => {
        throw new Error("remote 分頁不建 local session");
      },
      workspace: ws,
    });
    store.setState({
      tabs: [{ locator: remote.locator, name: remote.descriptor.name }],
      sessions: { [remote.id]: remote },
      activeKey: remote.id,
    });
    await store.getState().rearmWatch();
    expect(ws.watchCheckoutSkills).not.toHaveBeenCalled();
    expect(ws.watchWorkspace).not.toHaveBeenCalled();
  });

  it("保留現狀：以專案與 Server 的版本記下；同一版不再提示，Server 換版後再出現", async () => {
    const probe = vi.fn().mockResolvedValue(REMOTE_STALE_PROBE);
    const store = storeWithRemoteCheckout(remoteWorkspace({ probeRemoteAssets: probe }));
    await store.getState().refreshAssetPrompt();
    store.getState().dismissAssetPrompt();
    expect(JSON.parse(localStorage.getItem(SKIPS) ?? "{}")).toEqual({ "remote:c1/demo/backend": "v1.58.0" });
    expect(selectAssetPrompt(store.getState())).toBeNull();

    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())).toBeNull();

    probe.mockResolvedValue({ ...REMOTE_STALE_PROBE, serverVersion: "v1.59.0" });
    await store.getState().refreshAssetPrompt();
    expect(selectAssetPrompt(store.getState())?.version).toBe("v1.59.0");
  });
});

// --- 技能檔提示承載規格資料夾遷移（desktop-spec-dir-migration design D2） ---

const PENDING_PROBE = {
  ...STALE_PROBE,
  migration: { state: "pending" as const, folder: "openspec", metaFiles: 4 },
};
const SETTLED_PROBE = {
  status: "current" as const,
  currentVersion: "v1.3.0",
  tools: [],
  differingFiles: [],
  migration: { state: "none" as const },
};
const DEFERRED_MIGRATION = {
  state: "deferred" as const,
  folder: "openspec",
  reason: "otherWorktrees" as const,
  worktrees: ["/work/side"],
};

describe("技能檔提示承載規格資料夾遷移", () => {
  beforeEach(() => {
    localStorage.removeItem("speclink.assetSkips");
    localStorage.removeItem("speclink.instructionSkips");
  });

  it("更新完成且資料夾已改名：記下遷移結果，重掛監看並重新整理", async () => {
    const probe = vi.fn().mockResolvedValue(PENDING_PROBE);
    const updateAssets = vi.fn(async () => {
      probe.mockResolvedValue(SETTLED_PROBE);
      return { migrated: { movedFolder: true, renamed: 4 } };
    });
    const ws = fakeInstructionWorkspace({ probeAssets: probe, updateAssets });
    const ds = fakeDataSource();
    const store = storeWithAssetProbe(ws, ds);
    await store.getState().refreshAssetPrompt();

    await store.getState().applyAssetUpdate();

    expect(selectAssetMigrated(store.getState())).toEqual({ key: "local:A", movedFolder: true, renamed: 4 });
    const watch = vi.mocked(ws.watchWorkspace);
    expect(watch).toHaveBeenCalledWith("A");
    expect(watch.mock.invocationCallOrder.at(-1)).toBeGreaterThan(updateAssets.mock.invocationCallOrder[0]);
    // 改名後資料來源讀到的是 speclink/：整批重新整理（討論記錄路徑等跟著換）。
    const listDiscussions = vi.mocked(ds.listDiscussions);
    expect(listDiscussions.mock.invocationCallOrder.at(-1)).toBeGreaterThan(updateAssets.mock.invocationCallOrder[0]);
    expect(selectAssetPrompt(store.getState())).toBeNull();

    store.getState().closeAssetMigrated();
    expect(selectAssetMigrated(store.getState())).toBeNull();
  });

  it("更新途中切走分頁：完成態屬於套用的分頁，切回來才顯示", async () => {
    const update = deferred<{ migrated: { movedFolder: boolean; renamed: number } }>();
    const probe = vi.fn().mockResolvedValue(PENDING_PROBE);
    const store = storeWithAssetProbe(fakeInstructionWorkspace({ probeAssets: probe, updateAssets: vi.fn(() => update.promise) }));
    await store.getState().refreshAssetPrompt();

    const applying = store.getState().applyAssetUpdate();
    store.setState({ activeKey: "local:B" });
    update.resolve({ migrated: { movedFolder: true, renamed: 4 } });
    await applying;

    expect(selectAssetMigrated(store.getState())).toBeNull();
    store.setState({ activeKey: "local:A" });
    expect(selectAssetMigrated(store.getState())).toMatchObject({ key: "local:A", movedFolder: true });
  });

  it("按下前的重探失敗：錯誤留在對話框，不更新", async () => {
    const probe = vi.fn().mockResolvedValue(PENDING_PROBE);
    const ws = fakeInstructionWorkspace({ probeAssets: probe });
    const store = storeWithAssetProbe(ws);
    await store.getState().refreshAssetPrompt();

    probe.mockRejectedValue("probe failed");
    await store.getState().applyAssetUpdate();

    expect(ws.updateAssets).not.toHaveBeenCalled();
    expect(store.getState().assetUpdateError).toContain("probe failed");
    expect(store.getState().assetUpdating).toBe(false);
    expect(selectAssetPrompt(store.getState())?.migration).toEqual(PENDING_PROBE.migration);
  });

  it("更新失敗：錯誤原樣留在對話框，監看照樣重掛", async () => {
    const message = "cannot move openspec/ to speclink/ — nothing was moved";
    const ws = fakeInstructionWorkspace({
      probeAssets: vi.fn().mockResolvedValue(PENDING_PROBE),
      updateAssets: vi.fn().mockRejectedValue(message),
    });
    const store = storeWithAssetProbe(ws);
    await store.getState().refreshAssetPrompt();
    vi.mocked(ws.watchWorkspace).mockClear();

    await store.getState().applyAssetUpdate();

    expect(store.getState().assetUpdateError).toBe(message);
    expect(selectAssetMigrated(store.getState())).toBeNull();
    expect(ws.watchWorkspace).toHaveBeenCalledWith("A");
  });

  it("暫緩時按更新：只更新技能檔，沒有遷移結果；技能檔成為現版後暫緩不再提示", async () => {
    const probe = vi.fn().mockResolvedValue({ ...STALE_PROBE, migration: DEFERRED_MIGRATION });
    const updateAssets = vi.fn(async () => {
      probe.mockResolvedValue({ ...SETTLED_PROBE, migration: DEFERRED_MIGRATION });
      return { migrated: { movedFolder: false, renamed: 0 } };
    });
    const store = storeWithAssetProbe(fakeInstructionWorkspace({ probeAssets: probe, updateAssets }));
    await store.getState().refreshAssetPrompt();

    await store.getState().applyAssetUpdate();

    expect(updateAssets).toHaveBeenCalledWith("A");
    expect(selectAssetMigrated(store.getState())).toBeNull();
    expect(selectAssetPrompt(store.getState())).toBeNull();
  });

  it("對話框寫著暫緩、按下前已可遷移：不執行更新，改顯示最新內容", async () => {
    const probe = vi.fn().mockResolvedValue({ ...STALE_PROBE, migration: DEFERRED_MIGRATION });
    const ws = fakeInstructionWorkspace({ probeAssets: probe });
    const store = storeWithAssetProbe(ws);
    await store.getState().refreshAssetPrompt();

    probe.mockResolvedValue(PENDING_PROBE);
    await store.getState().applyAssetUpdate();

    expect(ws.updateAssets).not.toHaveBeenCalled();
    expect(selectAssetPrompt(store.getState())?.migration).toEqual(PENDING_PROBE.migration);
    expect(store.getState().assetUpdating).toBe(false);
  });

  it("remote 分頁沒有遷移提示", async () => {
    const ws = fakeInstructionWorkspace({ probeAssets: vi.fn().mockResolvedValue(PENDING_PROBE) });
    const store = trackedAppStore({
      createSession: () => {
        throw new Error("remote 分頁不建 local session");
      },
      workspace: ws,
    });
    const remote = remoteSession(fakeDataSource(), "repo-a");
    store.setState({
      tabs: [{ locator: remote.locator, name: remote.descriptor.name }],
      sessions: { [remote.id]: remote },
      activeKey: remote.id,
    });

    await store.getState().refreshAssetPrompt();
    expect(ws.probeAssets).not.toHaveBeenCalled();
    expect(selectAssetPrompt(store.getState())).toBeNull();
  });
});

// --- 背景檢查發現新版本的 toast（desktop-app「背景檢查的 toast 只發一次」；design D4） ---

describe("背景檢查發現新版本的 toast", () => {
  type ToastOptions = { id?: string; action?: { label: string; onClick: () => void } };
  function updaterStore(versions: string[]) {
    const check = vi.fn();
    for (const version of versions) {
      check.mockResolvedValueOnce({
        version,
        download: vi.fn(() => new Promise<void>(() => {})), // 停在下載中，供「取消」回閒置
        install: vi.fn(),
      });
    }
    return trackedAppStore({ createSession: vi.fn() as never, updater: { check, relaunch: vi.fn() } });
  }

  it("背景檢查發現新版本：toast 一次（含版號、固定 id）；「查看」進設定頁並聚焦軟體更新卡", async () => {
    const store = updaterStore(["0.5.1"]);
    await store.getState().checkForUpdates(false);
    expect(store.getState().updater).toEqual({ phase: "available", version: "0.5.1" });
    expect(toastFn).toHaveBeenCalledTimes(1);
    const [message, options] = toastFn.mock.calls[0] as [string, ToastOptions];
    expect(message).toContain("0.5.1");
    expect(options.id).toBe("updater-available");
    expect(options.action?.label).toBe("查看");
    options.action?.onClick();
    expect(store.getState().boardView).toBe("settings");
    expect(store.getState().focusUpdater).toBe(true);
  });

  it("Scenario「背景檢查的 toast 只發一次」：下載後取消回閒置，一小時後前景重檢回報同版本不再發；換了版本才再發", async () => {
    const store = updaterStore(["0.5.1", "0.5.1", "0.5.2"]);
    await store.getState().checkForUpdates(false);
    expect(toastFn).toHaveBeenCalledTimes(1);
    // 待同意時前景重檢被擋（提示留到使用者處置）；取消下載回閒置後才會重檢。
    void store.getState().acceptUpdate();
    store.getState().dismissUpdate();
    expect(store.getState().updater).toEqual({ phase: "idle" });

    await store.getState().recheckOnFocus(Date.now() + 60 * 60 * 1000);
    expect(store.getState().updater).toEqual({ phase: "available", version: "0.5.1" });
    expect(toastFn).toHaveBeenCalledTimes(1);

    void store.getState().acceptUpdate();
    store.getState().dismissUpdate();
    await store.getState().recheckOnFocus(Date.now() + 2 * 60 * 60 * 1000);
    expect(toastFn).toHaveBeenCalledTimes(2);
    expect((toastFn.mock.calls[1] as [string])[0]).toContain("0.5.2");
  });

  it("手動檢查不發 toast：結果以卡內行內文字呈現", async () => {
    const store = updaterStore(["0.5.1"]);
    await store.getState().checkForUpdates(true);
    expect(store.getState().updater).toEqual({ phase: "available", version: "0.5.1" });
    expect(toastFn).not.toHaveBeenCalled();
  });
});

// --- 版本更新的取消（desktop-app「取消下載回到閒置」；desktop-notice-relocation design D3） ---

describe("取消下載", () => {
  function pendingUpdate(version: string) {
    const download = deferred<void>();
    return {
      download,
      pending: { version, download: vi.fn(() => download.promise), install: vi.fn().mockResolvedValue(undefined) },
    };
  }

  it("取消後下載完成：不安裝、不進 restartPending，狀態留在閒置", async () => {
    const first = pendingUpdate("0.2.0");
    const store = trackedAppStore({
      createSession: vi.fn() as never,
      updater: { check: vi.fn().mockResolvedValue(first.pending), relaunch: vi.fn() },
    });
    await store.getState().checkForUpdates(false);
    const accepting = store.getState().acceptUpdate();
    expect(store.getState().updater).toEqual({ phase: "downloading", version: "0.2.0" });

    store.getState().dismissUpdate();
    expect(store.getState().updater).toEqual({ phase: "idle" });

    first.download.resolve();
    await accepting;
    expect(first.pending.install).not.toHaveBeenCalled();
    expect(store.getState().updater).toEqual({ phase: "idle" });
  });

  it("取消後重新檢查並再次下載：舊下載晚到完成不推進新下載、也不安裝舊包", async () => {
    const first = pendingUpdate("0.2.0");
    const second = pendingUpdate("0.2.0");
    const store = trackedAppStore({
      createSession: vi.fn() as never,
      updater: {
        check: vi.fn().mockResolvedValueOnce(first.pending).mockResolvedValueOnce(second.pending),
        relaunch: vi.fn(),
      },
    });
    await store.getState().checkForUpdates(false);
    const firstAccept = store.getState().acceptUpdate();
    store.getState().dismissUpdate();
    await store.getState().checkForUpdates(true);
    const secondAccept = store.getState().acceptUpdate();
    expect(store.getState().updater).toEqual({ phase: "downloading", version: "0.2.0" });

    first.download.resolve();
    await firstAccept;
    expect(first.pending.install).not.toHaveBeenCalled();
    expect(store.getState().updater).toEqual({ phase: "downloading", version: "0.2.0" });

    second.download.resolve();
    await secondAccept;
    expect(second.pending.install).toHaveBeenCalledTimes(1);
    expect(store.getState().updater).toEqual({ phase: "restartPending", version: "0.2.0" });
  });

  it("取消後重新檢查：舊下載晚到失敗不轉錯誤、不清掉新的待更新項（「下載」仍可用）", async () => {
    const first = pendingUpdate("0.2.0");
    const second = pendingUpdate("0.2.0");
    const store = trackedAppStore({
      createSession: vi.fn() as never,
      updater: {
        check: vi.fn().mockResolvedValueOnce(first.pending).mockResolvedValueOnce(second.pending),
        relaunch: vi.fn(),
      },
    });
    await store.getState().checkForUpdates(false);
    const firstAccept = store.getState().acceptUpdate();
    store.getState().dismissUpdate();
    await store.getState().checkForUpdates(true);
    expect(store.getState().updater).toEqual({ phase: "available", version: "0.2.0" });

    first.download.reject(new Error("network"));
    await firstAccept;
    expect(store.getState().updater).toEqual({ phase: "available", version: "0.2.0" });

    void store.getState().acceptUpdate();
    expect(second.pending.download).toHaveBeenCalledTimes(1);
    expect(store.getState().updater).toEqual({ phase: "downloading", version: "0.2.0" });
  });
});

// spec「分頁切換中即時回饋」（design D1）：本地分頁的專案探測擋在翻頁之前，
// 期間 pendingTabKey 指向目標分頁——探測成功翻頁、失敗轉錯誤態，兩條路都清空。
describe("切換中分頁（pendingTabKey）", () => {
  /** 兩個本地分頁（活躍 A、待切 B），B 的探測以 deferred 控制完成時機。 */
  function storeWithTwoLocalTabs(probe: Promise<unknown>) {
    const ds = fakeDataSource();
    const ws = fakeInstructionWorkspace({
      openProject: vi.fn().mockReturnValue(probe),
    } as Partial<WorkspaceAdapter>);
    const store = trackedAppStore({
      createSession: (root, name) => fakeSession(ds, root, name),
      workspace: ws,
    });
    const a = fakeSession(ds, "A", "a");
    const b = fakeSession(ds, "B", "b");
    store.setState({
      tabs: [
        { locator: a.locator, name: a.descriptor.name },
        { locator: b.locator, name: b.descriptor.name },
      ],
      sessions: { [a.id]: a },
      activeKey: a.id,
    });
    return { store, ws, keyB: b.id };
  }

  it("初值為 null", () => {
    const store = storeWithAssetProbe(fakeInstructionWorkspace());
    expect(store.getState().pendingTabKey).toBeNull();
  });

  it("探測進行中 → 指向目標分頁，活躍分頁不變", async () => {
    const d = deferred<unknown>();
    const { store, keyB } = storeWithTwoLocalTabs(d.promise);
    const activeBefore = store.getState().activeKey;
    const activation = store.getState().activateTab(keyB);
    expect(store.getState().pendingTabKey).toBe(keyB);
    expect(store.getState().activeKey).toBe(activeBefore);
    d.resolve({ status: "project", root: "B", name: "b" });
    await activation;
  });

  it("探測成功翻頁後 → 清為 null", async () => {
    const d = deferred<unknown>();
    const { store, keyB } = storeWithTwoLocalTabs(d.promise);
    const activation = store.getState().activateTab(keyB);
    d.resolve({ status: "project", root: "B", name: "b" });
    await activation;
    expect(store.getState().pendingTabKey).toBeNull();
    expect(store.getState().activeKey).toBe(keyB);
  });

  // spec「探測成功後切頁」：spinner 只涵蓋探測本身。翻頁後的整批載入由 skeleton
  // 承擔——兩者並存會讓已切換完成的分頁持續掛「正在切換」。
  it("探測完成即清除 → 後續整批載入期間不再掛切換中", async () => {
    const probe = deferred<unknown>();
    const load = deferred<ChangeListPayload>();
    const ds = fakeDataSource({ listChanges: vi.fn(() => load.promise) });
    const ws = fakeInstructionWorkspace({
      openProject: vi.fn().mockReturnValue(probe.promise),
    } as Partial<WorkspaceAdapter>);
    const store = trackedAppStore({
      createSession: (root, name) => fakeSession(ds, root, name),
      workspace: ws,
    });
    const a = fakeSession(ds, "A", "a");
    const b = fakeSession(ds, "B", "b");
    store.setState({
      tabs: [
        { locator: a.locator, name: a.descriptor.name },
        { locator: b.locator, name: b.descriptor.name },
      ],
      sessions: { [a.id]: a },
      activeKey: a.id,
    });

    const activation = store.getState().activateTab(b.id);
    probe.resolve({ status: "project", root: "B", name: "b" });
    // 讓 enterProject 推進到整批載入的 await（清單仍未回）。
    await new Promise((r) => setTimeout(r, 0));

    expect(store.getState().activeKey).toBe(b.id);
    expect(store.getState().loaded).toBe(false);
    expect(store.getState().pendingTabKey).toBeNull();

    load.resolve(changeList([]));
    await activation;
  });

  it("探測回非專案 → 清為 null，分頁錯誤照舊寫入", async () => {
    const d = deferred<unknown>();
    const { store, keyB } = storeWithTwoLocalTabs(d.promise);
    const activation = store.getState().activateTab(keyB);
    d.resolve({ status: "uninitialized", dir: "B" });
    await activation;
    expect(store.getState().pendingTabKey).toBeNull();
    expect(store.getState().tabErrors[keyB]).toBeTruthy();
    expect(store.getState().activeKey).not.toBe(keyB);
  });

  it("探測上拋 → 清為 null，分頁錯誤照舊寫入", async () => {
    const d = deferred<unknown>();
    const { store, keyB } = storeWithTwoLocalTabs(d.promise);
    const activation = store.getState().activateTab(keyB);
    d.reject("boom");
    await activation;
    expect(store.getState().pendingTabKey).toBeNull();
    expect(store.getState().tabErrors[keyB]).toBeTruthy();
  });

  // 翻頁階段拋錯仍須轉分頁錯誤態——不得因 spinner 清除時機的重構而變成未處理的
  // rejection（呼叫端多為 void activateTab(...)，逸出即靜默）。
  it("翻頁階段拋錯 → 轉分頁錯誤態，不逸出", async () => {
    const ds = fakeDataSource();
    const ws = fakeInstructionWorkspace({
      openProject: vi.fn().mockResolvedValue({ status: "project", root: "B", name: "b" }),
    } as Partial<WorkspaceAdapter>);
    const store = trackedAppStore({
      createSession: () => {
        throw new Error("翻頁失敗");
      },
      workspace: ws,
    });
    const a = fakeSession(ds, "A", "a");
    const b = fakeSession(ds, "B", "b");
    store.setState({
      tabs: [
        { locator: a.locator, name: a.descriptor.name },
        { locator: b.locator, name: b.descriptor.name },
      ],
      sessions: { [a.id]: a },
      activeKey: a.id,
    });

    await expect(store.getState().activateTab(b.id)).resolves.toBeUndefined();
    expect(store.getState().tabErrors[b.id]).toBeTruthy();
    expect(store.getState().pendingTabKey).toBeNull();
  });

  // 快速連點兩個分頁：先發的收尾不得清掉後發的標記，否則後發切換全程無回饋。
  it("先發切換收尾 → 不清掉後發切換的標記", async () => {
    const first = deferred<unknown>();
    const second = deferred<unknown>();
    const ds = fakeDataSource();
    const ws = fakeInstructionWorkspace({
      openProject: vi
        .fn()
        .mockReturnValueOnce(first.promise)
        .mockReturnValueOnce(second.promise),
    } as Partial<WorkspaceAdapter>);
    const store = trackedAppStore({
      createSession: (root, name) => fakeSession(ds, root, name),
      workspace: ws,
    });
    const a = fakeSession(ds, "A", "a");
    const b = fakeSession(ds, "B", "b");
    const c = fakeSession(ds, "C", "c");
    store.setState({
      tabs: [
        { locator: a.locator, name: a.descriptor.name },
        { locator: b.locator, name: b.descriptor.name },
        { locator: c.locator, name: c.descriptor.name },
      ],
      sessions: { [a.id]: a },
      activeKey: a.id,
    });

    const toB = store.getState().activateTab(b.id);
    const toC = store.getState().activateTab(c.id);
    expect(store.getState().pendingTabKey).toBe(c.id);

    first.reject("B 探測失敗");
    await toB;
    // B 的收尾走完，標記仍指向 C——C 的切換還在進行中。
    expect(store.getState().pendingTabKey).toBe(c.id);

    second.resolve({ status: "project", root: "C", name: "c" });
    await toC;
    expect(store.getState().pendingTabKey).toBeNull();
  });
});

// 骨架的終止條件是 loadingActive，不是 loaded：讀不到不等於「確認是空的」，
// 所以失敗時 loaded 維持 false，但在途計數必須歸零讓骨架收掉。
describe("整批載入的進行中旗標", () => {
  it("載入進行中 → loadingActive 為 true；完成後落回 false", async () => {
    const d = deferred<ChangeListPayload>();
    const store = storeWith(fakeDataSource({ listChanges: vi.fn(() => d.promise) }));
    const pending = store.getState().refresh();
    expect(store.getState().loadingActive).toBe(true);
    d.resolve(changeList([]));
    await pending;
    expect(store.getState().loadingActive).toBe(false);
    expect(store.getState().loaded).toBe(true);
  });

  it("首訪無快取且讀取失敗 → loadingActive 落回 false，loaded 維持 false", async () => {
    const store = storeWith(
      fakeDataSource({ listChanges: vi.fn().mockRejectedValue(new Error("offline")) }),
    );
    await store.getState().refresh();
    expect(store.getState().loadingActive).toBe(false);
    expect(store.getState().loaded).toBe(false);
  });

  it("已有快取時讀取失敗 → 沿用最後一次成功快照，不覆蓋", async () => {
    const listChanges = vi
      .fn()
      .mockResolvedValue(changeList([{ name: "kept", status: "in-progress", totalTasks: 1, completedTasks: 0 }]));
    const store = storeWith(fakeDataSource({ listChanges }));
    await store.getState().refresh();
    expect(store.getState().changes.map((c) => c.name)).toEqual(["kept"]);

    listChanges.mockRejectedValue(new Error("offline"));
    await store.getState().refresh();
    expect(store.getState().changes.map((c) => c.name)).toEqual(["kept"]);
    expect(store.getState().loaded).toBe(true);
  });
});

// 讀不到 ≠ 確認是空的：首訪失敗要留下終態記號，看板與面板才能顯示「載入失敗」
// 而不是與真空 workspace 同貌的空態。記號隨快照走，切走再切回仍記得。
describe("首訪載入失敗終態", () => {
  it("首訪載入失敗 → loadFailed 為 true、loaded 維持 false", async () => {
    const store = storeWith(
      fakeDataSource({ listChanges: vi.fn().mockRejectedValue(new Error("offline")) }),
    );
    await store.getState().refresh();
    expect(store.getState().loadFailed).toBe(true);
    expect(store.getState().loaded).toBe(false);
  });

  it("失敗後成功載入 → loadFailed 落回 false", async () => {
    const listChanges = vi.fn().mockRejectedValueOnce(new Error("offline")).mockResolvedValue(changeList([]));
    const store = storeWith(fakeDataSource({ listChanges }));
    await store.getState().refresh();
    expect(store.getState().loadFailed).toBe(true);

    await store.getState().refresh();
    expect(store.getState().loadFailed).toBe(false);
    expect(store.getState().loaded).toBe(true);
  });

  it("過期世代的失敗回來 → 不得覆寫後發的成功", async () => {
    const first = deferred<ChangeListPayload>();
    const second = deferred<ChangeListPayload>();
    const listChanges = vi
      .fn()
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    const store = storeWith(fakeDataSource({ listChanges }));

    const p1 = store.getState().refresh();
    const p2 = store.getState().refresh();
    second.resolve(changeList([]));
    await p2;
    first.reject(new Error("offline"));
    await p1;
    expect(store.getState().loadFailed).toBe(false);
    expect(store.getState().loaded).toBe(true);
  });

  it("切走再切回 → 失敗記錄隨快照存續（不重回骨架、不顯示空態）", async () => {
    const gate = deferred<ChangeListPayload>();
    const dsA = fakeDataSource({
      listChanges: vi
        .fn()
        .mockRejectedValueOnce(new Error("offline"))
        .mockReturnValueOnce(gate.promise),
    });
    const a = remoteSession(dsA, "repo-a");
    const b = remoteSession(fakeDataSource(), "repo-b");
    const store = storeWithRemoteSessions(a, b);

    await store.getState().refresh();
    expect(store.getState().loadFailed).toBe(true);

    await store.getState().activateTab(b.id);
    expect(store.getState().loadFailed).toBe(false);

    // 切回 A：重載才剛起跑，此刻的失敗記號來自快照而非這一發的結果。
    const back = store.getState().activateTab(a.id);
    expect(store.getState().loadFailed).toBe(true);
    expect(store.getState().loaded).toBe(false);

    gate.resolve(changeList([]));
    await back;
    expect(store.getState().loadFailed).toBe(false);
  });
});

// loadingActive 由 activeKey 的在途計數導出：計數按 key 記，導出值跟著活躍
// workspace 走。一旦兩者錯位就會卡在 true——那正是骨架永久掛著的老問題復發。
describe("整批載入旗標的記帳邊界", () => {
  it("載入途中關掉該分頁 → 旗標不卡在 true", async () => {
    const d = deferred<ChangeListPayload>();
    const ds = fakeDataSource({ listChanges: vi.fn(() => d.promise) });
    const store = trackedAppStore({ createSession: (root, name) => fakeSession(ds, root, name) });
    const a = fakeSession(ds, "A", "a");
    store.setState({
      tabs: [{ locator: a.locator, name: a.descriptor.name }],
      sessions: { [a.id]: a },
      activeKey: a.id,
    });

    const pending = store.getState().refresh();
    expect(store.getState().loadingActive).toBe(true);
    store.getState().closeTab(a.id);
    d.resolve(changeList([]));
    await pending;
    expect(store.getState().loadingActive).toBe(false);
  });

  it("別的 workspace 的在途載入結束 → 不得清掉現任的旗標", async () => {
    const aLoad = deferred<ChangeListPayload>();
    const bLoad = deferred<ChangeListPayload>();
    const dsA = fakeDataSource({ listChanges: vi.fn(() => aLoad.promise) });
    const dsB = fakeDataSource({ listChanges: vi.fn(() => bLoad.promise) });
    const a = fakeSession(dsA, "A", "a");
    const b = fakeSession(dsB, "B", "b");
    const store = trackedAppStore({ createSession: () => a });
    store.setState({
      tabs: [
        { locator: a.locator, name: a.descriptor.name },
        { locator: b.locator, name: b.descriptor.name },
      ],
      sessions: { [a.id]: a, [b.id]: b },
      activeKey: a.id,
    });

    const aPending = store.getState().refresh();
    // 翻到 B 並起 B 自己的載入：此時畫面上「正在載」的是 B。
    store.setState({ activeKey: b.id, loaded: false });
    const bPending = store.getState().refresh();
    expect(store.getState().loadingActive).toBe(true);

    // A 的在途載入這時才回來——它已不是現任，不得把 B 的旗標收掉。
    aLoad.resolve(changeList([]));
    await aPending;
    expect(store.getState().loadingActive).toBe(true);

    bLoad.resolve(changeList([]));
    await bPending;
    expect(store.getState().loadingActive).toBe(false);
  });

  it("同 key 重疊載入：先發成功回來 → 不得清掉後發在途的旗標", async () => {
    const first = deferred<ChangeListPayload>();
    const second = deferred<ChangeListPayload>();
    const listChanges = vi
      .fn()
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    const store = storeWith(fakeDataSource({ listChanges }));

    const p1 = store.getState().refresh();
    const p2 = store.getState().refresh();
    expect(store.getState().loadingActive).toBe(true);

    // 先發此刻已是過期世代——回來時後發還在載，旗標不得歸零。
    first.resolve(changeList([]));
    await p1;
    expect(store.getState().loadingActive).toBe(true);

    second.resolve(changeList([]));
    await p2;
    expect(store.getState().loadingActive).toBe(false);
  });

  it("同 key 重疊載入：先發失敗 → 不得清掉後發在途的旗標", async () => {
    const first = deferred<ChangeListPayload>();
    const second = deferred<ChangeListPayload>();
    const listChanges = vi
      .fn()
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    const store = storeWith(fakeDataSource({ listChanges }));

    const p1 = store.getState().refresh();
    const p2 = store.getState().refresh();

    first.reject(new Error("offline"));
    await p1;
    expect(store.getState().loadingActive).toBe(true);

    second.resolve(changeList([]));
    await p2;
    expect(store.getState().loadingActive).toBe(false);
  });

  it("開修復頁（後面不接整批載入）→ 不得標載入中", () => {
    const ds = fakeDataSource();
    const a = remoteSession(ds, "repo-a");
    const b = remoteSession(ds, "repo-b");
    const store = storeWithRemoteSessions(a, b);
    store.setState({
      remoteRecovery: { [b.id]: { status: "restoring", failure: null } },
    });

    store.getState().showRemoteWorkspaceRecovery(b.id);
    expect(store.getState().activeKey).toBe(b.id);
    // 這條翻頁路徑不會起整批載入——沒有在途就沒有載入中，入口無須表態。
    expect(store.getState().loadingActive).toBe(false);
  });
});

// 翻頁到首訪 workspace 的那一刻起就算載入中：翻頁入口不再自行表態，改由它
// 同步接上的 refresh() 計數 +1 導出——中間不得有「已翻頁、尚未起載入」的空窗，
// 那個窗口渲染的正是假空態。監看掛載慢時尤其明顯，故以卡住的 watch 把關。
describe("翻頁與載入中標記同批", () => {
  it("翻到首訪 workspace → activeKey 翻轉當下即為載入中", async () => {
    const load = deferred<ChangeListPayload>();
    const ds = fakeDataSource({ listChanges: vi.fn(() => load.promise) });
    let resolveWatch!: () => void;
    const watchGate = new Promise<void>((r) => {
      resolveWatch = r;
    });
    const ws = fakeInstructionWorkspace({
      openProject: vi.fn().mockResolvedValue({ status: "project", root: "B", name: "b" }),
      watchWorkspace: vi.fn(() => watchGate),
    } as Partial<WorkspaceAdapter>);
    const store = trackedAppStore({
      createSession: (root, name) => fakeSession(ds, root, name),
      workspace: ws,
    });
    const a = fakeSession(ds, "A", "a");
    const b = fakeSession(ds, "B", "b");
    store.setState({
      tabs: [
        { locator: a.locator, name: a.descriptor.name },
        { locator: b.locator, name: b.descriptor.name },
      ],
      sessions: { [a.id]: a },
      activeKey: a.id,
    });

    const activation = store.getState().activateTab(b.id);
    // 監看掛載卡住：此刻已翻頁但整批載入尚未開跑——不得出現三訊號全滅的空窗。
    await new Promise((r) => setTimeout(r, 0));
    expect(store.getState().activeKey).toBe(b.id);
    expect(store.getState().loaded).toBe(false);
    expect(store.getState().loadingActive).toBe(true);

    resolveWatch();
    load.resolve(changeList([]));
    await activation;
    expect(store.getState().loadingActive).toBe(false);
  });

  // 首批載入先於監看掛載起跑（消滅空窗）的代價：掛載完成前的檔案變動既無事件
  // 也不在首批結果內。掛載成功後必須補一發整批載入，蓋掉這個靜默過時窗口。
  it("監看掛載完成後補一發整批載入，涵蓋掛載窗口內的變動", async () => {
    const stale: ChangeItem[] = [];
    const fresh: ChangeItem[] = [
      { name: "landed-during-mount", status: "proposed", totalTasks: 0, completedTasks: 0 },
    ];
    const listChanges = vi
      .fn()
      .mockResolvedValueOnce(changeList(stale))
      .mockResolvedValue(changeList(fresh));
    const ds = fakeDataSource({ listChanges });
    let resolveWatch!: () => void;
    const watchGate = new Promise<void>((r) => {
      resolveWatch = r;
    });
    const ws = fakeInstructionWorkspace({
      openProject: vi.fn().mockResolvedValue({ status: "project", root: "B", name: "b" }),
      watchWorkspace: vi.fn(() => watchGate),
    } as Partial<WorkspaceAdapter>);
    const store = trackedAppStore({
      createSession: (root, name) => fakeSession(ds, root, name),
      workspace: ws,
    });
    const b = fakeSession(ds, "B", "b");
    store.setState({
      tabs: [{ locator: b.locator, name: b.descriptor.name }],
      sessions: {},
      activeKey: null,
    });

    const activation = store.getState().activateTab(b.id);
    await new Promise((r) => setTimeout(r, 0));
    // 首批（過時）已在途；此刻監看才掛載完成——窗口內的變動只有補讀看得到。
    resolveWatch();
    await activation;
    expect(listChanges.mock.calls.length).toBeGreaterThanOrEqual(2);
    expect(store.getState().changes.map((c) => c.name)).toEqual(["landed-during-mount"]);
  });
});

describe("認領撞 ownership 衝突的呈現", () => {
  // server 的 409 訊息本身就寫了「誰持有、該去找誰協調」——桌面端必須原樣
  // 轉印。退化成單純「認領失敗」,等於把撞工當下唯一有用的資訊丟掉。
  const HELD =
    "change 'demo' is already claimed by Alice Chen <alice@example.com> — coordinate with them, or ask them to release it";

  it("提示原樣帶出目前持有人與建議動作", async () => {
    const claim = vi.fn().mockRejectedValue(new Error(HELD));
    const store = storeWith(fakeDataSource({ claim }));
    await store.getState().claimChange("desktop-shell-and-browser");

    expect(claim).toHaveBeenCalledWith("desktop-shell-and-browser");
    const [message] = toastError.mock.calls[0] as [string];
    expect(message).toContain("Alice Chen <alice@example.com>");
    expect(message).toContain("coordinate with them");
  });

  it("認領成功不出提示,且重新載入清單", async () => {
    const ds = fakeDataSource({ claim: vi.fn().mockResolvedValue(undefined) });
    const store = storeWith(ds);
    await store.getState().claimChange("desktop-shell-and-browser");
    expect(toastError).not.toHaveBeenCalled();
    expect(ds.listChanges).toHaveBeenCalled();
  });
});

// desktop-manual-page design「手冊頁的外部變更重載沿用既有 watcher 事件」：store 收到
// 帶 root 的檔案變更事件（→ 整批 refresh）且手冊視圖活躍時重取索引；交錯回應以
// 最新為準；不新增監看目標（沿用 refresh 這條路）。
describe("手冊索引的重取（refreshManual）", () => {
  const INDEX: ManualIndex = { present: true, reason: null, pages: [], uncoveredNew: [], malformed: [] };

  it("切到手冊視圖即取索引；之後每次整批 refresh 在手冊視圖活躍時重取，非活躍不取", async () => {
    const ds = fakeDataSource({ listManualPages: vi.fn().mockResolvedValue(INDEX) });
    const store = storeWith(ds);
    await store.getState().refresh();
    expect(ds.listManualPages).not.toHaveBeenCalled();
    expect(store.getState().manual).toBeNull();

    store.getState().setBoardView("manual");
    await vi.waitFor(() => expect(store.getState().manual).toEqual(INDEX));
    expect(ds.listManualPages).toHaveBeenCalledTimes(1);

    // 兩筆假事件（workspace-changed → refresh）。
    await store.getState().refresh();
    await store.getState().refresh();
    expect(ds.listManualPages).toHaveBeenCalledTimes(3);

    store.getState().setBoardView("board");
    await store.getState().refresh();
    expect(ds.listManualPages).toHaveBeenCalledTimes(3);
  });

  it("交錯回應以最新為準：先發後到的索引不得覆蓋後發先到的", async () => {
    const first = deferred<ManualIndex>();
    const second = deferred<ManualIndex>();
    const listManualPages = vi
      .fn()
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    const store = storeWith(fakeDataSource({ listManualPages }));
    store.getState().setBoardView("manual");
    await store.getState().refresh();
    expect(listManualPages).toHaveBeenCalledTimes(2);
    second.resolve({ ...INDEX, uncoveredNew: ["new"] });
    await vi.waitFor(() => expect(store.getState().manual?.uncoveredNew).toEqual(["new"]));
    first.resolve({ ...INDEX, uncoveredNew: ["old"] });
    await new Promise((r) => setTimeout(r, 0));
    expect(store.getState().manual?.uncoveredNew).toEqual(["new"]);
  });

  it("索引讀取失敗：無舊索引時落成尚無手冊的空索引，有舊索引時沿用舊索引", async () => {
    const listManualPages = vi.fn().mockRejectedValueOnce(new Error("io"));
    const store = storeWith(fakeDataSource({ listManualPages }));
    store.getState().setBoardView("manual");
    await vi.waitFor(() => expect(store.getState().manual?.present).toBe(false));
    listManualPages.mockResolvedValueOnce(INDEX).mockRejectedValueOnce(new Error("io"));
    await store.getState().refresh();
    await vi.waitFor(() => expect(store.getState().manual).toEqual(INDEX));
    await store.getState().refresh();
    await new Promise((r) => setTimeout(r, 0));
    expect(store.getState().manual).toEqual(INDEX);
  });

  it("手冊出處開規格抽屜：detailSpec 設定、boardView 維持手冊頁不切頁", () => {
    const store = storeWith(fakeDataSource());
    store.getState().setBoardView("manual");
    store.getState().openSpec("desktop-app");
    expect(store.getState().boardView).toBe("manual");
    expect(store.getState().detailSpec).toBe("desktop-app");
  });
});

// desktop-app「專案層檔案系統動作」（design D5）：成功靜默、失敗 toast；
// remote 無 checkout 時沒有本機目錄，四個動作都不碰檔案系統。
describe("專案層檔案系統動作", () => {
  beforeEach(() => {
    toastError.mockReset();
  });

  function fakeFsActions(): { [K in keyof FsActionsAdapter]: ReturnType<typeof vi.fn> } {
    return {
      reveal: vi.fn().mockResolvedValue(undefined),
      openDefault: vi.fn().mockResolvedValue(undefined),
      openTerminal: vi.fn().mockResolvedValue(undefined),
      openEditor: vi.fn().mockResolvedValue(undefined),
      copyText: vi.fn().mockResolvedValue(undefined),
      locate: vi.fn().mockResolvedValue(null),
    };
  }

  function storeWithTabs(fsActions = fakeFsActions()) {
    const ds = fakeDataSource();
    const store = trackedAppStore({
      createSession: (root, name) => fakeSession(ds, root, name),
      fsActions: fsActions as unknown as FsActionsAdapter,
    });
    store.setState({
      tabs: [
        { locator: { kind: "local", root: "/work/alpha" }, name: "alpha" },
        {
          locator: { kind: "remote", connectionId: "c1", projectId: "demo", repoId: "api" },
          name: "Demo/api",
        },
        {
          locator: {
            kind: "remote",
            connectionId: "c1",
            projectId: "demo",
            repoId: "web",
            checkoutRoot: "/work/web",
          },
          name: "Demo/web",
        },
      ],
    });
    return { store, fsActions };
  }

  it("成功時四個動作都不呼叫 toast，路徑為專案根或 checkout", async () => {
    const { store, fsActions } = storeWithTabs();
    await store.getState().revealProject("local:/work/alpha");
    await store.getState().openProjectInTerminal("local:/work/alpha");
    await store.getState().openProjectInEditor("remote:c1/demo/web");
    await store.getState().copyProjectPath("local:/work/alpha");
    expect(fsActions.reveal).toHaveBeenCalledWith("/work/alpha");
    expect(fsActions.openTerminal).toHaveBeenCalledWith("/work/alpha");
    expect(fsActions.openEditor).toHaveBeenCalledWith("/work/web");
    expect(fsActions.copyText).toHaveBeenCalledWith("/work/alpha");
    expect(toastError).not.toHaveBeenCalled();
  });

  it("i18n 鍵的錯誤以對應文案顯示 toast（找不到終端機、找不到編輯器、目錄已不存在）", async () => {
    const fsActions = fakeFsActions();
    fsActions.openTerminal.mockRejectedValueOnce("fs.noTerminal").mockRejectedValueOnce("fs.dirMissing");
    fsActions.openEditor.mockRejectedValue("fs.noEditor");
    const { store } = storeWithTabs(fsActions);
    await store.getState().openProjectInTerminal("local:/work/alpha");
    await store.getState().openProjectInEditor("local:/work/alpha");
    await store.getState().openProjectInTerminal("local:/work/alpha");
    expect(toastError.mock.calls).toEqual([
      ["找不到可用的終端機"],
      ["找不到可用的編輯器（支援 VS Code、Cursor、Zed、Sublime）"],
      ["專案目錄已不存在"],
    ]);
  });

  it("「找不到編輯器」文案列出的編輯器與 Rust 候選清單同一份、同順序（兩語系）", () => {
    // 增減編輯器時，Rust 清單、兩語系文案要一起改；漏改任一處這裡就紅。
    const LABEL: Record<string, string> = { code: "VS Code", cursor: "Cursor", zed: "Zed", subl: "Sublime" };
    const list = /Platform::MacOs \| Platform::Linux => \[([^\]]*)\]/.exec(fsActionsRs)?.[1] ?? "";
    const labels = [...list.matchAll(/"([^"]+)"/g)].map(([, program]) => LABEL[program] ?? `?${program}`);
    expect(labels.length).toBeGreaterThan(0);
    expect(APP_MESSAGES["zh-TW"]["fs.noEditor"]).toBe(`找不到可用的編輯器（支援 ${labels.join("、")}）`);
    expect(APP_MESSAGES.en["fs.noEditor"]).toBe(`No editor found (supports ${labels.join(", ")})`);
  });

  it("非 i18n 鍵的錯誤原樣顯示（如 opener 的路徑不存在）", async () => {
    const fsActions = fakeFsActions();
    fsActions.reveal.mockRejectedValue("No such file or directory (os error 2)");
    fsActions.copyText.mockRejectedValue(new Error("clipboard denied"));
    const { store } = storeWithTabs(fsActions);
    await store.getState().revealProject("local:/work/alpha");
    await store.getState().copyProjectPath("local:/work/alpha");
    expect(toastError.mock.calls).toEqual([
      ["No such file or directory (os error 2)"],
      ["Error: clipboard denied"],
    ]);
  });

  it("remote 無 checkout 時四個動作都不呼叫檔案系統面", async () => {
    const { store, fsActions } = storeWithTabs();
    const key = "remote:c1/demo/api";
    await store.getState().revealProject(key);
    await store.getState().openProjectInTerminal(key);
    await store.getState().openProjectInEditor(key);
    await store.getState().copyProjectPath(key);
    for (const action of Object.values(fsActions)) expect(action).not.toHaveBeenCalled();
    expect(toastError).not.toHaveBeenCalled();
  });
});

// desktop-app「詳情頁的文件動作」（design D4）：磁碟位置由 core 以讀文件同一套解析回報
// （worktree 副本、spec 目錄名、已封存討論）；失敗以單槽失敗 toast 呈現、主詞為相對路徑；
// remote 無 checkout 不查位置、只剩複製內容。
describe("詳情頁文件動作", () => {
  const DOC = { change: "add-auth", artifact: "proposal.md" };
  const LOC = {
    path: "/work/app-wt/add-auth/speclink/changes/add-auth/proposal.md",
    relative: "speclink/changes/add-auth/proposal.md",
  };

  function fakeFsActions(): { [K in keyof FsActionsAdapter]: ReturnType<typeof vi.fn> } {
    return {
      reveal: vi.fn().mockResolvedValue(undefined),
      openDefault: vi.fn().mockResolvedValue(undefined),
      openTerminal: vi.fn().mockResolvedValue(undefined),
      openEditor: vi.fn().mockResolvedValue(undefined),
      copyText: vi.fn().mockResolvedValue(undefined),
      locate: vi.fn().mockResolvedValue(LOC),
    };
  }

  function storeActive(activeKey: string, fsActions = fakeFsActions()) {
    const store = trackedAppStore({
      createSession: (root, name) => fakeSession(fakeDataSource(), root, name),
      fsActions: fsActions as unknown as FsActionsAdapter,
    });
    store.setState({
      tabs: [
        { locator: { kind: "local", root: "/work/app" }, name: "app" },
        {
          locator: { kind: "remote", connectionId: "c1", projectId: "demo", repoId: "api" },
          name: "Demo/api",
        },
      ],
      activeKey,
    });
    return { store, fsActions };
  }

  beforeEach(() => {
    toastError.mockReset();
  });

  it("locateDocument 以活躍專案的本機目錄向 core 查位置", async () => {
    const { store, fsActions } = storeActive("local:/work/app");
    expect(await store.getState().locateDocument(DOC)).toEqual(LOC);
    expect(fsActions.locate).toHaveBeenCalledWith("/work/app", DOC);
  });

  it("三個動作作用於 core 回報的絕對路徑（worktree 副本），成功靜默", async () => {
    const { store, fsActions } = storeActive("local:/work/app");
    await store.getState().openDocumentDefault(LOC);
    await store.getState().revealDocument(LOC);
    await store.getState().copyDocumentPath(LOC);
    expect(fsActions.openDefault).toHaveBeenCalledWith(LOC.path);
    expect(fsActions.reveal).toHaveBeenCalledWith(LOC.path);
    expect(fsActions.copyText).toHaveBeenCalledWith(LOC.path);
    expect(toastError).not.toHaveBeenCalled();
  });

  it("revealDocument 失敗發失敗 toast 且主詞為相對路徑", async () => {
    const fsActions = fakeFsActions();
    fsActions.reveal.mockRejectedValue("No such file or directory (os error 2)");
    const { store } = storeActive("local:/work/app", fsActions);
    await store.getState().revealDocument(LOC);
    expect(toastError).toHaveBeenCalledTimes(1);
    const [message, options] = toastError.mock.calls[0] as [string, { id?: string }];
    expect(message.startsWith(`${LOC.relative} · `)).toBe(true);
    expect(message).toContain("No such file or directory (os error 2)");
    expect(options?.id).toBe("desktop-operation-failure");
  });

  // desktop-change-doc-views design D11：提案影響段路徑籤的「在檔案管理員顯示」。
  it("revealProjectPath 以專案目錄拼出路徑交 reveal；失敗發失敗 toast、主詞為相對路徑", async () => {
    const fsActions = fakeFsActions();
    const { store } = storeActive("local:/work/app", fsActions);
    await store.getState().revealProjectPath("packages/ui/src/docModel.ts");
    expect(fsActions.reveal).toHaveBeenCalledWith("/work/app/packages/ui/src/docModel.ts");
    expect(toastError).not.toHaveBeenCalled();
    fsActions.reveal.mockRejectedValueOnce("No such file or directory (os error 2)");
    await store.getState().revealProjectPath("gone.ts");
    expect((toastError.mock.calls[0] as [string])[0].startsWith("gone.ts · ")).toBe(true);
  });

  it("revealProjectPath 在 remote 無 checkout 時不動作", async () => {
    const { store, fsActions } = storeActive("remote:c1/demo/api");
    await store.getState().revealProjectPath("a.ts");
    expect(fsActions.reveal).not.toHaveBeenCalled();
    expect(toastError).not.toHaveBeenCalled();
  });

  it("core 查不到或回報錯誤時 locateDocument 為 null、不拋", async () => {
    const fsActions = fakeFsActions();
    fsActions.locate.mockResolvedValueOnce(null).mockRejectedValueOnce("boom");
    const { store } = storeActive("local:/work/app", fsActions);
    expect(await store.getState().locateDocument({ discussion: "gone" })).toBeNull();
    expect(await store.getState().locateDocument(DOC)).toBeNull();
  });

  it("remote 無 checkout：不查位置；copyDocumentContent 寫入原文", async () => {
    const { store, fsActions } = storeActive("remote:c1/demo/api");
    expect(await store.getState().locateDocument(DOC)).toBeNull();
    expect(fsActions.locate).not.toHaveBeenCalled();
    await store.getState().copyDocumentContent("# 討論原文");
    expect(fsActions.copyText).toHaveBeenCalledWith("# 討論原文");
    expect(toastError).not.toHaveBeenCalled();
  });

  it("copyDocumentContent 失敗與其他文件動作同樣以失敗 toast 呈現", async () => {
    const fsActions = fakeFsActions();
    fsActions.copyText.mockRejectedValue(new Error("clipboard denied"));
    const { store } = storeActive("remote:c1/demo/api", fsActions);
    await store.getState().copyDocumentContent("# 原文");
    const [message, options] = toastError.mock.calls[0] as [string, { id?: string }];
    expect(message).toBe("複製內容 · 檔案動作失敗 ✗ Error: clipboard denied");
    expect(options?.id).toBe("desktop-operation-failure");
  });
});

// desktop-board-reskin design D2：看板討論欄底「已轉出」收合列的展開狀態存於 app 本機
// （localStorage 鍵 speclink.board.promotedExpanded）跨啟動保留；壞值或缺席一律收合。
describe("promotedExpanded（討論欄收合列的跨啟動記憶）", () => {
  const KEY = "speclink.board.promotedExpanded";

  it("無鍵時為 false", () => {
    const store = storeWith(fakeDataSource());
    expect(store.getState().promotedExpanded).toBe(false);
  });

  it('鍵為 "true" 時為 true', () => {
    localStorage.setItem(KEY, "true");
    const store = storeWith(fakeDataSource());
    expect(store.getState().promotedExpanded).toBe(true);
  });

  it("壞值視為 false、不拋錯", () => {
    localStorage.setItem(KEY, "yes");
    const store = storeWith(fakeDataSource());
    expect(store.getState().promotedExpanded).toBe(false);
  });

  it('setPromotedExpanded(true) 後鍵為 "true"；false 寫回 "false"', () => {
    const store = storeWith(fakeDataSource());
    store.getState().setPromotedExpanded(true);
    expect(store.getState().promotedExpanded).toBe(true);
    expect(localStorage.getItem(KEY)).toBe("true");
    store.getState().setPromotedExpanded(false);
    expect(store.getState().promotedExpanded).toBe(false);
    expect(localStorage.getItem(KEY)).toBe("false");
  });
});

// desktop-list-pages-reskin design D7：清單每頁筆數存於 app 本機（localStorage 鍵
// speclink.list.pageSizes，JSON 物件）跨啟動保留；三個清單各自記住，缺席、壞 JSON 或
// 不在 20／50／100 之內的欄位一律退回 20。spec scenario「每頁筆數跨啟動記住」Example。
describe("pageSizes（清單每頁筆數的跨啟動記憶）", () => {
  const KEY = "speclink.list.pageSizes";

  it.each<[string, string | null, { specs: number; archivedChanges: number; archivedDiscussions: number }]>([
    ["缺席", null, { specs: 20, archivedChanges: 20, archivedDiscussions: 20 }],
    [
      "specs 50、archivedDiscussions 100",
      JSON.stringify({ specs: 50, archivedDiscussions: 100 }),
      { specs: 50, archivedChanges: 20, archivedDiscussions: 100 },
    ],
    [
      "specs 0、archivedChanges 37",
      JSON.stringify({ specs: 0, archivedChanges: 37 }),
      { specs: 20, archivedChanges: 20, archivedDiscussions: 20 },
    ],
    ["無法解析的文字", "not json{", { specs: 20, archivedChanges: 20, archivedDiscussions: 20 }],
  ])("記憶內容 %s", (_label, raw, expected) => {
    if (raw !== null) localStorage.setItem(KEY, raw);
    const store = storeWith(fakeDataSource());
    expect(store.getState().pageSizes).toEqual(expected);
  });

  it("記憶內容不是物件（陣列、字串）時三個清單都退回 20", () => {
    localStorage.setItem(KEY, JSON.stringify([50, 50, 50]));
    expect(storeWith(fakeDataSource()).getState().pageSizes).toEqual({
      specs: 20,
      archivedChanges: 20,
      archivedDiscussions: 20,
    });
    localStorage.setItem(KEY, JSON.stringify("50"));
    expect(storeWith(fakeDataSource()).getState().pageSizes.specs).toBe(20);
  });

  it("setPageSize 更新該清單並把整個物件寫回鍵；其他清單不變", () => {
    const store = storeWith(fakeDataSource());
    store.getState().setPageSize("specs", 50);
    expect(store.getState().pageSizes).toEqual({ specs: 50, archivedChanges: 20, archivedDiscussions: 20 });
    expect(JSON.parse(localStorage.getItem(KEY)!)).toEqual({
      specs: 50,
      archivedChanges: 20,
      archivedDiscussions: 20,
    });
    store.getState().setPageSize("archivedDiscussions", 100);
    expect(JSON.parse(localStorage.getItem(KEY)!)).toEqual({
      specs: 50,
      archivedChanges: 20,
      archivedDiscussions: 100,
    });
    // 新建的 store（重開 app）讀回同一組值。
    expect(storeWith(fakeDataSource()).getState().pageSizes).toEqual({
      specs: 50,
      archivedChanges: 20,
      archivedDiscussions: 100,
    });
  });

  it("localStorage 寫入失敗時本次執行期照常生效、不拋錯", () => {
    const store = storeWith(fakeDataSource());
    const spy = vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("quota");
    });
    try {
      expect(() => store.getState().setPageSize("archivedChanges", 50)).not.toThrow();
      expect(store.getState().pageSizes.archivedChanges).toBe(50);
    } finally {
      spy.mockRestore();
    }
  });
});

// desktop-settings-mode design D1／D6／D7：設定模式的分類（記住上次所在分類）、更新頁的自動檢查
// 開關（speclink.updater.autoCheck，預設開）與伺服器頁的預設連線（speclink.defaultConnection）。
describe("設定模式的分類與偏好", () => {
  it("預設落在一般與專案說明；setter 改分類，切回設定模式不重設", () => {
    const store = storeWith(fakeDataSource());
    expect(store.getState().settingsSection).toBe("general");
    expect(store.getState().projectSettingsSection).toBe("context");
    store.getState().setSettingsSection("cli");
    store.getState().setProjectSettingsSection("workflow");
    store.getState().setBoardView("board");
    store.getState().setBoardView("settings");
    expect(store.getState().settingsSection).toBe("cli");
    store.getState().setBoardView("project-settings");
    expect(store.getState().projectSettingsSection).toBe("workflow");
  });

  it("openSettingsUpdate 切到設定模式的更新頁並舉旗 focusUpdater", () => {
    const store = storeWith(fakeDataSource());
    store.getState().openSettingsUpdate();
    expect(store.getState().boardView).toBe("settings");
    expect(store.getState().settingsSection).toBe("updates");
    expect(store.getState().focusUpdater).toBe(true);
  });

  it("openConnectionReauth 切到設定模式的伺服器頁並聚焦該連線", () => {
    const store = storeWith(fakeDataSource());
    store.getState().openConnectionReauth("c1");
    expect(store.getState().boardView).toBe("settings");
    expect(store.getState().settingsSection).toBe("servers");
    expect(store.getState().reauthConnectionId).toBe("c1");
  });

  it("進入設定模式記下來處，兩種設定模式之間切換不改寫；leaveSettings 回到來處", () => {
    const store = storeWith(fakeDataSource());
    expect(store.getState().settingsReturnView).toBe("board");
    store.getState().setBoardView("specs");
    store.getState().setBoardView("project-settings");
    expect(store.getState().settingsReturnView).toBe("specs");
    store.getState().setBoardView("settings");
    expect(store.getState().settingsReturnView).toBe("specs");
    store.getState().leaveSettings();
    expect(store.getState().boardView).toBe("specs");
    // 其他入口（更新鈕、重新登入）同樣經 setBoardView，記下的是當時所在頁。
    store.getState().setBoardView("manual");
    store.getState().openSettingsUpdate();
    store.getState().leaveSettings();
    expect(store.getState().boardView).toBe("manual");
  });

  describe("updaterAutoCheck", () => {
    const KEY = "speclink.updater.autoCheck";
    const updaterStore = () => {
      const check = vi.fn().mockResolvedValue(null);
      const store = trackedAppStore({ createSession: vi.fn() as never, updater: { check, relaunch: vi.fn() } });
      return { store, check };
    };

    it.each<[string | null, boolean]>([
      [null, true],
      ["false", false],
      ["true", true],
      ["0", true],
    ])("鍵 %j 讀為 %s（壞值視為預設開）", (stored, expected) => {
      if (stored !== null) localStorage.setItem(KEY, stored);
      expect(updaterStore().store.getState().updaterAutoCheck).toBe(expected);
    });

    it("setUpdaterAutoCheck 寫回同一鍵", () => {
      const { store } = updaterStore();
      store.getState().setUpdaterAutoCheck(false);
      expect(store.getState().updaterAutoCheck).toBe(false);
      expect(localStorage.getItem(KEY)).toBe("false");
      store.getState().setUpdaterAutoCheck(true);
      expect(localStorage.getItem(KEY)).toBe("true");
    });

    it("關閉時背景檢查與前景重檢不呼叫端點，手動檢查照常", async () => {
      localStorage.setItem(KEY, "false");
      const { store, check } = updaterStore();
      await store.getState().checkForUpdates(false);
      await store.getState().recheckOnFocus(Date.now() + 2 * 60 * 60 * 1000);
      expect(check).not.toHaveBeenCalled();
      expect(store.getState().updater).toEqual({ phase: "idle" });
      await store.getState().checkForUpdates(true);
      expect(check).toHaveBeenCalledTimes(1);
      expect(store.getState().updater).toEqual({ phase: "upToDate" });
    });
  });

  describe("defaultConnectionId", () => {
    const KEY = "speclink.defaultConnection";

    it("無鍵為 null；有鍵讀回 connection id", () => {
      expect(storeWith(fakeDataSource()).getState().defaultConnectionId).toBeNull();
      localStorage.setItem(KEY, "c1");
      expect(storeWith(fakeDataSource()).getState().defaultConnectionId).toBe("c1");
    });

    it("setDefaultConnectionId 寫入；設回 null 移除鍵", () => {
      const store = storeWith(fakeDataSource());
      store.getState().setDefaultConnectionId("c2");
      expect(store.getState().defaultConnectionId).toBe("c2");
      expect(localStorage.getItem(KEY)).toBe("c2");
      store.getState().setDefaultConnectionId(null);
      expect(store.getState().defaultConnectionId).toBeNull();
      expect(localStorage.getItem(KEY)).toBeNull();
    });
  });
});

// desktop-about-page design D1：關於頁的版本資訊（一次取得並快取）。
describe("關於頁的版本資訊", () => {
  const INFO = {
    appVersion: "0.8.0",
    engineVersion: "v1.44.0",
    platform: "macOS",
    arch: "arm64",
  };

  it("loadAppInfo 只呼叫 adapter 一次：併發與再次進頁都沿用快取", async () => {
    const loadAppInfo = vi.fn().mockResolvedValue(INFO);
    const store = trackedAppStore({ createSession: vi.fn() as never, loadAppInfo });
    expect(store.getState().appInfo).toBeNull();
    await Promise.all([store.getState().loadAppInfo(), store.getState().loadAppInfo()]);
    await store.getState().loadAppInfo();
    expect(loadAppInfo).toHaveBeenCalledTimes(1);
    expect(store.getState().appInfo).toEqual(INFO);
  });

  it("取得失敗時維持 null，下次進頁重取", async () => {
    const loadAppInfo = vi.fn().mockRejectedValueOnce(new Error("ipc down")).mockResolvedValueOnce(INFO);
    const store = trackedAppStore({ createSession: vi.fn() as never, loadAppInfo });
    await store.getState().loadAppInfo();
    expect(store.getState().appInfo).toBeNull();
    await store.getState().loadAppInfo();
    expect(loadAppInfo).toHaveBeenCalledTimes(2);
    expect(store.getState().appInfo).toEqual(INFO);
  });
});

// speclink 網址（desktop-deep-link「專案一律走 openProjectAt，詳情等載入後再開」）：
// 呼叫端靠回傳值知道是否進入了本機專案，再決定要不要開詳情頁。
describe("openProjectAt 的回傳值", () => {
  function storeWithProbe(openProject: WorkspaceAdapter["openProject"], ds = fakeDataSource()) {
    return trackedAppStore({
      createSession: (root, name) => fakeSession(ds, root, name),
      workspace: fakeInstructionWorkspace({ openProject }),
    });
  }

  it("探測為本機專案：整批載入完成後才 resolve，值為該分頁的 locator key", async () => {
    const load = deferred<ChangeListPayload>();
    const ds = fakeDataSource({ listChanges: vi.fn(() => load.promise) });
    const store = storeWithProbe(vi.fn().mockResolvedValue({ status: "project", root: "B", name: "b" }), ds);
    let settled = false;
    const opening = store.getState().openProjectAt("B").then((key) => {
      settled = true;
      return key;
    });
    await new Promise((r) => setTimeout(r, 0));
    expect(store.getState().activeKey).toBe("local:B");
    expect(settled).toBe(false);
    load.resolve(changeList([]));
    expect(await opening).toBe("local:B");
  });

  it.each([
    ["未初始化", { status: "uninitialized", dir: "C" }],
    ["未啟用", { status: "unadopted", root: "C", needsImport: false }],
  ])("探測為%s：回傳 null", async (_label, probe) => {
    const store = storeWithProbe(vi.fn().mockResolvedValue(probe));
    expect(await store.getState().openProjectAt("C")).toBeNull();
  });

  // Scenario「專案網址指向未初始化的資料夾」：確認框接手，主區維持原本的頁面。
  it("探測為未初始化：開初始化確認框，主區維持原本的頁面", async () => {
    const store = storeWithProbe(vi.fn().mockResolvedValue({ status: "uninitialized", dir: "C" }));
    store.getState().setBoardView("specs");
    await store.getState().openProjectAt("C");
    expect(store.getState().pendingInit).toBe("C");
    expect(store.getState().boardView).toBe("specs");
  });

  it("探測失敗：回傳 null", async () => {
    const store = storeWithProbe(vi.fn().mockRejectedValue(new Error("gone")));
    expect(await store.getState().openProjectAt("C")).toBeNull();
  });

  // 清單沒載進來時，呼叫端不得把空清單當成「找不到目標」。
  it("整批載入失敗：回傳 null", async () => {
    const ds = fakeDataSource({ listChanges: vi.fn().mockRejectedValue(new Error("io")) });
    const store = storeWithProbe(vi.fn().mockResolvedValue({ status: "project", root: "B", name: "b" }), ds);
    expect(await store.getState().openProjectAt("B")).toBeNull();
    expect(store.getState().loadFailed).toBe(true);
  });

  // 回傳的 key 代表「現在可以拿這個專案的清單來用」：載入期間切走就不成立。
  it("載入期間使用者切到別的分頁：回傳 null", async () => {
    const load = deferred<ChangeListPayload>();
    const ds = fakeDataSource({ listChanges: vi.fn(() => load.promise) });
    const store = storeWithProbe(vi.fn().mockResolvedValue({ status: "project", root: "B", name: "b" }), ds);
    const opening = store.getState().openProjectAt("B");
    await new Promise((r) => setTimeout(r, 0));
    store.setState({ activeKey: "local:A" });
    load.resolve(changeList([]));
    expect(await opening).toBeNull();
  });

  describe("帶 remote 標記（已登入、checkout 已有工具選集）", () => {
    const MARKER = {
      status: "remoteBinding",
      url: "https://spec.example.test/api/speclink/v1/projects/demo",
      repo: "backend",
      hasLocalOpenspec: false,
    };
    function storeWithMarker() {
      const connections = {
        list: vi.fn().mockResolvedValue([
          { id: "c1", origin: "https://spec.example.test", name: "Team", loggedIn: true },
        ]),
        markerLocation: vi.fn(fakeMarkerLocation),
        inspectCheckout: vi.fn().mockResolvedValue({ root: "/work/backend", tools: ["claude"] }),
        bindCheckout: vi.fn().mockResolvedValue("/work/backend"),
      } as unknown as ConnectionsAdapter;
      const openRemote = vi.fn().mockResolvedValue(remoteSession(fakeDataSource(), "backend"));
      const store = trackedAppStore({
        createSession: vi.fn() as never,
        workspace: fakeInstructionWorkspace({ openProject: vi.fn().mockResolvedValue(MARKER) }),
        connections,
        openRemote,
      });
      return { store, connections, openRemote };
    }

    it("既有流程自動同步並開 remote 分頁：回傳 null", async () => {
      const { store, connections, openRemote } = storeWithMarker();
      expect(await store.getState().openProjectAt("/work/backend")).toBeNull();
      expect(connections.bindCheckout).toHaveBeenCalled();
      expect(openRemote).toHaveBeenCalled();
    });

    // 規格 workspace-chooser「資料夾的 remote 設定以伺服器根比對與寫入」：marker 屬於哪一筆連線
    // 由 adapter（Rust 的位址規則）回答，store 拿它的伺服器根逐字比對連線的位址。
    it("marker 的伺服器根由 adapter 回答：與連線的位址不同就不以它開啟", async () => {
      const { store, connections, openRemote } = storeWithMarker();
      vi.mocked(connections.markerLocation).mockResolvedValue({
        serverRoot: "https://spec.example.test/team",
        project: "demo",
      });
      expect(await store.getState().openProjectAt("/work/backend")).toBeNull();
      expect(connections.markerLocation).toHaveBeenCalledWith(MARKER.url);
      expect(openRemote).not.toHaveBeenCalled();
      expect(store.getState().workspaceChooser).toEqual({ initialServerUrl: "https://spec.example.test/team" });
    });

    // speclink 網址入口：確認前零寫入，交給使用者在選擇器確認。
    it("remoteViaChooser：改開選擇器（預選連線、scope 與 checkout），不同步、不連線，回傳 null", async () => {
      const { store, connections, openRemote } = storeWithMarker();
      expect(await store.getState().openProjectAt("/work/backend", { remoteViaChooser: true })).toBeNull();
      expect(connections.inspectCheckout).not.toHaveBeenCalled();
      expect(connections.bindCheckout).not.toHaveBeenCalled();
      expect(openRemote).not.toHaveBeenCalled();
      expect(store.getState().workspaceChooser).toEqual({
        initialConnectionId: "c1",
        initialScope: { projectKey: "demo", repoKey: "backend" },
        initialCheckoutPath: "/work/backend",
      });
    });
  });
});

describe("把最近開啟的本機資料夾交給 Speclink Herd", () => {
  const recent = (root: string) => ({ locator: { kind: "local" as const, root }, name: root });
  const opens = vi.fn(async (root: string) => ({ status: "project" as const, root, name: root }));
  function start(saveRecentProjects: WorkspaceAdapter["saveRecentProjects"] = vi.fn().mockResolvedValue(undefined)) {
    const store = trackedAppStore({
      createSession: (root, name) => fakeSession(fakeDataSource(), root, name),
      workspace: fakeInstructionWorkspace({ openProject: opens, saveRecentProjects }),
    });
    return { store, saved: () => vi.mocked(saveRecentProjects).mock.calls.map(([folders]) => folders) };
  }

  it("開啟專案後：最近開啟的在前；移除一筆後不再有它", async () => {
    const { store, saved } = start();
    await store.getState().openProjectAt("/work/mobile-app");
    await store.getState().openProjectAt("/work/infra");
    expect(saved().at(-1)).toEqual(["/work/infra", "/work/mobile-app"]);
    store.getState().forgetRecent("local:/work/infra");
    await vi.waitFor(() => expect(saved().at(-1)).toEqual(["/work/mobile-app"]));
  });

  it("每次打開 app 讀完清單就交出去，不必再開啟任何專案", async () => {
    persistRecents([recent("/work/infra"), recent("/work/mobile-app")]);
    const { store, saved } = start();
    await store.getState().restoreTabs();
    expect(saved()).toEqual([["/work/infra", "/work/mobile-app"]]);
  });

  it("清單沒有改變時不再交一次", async () => {
    const { store, saved } = start();
    await store.getState().openProjectAt("/work/infra");
    expect(saved()).toHaveLength(1);
    store.getState().setBoardView("specs");
    await store.getState().refresh();
    expect(saved()).toHaveLength(1);
  });

  it("前一次還沒寫完時，最後留下的是最新的", async () => {
    const first = deferred<void>();
    const written: string[][] = [];
    const { store } = start(
      vi.fn(async (folders: string[]) => {
        if (written.length === 0 && folders.length === 1) await first.promise;
        written.push(folders);
      }),
    );
    await store.getState().openProjectAt("/work/mobile-app");
    await store.getState().openProjectAt("/work/infra");
    expect(written).toEqual([]);
    first.resolve();
    await vi.waitFor(() => expect(written.at(-1)).toEqual(["/work/infra", "/work/mobile-app"]));
  });

  it("寫不進去：專案照常開啟，清單也有它，畫面沒有錯誤，之後照樣再試", async () => {
    const logged = vi.spyOn(console, "error").mockImplementation(() => {});
    const { store, saved } = start(vi.fn().mockRejectedValue("Permission denied (os error 13)"));
    expect(await store.getState().openProjectAt("/work/mobile-app")).toBe("local:/work/mobile-app");
    expect(store.getState().recents).toEqual([recent("/work/mobile-app")]);
    expect(readPersistedRecents()).toEqual([recent("/work/mobile-app")]);
    await vi.waitFor(() => expect(logged).toHaveBeenCalled());
    expect(toastError).not.toHaveBeenCalled();
    await store.getState().openProjectAt("/work/infra");
    await vi.waitFor(() => expect(saved()).toHaveLength(2));
    logged.mockRestore();
  });
});
