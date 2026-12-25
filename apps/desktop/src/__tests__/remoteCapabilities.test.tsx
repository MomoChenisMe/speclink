// capability 驅動停用（remote-data-source 規格「capability 驅動停用且不偽造
// 缺口」；design 決策 2）：remote 分頁的封存／搜尋／spec 內文直達，仍停用
// 拖排/validate/analyze/刪除附繁中說明；本地分頁全功能不變（迴歸斷言）。
import { describe, it, expect, vi, beforeEach } from "vitest";
import { act, render, screen, waitFor, fireEvent, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";

import { App } from "../App";
import {
  applyRemoteConnectionState,
  createLocalSession,
  type RemoteConnectionStateEvent,
  type WorkspaceSession,
} from "../session";
import type { SpeclinkDataSource } from "@speclink/ui";
import { changeList, sharedBoardRequirement } from "./helpers/changeList";
import { fakeRemoteDs, fakeRemoteSession, REMOTE_KEY } from "./helpers/remoteFixtures";

// reader 寫入面的角色停用說明（server-reader-write-guard D5）。
const ROLE = "你的角色為檢視者，只能查看";

// Tauri 事件層 mock（App 的 session 事件訂閱走它）。
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

// sonner Toaster 需要 jsdom 沒有的 matchMedia——以 marker 取代（比照 App.test）。
vi.mock("@speclink/ui", async (importOriginal) => {
  const mod = await importOriginal<typeof import("@speclink/ui")>();
  return { ...mod, Toaster: () => <div data-testid="app-toaster" /> };
});

beforeEach(() => {
  localStorage.removeItem("speclink.projectTabs");
  localStorage.setItem("speclink.uiLocale", "zh-TW");
});

function fakeWorkspace() {
  return {
    openProject: vi.fn().mockRejectedValue("not a project"),
    initProject: vi.fn(),
    startupDir: vi.fn().mockRejectedValue("no startup dir"),
    projectStats: vi.fn().mockResolvedValue({ pendingWrapUp: 0 }),
    watchWorkspace: vi.fn().mockResolvedValue(undefined),
    pickFolder: vi.fn().mockResolvedValue(null),
    saveRecentProjects: vi.fn().mockResolvedValue(undefined),
  };
}

/** 以持久化 remote 分頁啟動 App：restoreTabs → activateTab → openRemote 重驗。 */
function renderRemoteApp(
  ds: SpeclinkDataSource,
  capsOver: Partial<import("../session").WorkspaceCapabilities> = {},
  sessionOver: Partial<WorkspaceSession> = {},
) {
  localStorage.setItem(
    "speclink.projectTabs",
    JSON.stringify({
      version: 2,
      tabs: [
        {
          locator: { kind: "remote", connectionId: "c1", projectId: "demo", repoId: "backend" },
          name: "Demo/backend",
        },
      ],
      activeKey: REMOTE_KEY,
    }),
  );
  const openRemote = vi.fn(async (): Promise<WorkspaceSession> => {
    const session = fakeRemoteSession(ds);
    return { ...session, ...sessionOver, capabilities: { ...session.capabilities, ...capsOver } };
  });
  render(
    <App
      createSession={() => {
        throw new Error("remote 流程不應觸發 local 工廠");
      }}
      openRemote={openRemote}
      workspace={fakeWorkspace() as never}
    />,
  );
  return { openRemote };
}

/** 本地對照組：持久化 local 分頁＋全真 capability 的 local session。 */
function renderLocalApp(ds: SpeclinkDataSource) {
  localStorage.setItem(
    "speclink.projectTabs",
    JSON.stringify({
      version: 2,
      tabs: [{ locator: { kind: "local", root: "A" }, name: "proj-a" }],
      activeKey: "local:A",
    }),
  );
  const ws = fakeWorkspace();
  ws.openProject = vi.fn().mockResolvedValue({ status: "project", root: "A", name: "proj-a" });
  const invoke = (async () => null) as never;
  render(
    <App
      createSession={(root, name) => {
        const session = createLocalSession(root, { name, invoke });
        return { ...session, dataSource: ds };
      }}
      workspace={ws as never}
    />,
  );
}

/** 展開詳情頁的「⋯」選單，回傳「刪除」項。 */
async function openDeleteItem(): Promise<HTMLElement> {
  const user = userEvent.setup({ pointerEventsCheck: 0 });
  // 變更層動作經插槽進主區標題列（desktop-detail-doc-tree design D3）。
  await user.click(within(screen.getByTestId("main-titlebar")).getByRole("button", { name: "更多動作" }));
  return screen.findByRole("menuitem", { name: /刪除/ });
}

/** 收起「⋯」選單（Esc 先給選單，詳情頁維持開啟）。 */
async function closeMenu() {
  await userEvent.setup({ pointerEventsCheck: 0 }).keyboard("{Escape}");
  await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
}

/** 「⋯」選單項的停用原因（項目下方灰字）。 */
const menuReason = (item: HTMLElement) => item.querySelector("[data-menu-reason]")?.textContent ?? "";

describe("remote 分頁的 capability 停用", () => {
  it("reader 看板不渲染拖排把手並顯示繁中角色說明", async () => {
    renderRemoteApp(fakeRemoteDs());
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    expect(document.querySelector('[aria-roledescription="sortable"]')).toBeNull();
    expect(screen.getByText(ROLE)).toBeTruthy();
  });

  it("搜尋輸入啟用並直達 server、看板照常呈現資料", async () => {
    const ds = fakeRemoteDs();
    renderRemoteApp(ds);
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    const input = screen.getByPlaceholderText("搜尋看板卡片…") as HTMLInputElement;
    expect(input.disabled).toBe(false);
    fireEvent.change(input, { target: { value: "needle" } });
    await waitFor(() => expect(ds.searchWorkspace).toHaveBeenCalledWith("needle"));
  });

  it("archived 頁呈現 server 清單、不再顯示缺口提示卡", async () => {
    const ds = fakeRemoteDs();
    renderRemoteApp(ds);
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "已封存" }));
    await waitFor(() => expect(screen.getByText("remote-old")).toBeTruthy());
    expect(screen.queryByTestId("archived-unavailable")).toBeNull();
    expect(ds.listArchived).toHaveBeenCalled();
  });

  it("規格卡直達 server 正典內文、不再以提示文字代替", async () => {
    const ds = fakeRemoteDs();
    renderRemoteApp(ds);
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    const aside = screen.getByRole("navigation", { name: "專案導覽" });
    fireEvent.click(within(aside).getByRole("button", { name: "規格" }));
    await waitFor(() => expect(screen.getByText("auth")).toBeTruthy());
    fireEvent.click(screen.getByText("auth"));
    await waitFor(() => expect(screen.getByText("Remote canonical truth.")).toBeTruthy());
    expect(ds.getSpecDocument).toHaveBeenCalledWith("auth");
  });

  it("詳情頁的分析與刪除停用附繁中說明、封存照常可用", async () => {
    renderRemoteApp(fakeRemoteDs());
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    fireEvent.click(screen.getByText("remote-change"));
    const analyze = (await screen.findByRole("button", { name: /分析/ })) as HTMLButtonElement;
    expect(analyze.disabled).toBe(true);
    expect(analyze.title).toContain("validate/analyze");
    const archive = within(screen.getByTestId("main-titlebar")).getByRole("button", { name: "封存" }) as HTMLButtonElement;
    expect(archive.disabled).toBe(false);
    // 刪除在「⋯」選單：停用時項目下方灰字為能力缺口原因。
    const del = await openDeleteItem();
    expect(del.getAttribute("aria-disabled")).toBe("true");
    expect(menuReason(del)).toBe(ROLE);
  });

  it("詳情抽屜的詮釋資料與 capability 清單直達、不再呈現停用說明", async () => {
    // remote-read-parity「詮釋資料與 capability 清單直達且誠實降級」：兩讀取
    // 走 dataSource 方法（status payload 映射），建立者列與本地同形呈現。
    const ds = fakeRemoteDs();
    renderRemoteApp(ds);
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    fireEvent.click(screen.getByText("remote-change"));
    await waitFor(() => expect(ds.changeMeta).toHaveBeenCalledWith("remote-change"));
    expect(ds.changeCapabilities).toHaveBeenCalledWith("remote-change");
    await waitFor(() => expect(screen.getByText("Remote Creator")).toBeTruthy());
    expect(screen.queryByText(/尚未提供「capability 清單」/)).toBeNull();
    expect(screen.queryByText(/尚未提供「change 詮釋資料」/)).toBeNull();
  });

  it("舊 server 缺歸屬欄位時對應列缺席且無錯誤", async () => {
    // 誠實降級：舊 server 的 status payload 無新欄位——changeMeta 組出的欄位
    // 為 null／缺席，UI 對應列不顯示、抽屜照常呈現，不偽造任何值。
    const ds = fakeRemoteDs({
      changeMeta: vi.fn().mockResolvedValue({
        schema: "spec-driven",
        created: null,
        createdBy: null,
        createdWith: null,
        fromDiscussions: [],
        startedAt: null,
        startedBy: null,
      }),
      changeCapabilities: vi.fn().mockResolvedValue([]),
    });
    renderRemoteApp(ds);
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    fireEvent.click(screen.getByText("remote-change"));
    await waitFor(() => expect(ds.changeMeta).toHaveBeenCalledWith("remote-change"));
    // 抽屜正常開啟（封存鈕在）且建立者列缺席。
    await screen.findByRole("button", { name: "封存" });
    expect(screen.queryByText("Remote Creator")).toBeNull();
  });

  it("remote 封存沿用確認路徑、描述指出 Project/Repo scope，取消不寫入而確認會寫 server", async () => {
    const ds = fakeRemoteDs();
    renderRemoteApp(ds);
    await screen.findByText("remote-change");
    fireEvent.click(screen.getByText("remote-change"));
    fireEvent.click(await screen.findByRole("button", { name: "封存" }));

    let dialog = await screen.findByRole("alertdialog");
    expect(within(dialog).getByText(/server 上的 scope：Demo\/backend/)).toBeTruthy();
    fireEvent.click(within(dialog).getByRole("button", { name: "取消" }));
    expect(ds.runVerb).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "封存" }));
    dialog = await screen.findByRole("alertdialog");
    fireEvent.click(within(dialog).getByRole("button", { name: "封存" }));
    await waitFor(() => expect(ds.runVerb).toHaveBeenCalledWith("archive", "remote-change"));
  });

  // --- spec desktop-app「remote 專案的審查與驗證標示」（station-status-and-landing D7）---

  /** remote 清單：四個已就緒的變更，審查站各一種狀態；`verified` 另帶驗證站的章。 */
  function stationDs(over: Partial<SpeclinkDataSource> = {}) {
    const ready = { status: "in-progress", totalTasks: 2, completedTasks: 2 } as const;
    return fakeRemoteDs({
      listChanges: vi.fn().mockResolvedValue(
        changeList([
          { name: "under-review", ...ready, reviewStatus: "inReview" },
          { name: "reviewed-change", ...ready, reviewStatus: "reviewed", verifyStatus: "verified" },
          { name: "changed-since", ...ready, reviewStatus: "reviewedStale" },
          { name: "no-station-data", ...ready },
        ]),
      ),
      // 審查中的變更詳情頁會讀工單（remote 資料源直達 server）。
      getStationTicket: vi.fn().mockResolvedValue(null),
      ...over,
    });
  }

  /** 卡片：以變更名稱找到它所在的 [data-change]；標示是帶 aria-label 的圖示。 */
  const cardOf = (name: string) => screen.getByText(name).closest("[data-change]") as HTMLElement;

  it("remote 卡片依關卡資料顯示既有的標示，沒有資料時沒有標示", async () => {
    renderRemoteApp(stationDs());
    await screen.findByText("under-review");
    expect(within(cardOf("under-review")).getByLabelText("審查中")).toBeTruthy();
    expect(within(cardOf("reviewed-change")).getByLabelText("已審查")).toBeTruthy();
    expect(within(cardOf("reviewed-change")).getByLabelText("已驗證")).toBeTruthy();
    expect(within(cardOf("changed-since")).getByLabelText("已審查·其後有變動")).toBeTruthy();
    const plain = cardOf("no-station-data");
    for (const label of ["審查中", "已審查", "已審查·其後有變動", "驗證中", "已驗證"]) {
      expect(within(plain).queryByLabelText(label), label).toBeNull();
    }
  });

  it("封存審查中的 remote 變更出現三選項對話框，選「照樣帶走」呼叫帶旗標的封存", async () => {
    const archiveCarry = vi.fn().mockResolvedValue({});
    const ds = stationDs({ archiveCarry });
    renderRemoteApp(ds);
    fireEvent.click(await screen.findByText("under-review"));
    fireEvent.click(await screen.findByRole("button", { name: "封存" }));

    const dialog = await screen.findByRole("alertdialog");
    expect(within(dialog).getByText("此變更審查中")).toBeTruthy();
    for (const option of ["前往完成蓋章", "放棄審查", "照樣帶走"]) {
      expect(within(dialog).getByRole("button", { name: option })).toBeTruthy();
    }
    expect(archiveCarry).not.toHaveBeenCalled();
    fireEvent.click(within(dialog).getByRole("button", { name: "照樣帶走" }));
    await waitFor(() => expect(archiveCarry).toHaveBeenCalledWith("under-review", true, false));
    expect(ds.runVerb).not.toHaveBeenCalled();
  });

  it("沒有關卡資料的 remote 變更封存走一般確認，不出現三選項對話框", async () => {
    const archiveCarry = vi.fn().mockResolvedValue({});
    const ds = stationDs({ archiveCarry });
    renderRemoteApp(ds);
    fireEvent.click(await screen.findByText("no-station-data"));
    fireEvent.click(await screen.findByRole("button", { name: "封存" }));

    const dialog = await screen.findByRole("alertdialog");
    expect(within(dialog).queryByRole("button", { name: "照樣帶走" })).toBeNull();
    fireEvent.click(within(dialog).getByRole("button", { name: "封存" }));
    await waitFor(() => expect(ds.runVerb).toHaveBeenCalledWith("archive", "no-station-data"));
    expect(archiveCarry).not.toHaveBeenCalled();
  });

  it("offline mask 同時維持 deleteChange 停用並關閉 archive 與前置編輯", () => {
    const base = fakeRemoteSession(fakeRemoteDs());
    const session = { ...base, capabilities: { ...base.capabilities, setDepends: true } };
    const offline = applyRemoteConnectionState(
      {
        ...session,
        baseCapabilities: session.capabilities,
        connectionState: { connectionId: "c1", state: "online", message: null },
      },
      { connectionId: "c1", state: "offline", message: "offline" },
    );
    expect(offline.capabilities.deleteChange).toBe(false);
    expect(offline.capabilities.archive).toBe(false);
    expect(offline.capabilities.setDepends).toBe(false);
  });
});

describe("reader 的停用說明依連線狀態（server-reader-write-guard D5）", () => {
  const READER_CAPS = {
    deleteChange: false,
    setTaskDone: false,
    setAllTasks: false,
    moveTask: false,
    archive: false,
    promoteDiscussion: false,
    archiveDiscussion: false,
    reorderCard: false,
    setDepends: false,
    claim: false,
  };
  const OFFLINE = "目前為 stale 唯讀狀態——恢復連線後才能寫入";

  it("online 時寫入面說明指出角色，離線後改為離線版說明，恢復連線後回到角色說明", async () => {
    let pushState: ((event: RemoteConnectionStateEvent) => void) | undefined;
    renderRemoteApp(fakeRemoteDs({ claim: vi.fn() } as never), READER_CAPS, {
      events: {
        subscribe: (_onChange, onConnectionState) => {
          pushState = onConnectionState;
          return () => {};
        },
      },
    });
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    expect(screen.getByText(ROLE), "看板排序說明").toBeTruthy();

    fireEvent.click(screen.getByText("remote-change"));
    const archive = (await screen.findByRole("button", { name: "封存" })) as HTMLButtonElement;
    const claim = screen.getByRole("button", { name: /認領/ }) as HTMLButtonElement;
    for (const button of [archive, claim]) {
      expect(button.disabled).toBe(true);
      expect(button.title).toBe(ROLE);
    }
    const deleteReason = async () => {
      const item = await openDeleteItem();
      expect(item.getAttribute("aria-disabled")).toBe("true");
      const reason = menuReason(item);
      await closeMenu();
      return reason;
    };
    expect(await deleteReason()).toBe(ROLE);
    fireEvent.mouseDown(screen.getByRole("tab", { name: /任務/ }));
    expect(await screen.findByTestId("tasks-unavailable")).toHaveProperty("textContent", ROLE);

    await waitFor(() => expect(pushState).toBeDefined());
    act(() => pushState!({ connectionId: "c1", state: "offline", message: null }));
    await waitFor(() => expect(archive.title).toBe(OFFLINE));
    expect(claim.title).toBe(OFFLINE);
    expect(await deleteReason()).toBe(OFFLINE);
    expect(screen.getByTestId("tasks-unavailable").textContent).toBe(OFFLINE);
    expect(screen.queryByText(ROLE)).toBeNull();

    act(() => pushState!({ connectionId: "c1", state: "online", message: null }));
    await waitFor(() => expect(archive.title).toBe(ROLE));
    for (const button of [archive, claim]) {
      expect(button.disabled).toBe(true);
      expect(button.title).toBe(ROLE);
    }
    expect(await deleteReason()).toBe(ROLE);
    expect(screen.getByTestId("tasks-unavailable").textContent).toBe(ROLE);
  });

  it("editor 的寫入面沒有角色停用說明", async () => {
    const editorCaps = Object.fromEntries(Object.keys(READER_CAPS).map((key) => [key, true]));
    renderRemoteApp(fakeRemoteDs({ claim: vi.fn() } as never), editorCaps);
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    fireEvent.click(screen.getByText("remote-change"));
    const archive = (await screen.findByRole("button", { name: "封存" })) as HTMLButtonElement;
    expect(archive.disabled).toBe(false);
    fireEvent.mouseDown(screen.getByRole("tab", { name: /任務/ }));
    await screen.findAllByRole("checkbox");
    expect(screen.queryByTestId("tasks-unavailable")).toBeNull();
    expect(screen.queryByText(ROLE)).toBeNull();
  });
});

describe("排程分頁的前置編輯依 role（add-change-plan-remote D7）", () => {
  /** 帶 plan 排程欄位的 remote 清單：remote-change 第 2 波、前置 base-change，
   * 與 other-change 同動「看板與任務」且排在它之後封存。 */
  function plannedDs() {
    const item = (name: string, wave: number, dependsOn: string[], overlapWith: string[], archiveAfter: string[]) => ({
      name,
      status: "in-progress",
      totalTasks: 2,
      completedTasks: 0,
      wave,
      blockedBy: dependsOn,
      dependsOn,
      overlaps: overlapWith.map((change) => ({ change, capabilities: ["desktop-app"] })),
      requirementOverlap: overlapWith.map(sharedBoardRequirement),
      archiveAfter,
    });
    const changes = [
      item("base-change", 1, [], [], []),
      item("other-change", 1, [], ["remote-change"], []),
      item("remote-change", 2, ["base-change"], ["other-change"], ["other-change"]),
    ];
    return fakeRemoteDs({
      listChanges: vi.fn().mockResolvedValue(changeList(changes)),
      setDepends: vi.fn().mockResolvedValue(undefined),
    } as never);
  }

  async function openPlanTab() {
    // 帶波次的變更也是隱藏路線圖上的站（desktop-roadmap）：點卡片檢視的卡。
    const cards = () => within(screen.getByTestId("board-cards"));
    await waitFor(() => expect(cards().getByText("remote-change")).toBeTruthy());
    fireEvent.click(cards().getByText("remote-change"));
    fireEvent.mouseDown(await screen.findByRole("tab", { name: /排程/ }));
    // 狀態卡的排程列也寫「第 2 波」——以排程分頁的波次卡為準。
    await waitFor(() =>
      expect(document.querySelector('[data-plan-section="wave"]')?.textContent).toContain("第 2 波"),
    );
  }

  it("editor 可在排程分頁新增與移除前置，寫入走資料源 setDepends", async () => {
    const ds = plannedDs();
    renderRemoteApp(ds, { setDepends: true });
    await openPlanTab();
    expect(screen.getByRole("combobox", { name: "新增前置" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "移除前置 base-change" }));
    await waitFor(() =>
      expect(ds.setDepends).toHaveBeenCalledWith("remote-change", ["base-change"], true),
    );
  });

  it("reader 的排程分頁四卡照常顯示、沒有編輯控制項", async () => {
    // Scenario「remote 分頁唯讀」：清單的排程欄位照樣進四張卡片，只是不長移除鈕與新增下拉。
    const ds = plannedDs();
    renderRemoteApp(ds, { setDepends: false });
    await openPlanTab();
    const section = (name: string) => document.querySelector(`[data-plan-section="${name}"]`) as HTMLElement;
    const cards = Array.from(document.querySelectorAll<HTMLElement>("[data-plan-section]"));
    expect(cards.map((c) => c.dataset.planSection)).toEqual(["wave", "depends", "overlaps", "archive"]);
    const depends = section("depends");
    expect(within(depends).getByText("base-change")).toBeTruthy();
    expect(within(depends).getByText("等 1 項")).toBeTruthy();
    expect(within(depends).queryByRole("button", { name: /移除前置/ })).toBeNull();
    expect(within(depends).queryByRole("combobox", { name: "新增前置" })).toBeNull();
    expect(within(section("overlaps")).getByText("other-change")).toBeTruthy();
    expect(within(section("overlaps")).getByText("desktop-app › 看板與任務")).toBeTruthy();
    expect(within(section("archive")).getByText("other-change")).toBeTruthy();
  });
});

describe("認領面依 capability 與模式呈現（remote-claim-ownership）", () => {
  it("editor 的 remote 抽屜提供可點的認領操作", async () => {
    const claim = vi.fn().mockResolvedValue(undefined);
    renderRemoteApp(fakeRemoteDs({ claim } as never));
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    fireEvent.click(screen.getByText("remote-change"));
    const button = (await screen.findByRole("button", { name: /認領/ })) as HTMLButtonElement;
    expect(button.disabled).toBe(false);
    fireEvent.click(button);
    await waitFor(() => expect(claim).toHaveBeenCalledWith("remote-change"));
  });

  it("reader 的認領操作停用並附繁中角色說明", async () => {
    const claim = vi.fn();
    renderRemoteApp(
      fakeRemoteDs({ claim } as never),
      { claim: false },
    );
    await waitFor(() => expect(screen.getByText("remote-change")).toBeTruthy());
    fireEvent.click(screen.getByText("remote-change"));
    const button = (await screen.findByRole("button", { name: /認領/ })) as HTMLButtonElement;
    expect(button.disabled).toBe(true);
    expect(button.title).toBe(ROLE);
    fireEvent.click(button);
    expect(claim).not.toHaveBeenCalled();
  });
});

describe("本地分頁不受影響（迴歸）", () => {
  it("搜尋照常可用、分析與刪除照常可點", async () => {
    const ds = fakeRemoteDs({
      // 本地全功能：改用可解析的本地行為樣本。
      listChanges: vi.fn().mockResolvedValue(changeList([
        { name: "local-change", status: "in-progress", totalTasks: 2, completedTasks: 0 },
      ])),
      listArchived: vi.fn().mockResolvedValue([]),
      changeCapabilities: vi.fn().mockResolvedValue([]),
      changeMeta: vi.fn().mockResolvedValue(null),
      // 本地後端沒有 claim（RemoteOnly）——鏡射真實 tauriDataSource 的形狀。
      claim: undefined,
    } as never);
    renderLocalApp(ds);
    await waitFor(() => expect(screen.getByText("local-change")).toBeTruthy());
    const input = screen.getByPlaceholderText("搜尋看板卡片…") as HTMLInputElement;
    expect(input.disabled).toBe(false);

    fireEvent.click(screen.getByText("local-change"));
    const analyze = (await screen.findByRole("button", { name: /分析/ })) as HTMLButtonElement;
    expect(analyze.disabled).toBe(false);
    // claim 是 RemoteOnly 動詞——本地分頁連停用的入口都不長出來。
    expect(screen.queryByRole("button", { name: /認領/ })).toBeNull();
    const del = await openDeleteItem();
    expect(del.getAttribute("aria-disabled")).toBeNull();
    expect(menuReason(del)).toBe("");
    expect(screen.queryByRole("button", { name: /認領/ })).toBeNull();
    // 本地照常打 listArchived（capability 全真）。
    expect(ds.listArchived).toHaveBeenCalled();
  });
});
