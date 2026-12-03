// WorkspaceLocator／locatorKey（workspace-session design 決策 1）：分頁去重、
// 持久化 activeKey 與 tray 選單識別的唯一身分函式。remote 變體本刀僅型別、
// 無任何建構路徑——key 規則先釘死，使持久化 schema 跨後續刀穩定。
import { describe, it, expect } from "vitest";

import {
  createLocalSession,
  createRemoteSession,
  locatorKey,
  remoteWorkspaceStatus,
  type RemoteOpenInfo,
  type RemoteWorkspaceRecoveryState,
  type WorkspaceLocator,
} from "../session";
import { upsertTab, type ProjectTab } from "../tabs";
import { REMOTE_CAPS } from "./helpers/remoteFixtures";

/** 假 invoke：記錄每筆 (cmd, args) 並依 cmd 回覆最小合法 payload。 */
function fakeInvoke() {
  const calls: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
  const results: Record<string, unknown> = {
    list_changes: { changes: [] },
    list_specs: { specs: [] },
    archived_changes: { archived: [] },
    search_workspace: { hits: [] },
    list_discussions: { active: [], archived: [] },
    promote_discussion: { change: "chg" },
    change_capabilities: [],
    archived_capabilities: [],
    read_settings: {},
  };
  const invoke = async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
    calls.push({ cmd, args });
    return (results[cmd] ?? null) as T;
  };
  return { calls, invoke };
}

describe("locatorKey（spec「分頁身分為 WorkspaceLocator 而非 root 路徑」）", () => {
  it("local locator maps to local:{root}", () => {
    expect(locatorKey({ kind: "local", root: "/proj/alpha" })).toBe("local:/proj/alpha");
  });

  it("remote locator maps to remote:{connectionId}/{projectId}/{repoId}", () => {
    const remote: WorkspaceLocator = {
      kind: "remote",
      connectionId: "c1",
      projectId: "p1",
      repoId: "r1",
    };
    expect(locatorKey(remote)).toBe("remote:c1/p1/r1");
  });

  it("checkoutRoot does not participate in the remote key", () => {
    expect(
      locatorKey({
        kind: "remote",
        connectionId: "c1",
        projectId: "p1",
        repoId: "r1",
        checkoutRoot: "/tmp/co",
      }),
    ).toBe(locatorKey({ kind: "remote", connectionId: "c1", projectId: "p1", repoId: "r1" }));
  });

  it("same root yields the same key; different roots differ (去重身分)", () => {
    expect(locatorKey({ kind: "local", root: "A" })).toBe(locatorKey({ kind: "local", root: "A" }));
    expect(locatorKey({ kind: "local", root: "A" })).not.toBe(
      locatorKey({ kind: "local", root: "B" }),
    );
  });
});

describe("createLocalSession（spec「每個 session 自帶 dataSource 且 Rust 側無 current-root 全域」）", () => {
  const ROOT = "/proj/a";

  it("derives id from locatorKey and binds the local locator", () => {
    const { invoke } = fakeInvoke();
    const session = createLocalSession(ROOT, { invoke });
    expect(session.id).toBe("local:/proj/a");
    expect(session.locator).toEqual({ kind: "local", root: ROOT });
  });

  it("every dataSource method carries the bound root", async () => {
    const { calls, invoke } = fakeInvoke();
    const ds = createLocalSession(ROOT, { invoke }).dataSource;
    await ds.listChanges();
    await ds.listSpecs();
    await ds.listArchived();
    await ds.status("chg");
    await ds.getDocument("chg", "proposal.md");
    await ds.getSpecDocument("cap");
    await ds.searchWorkspace("q");
    await ds.changeCapabilities("chg");
    await ds.changeMeta("chg");
    await ds.deleteChange("chg");
    await ds.setTaskDone("chg", "1", true);
    await ds.setAllTasks("chg", true);
    await ds.moveTask("chg", 1, 2, true);
    await ds.runVerb("validate", "chg");
    await ds.getArchivedDocument("2026-01-01-chg", "proposal.md");
    await ds.archivedCapabilities("2026-01-01-chg");
    await ds.listDiscussions();
    await ds.getDiscussionDocument("slug");
    await ds.promoteDiscussion("slug", "chg");
    await ds.archiveDiscussion("slug");
    await ds.reorderCard("change", "chg", null, null);
    expect(calls).toHaveLength(21);
    const missingRoot = calls.filter((c) => c.args?.root !== ROOT).map((c) => c.cmd);
    expect(missingRoot).toEqual([]);
  });

  it("every settings method carries the bound root", async () => {
    const { calls, invoke } = fakeInvoke();
    const settings = createLocalSession(ROOT, { invoke }).settings;
    await settings.readSettings();
    await settings.writeAppTools(["claude"]);
    const policy = {
      locale: null,
      specLocale: null,
      tdd: false,
      audit: false,
      worktree: false,
      conversation: "technical",
    };
    await settings.writeWorkflowConfig(policy);
    await settings.writeWorkflowContext("ctx");
    await settings.writeWorkflowRules([["proposal", ["rule"]]]);
    await settings.writeWorkflowReview({ baseline: "extend", critical: [], warning: ["w"], suggestion: [] });
    expect(calls).toHaveLength(6);
    const missingRoot = calls.filter((c) => c.args?.root !== ROOT).map((c) => c.cmd);
    expect(missingRoot).toEqual([]);
    // 本機政策寫入把整組欄位以一個 fields 物件交給 command（design D4），含畫面選的對話用語
    // （spec「產出政策的對話用語選項」）。
    expect(calls.find((c) => c.cmd === "write_workflow_config")?.args).toEqual({ root: ROOT, fields: policy });
  });

  it("審查規則寫入只帶 review：context 與 rules 為 null（review-rules-config）", async () => {
    const { calls, invoke } = fakeInvoke();
    const settings = createLocalSession(ROOT, { invoke }).settings;
    const review = { baseline: "replace" as const, critical: ["c"], warning: [], suggestion: [] };
    await settings.writeWorkflowReview(review);
    expect(calls).toEqual([
      { cmd: "write_workflow_content", args: { root: ROOT, context: null, rules: null, review } },
    ]);
  });

  it("子代理模型寫入只帶 subagentModel：context、rules、review 為 null（desktop-subagent-model-page）", async () => {
    const { calls, invoke } = fakeInvoke();
    const settings = createLocalSession(ROOT, { invoke }).settings;
    const subagentModel = { review: { claude: "opus" }, verify: {}, choices: { codex: ["gpt-6.1-sol"] } };
    await settings.writeWorkflowSubagentModel(subagentModel);
    expect(calls).toEqual([
      {
        cmd: "write_workflow_content",
        args: { root: ROOT, context: null, rules: null, review: null, subagentModel },
      },
    ]);
  });

  it("產出流程五方法各自呼叫對應 command（desktop-schema-panel D2/D5/D6）", async () => {
    const { calls, invoke } = fakeInvoke();
    const settings = createLocalSession(ROOT, { invoke }).settings;
    await settings.readSchemas();
    await settings.writeWorkflowSchema("my-flow");
    await settings.forkSchema("spec-driven");
    await settings.createSchema("my-flow");
    await settings.revealSchema("/proj/a/speclink/schemas/my-flow");
    await settings.deleteSchema("my-flow");
    expect(calls.map((c) => c.cmd)).toEqual([
      "read_schemas",
      "write_workflow_schema",
      "fork_schema",
      "init_schema",
      "reveal_in_folder",
      "delete_schema",
    ]);
    expect(calls[0]?.args).toEqual({ root: ROOT });
    expect(calls[1]?.args).toEqual({ root: ROOT, name: "my-flow" });
    expect(calls[2]?.args).toEqual({ root: ROOT, source: "spec-driven" });
    expect(calls[3]?.args).toEqual({ root: ROOT, name: "my-flow" });
    // reveal 以快照給的絕對路徑為準，不帶 root、不自行拼路徑（D6）。
    expect(calls[4]?.args).toEqual({ path: "/proj/a/speclink/schemas/my-flow" });
    // 刪除收名稱、目標由 core 固定解析為專案層目錄（D7）。
    expect(calls[5]?.args).toEqual({ root: ROOT, name: "my-flow" });
  });

  it("events source only fires when the payload root equals its own root", async () => {
    const { invoke } = fakeInvoke();
    let handler: ((e: { payload: unknown }) => void) | undefined;
    const listen = async (event: string, h: (e: { payload: unknown }) => void) => {
      expect(event).toBe("workspace-changed");
      handler = h;
      return () => {
        handler = undefined;
      };
    };
    const session = createLocalSession(ROOT, { invoke, listen });
    let fired = 0;
    const unsubscribe = session.events.subscribe(() => {
      fired += 1;
    });
    await Promise.resolve(); // listen 為非同步掛載
    handler?.({ payload: "/proj/b" });
    expect(fired).toBe(0);
    handler?.({ payload: ROOT });
    expect(fired).toBe(1);
    unsubscribe();
    await Promise.resolve(); // 解除訂閱經 listen promise 傳遞
    handler?.({ payload: ROOT });
    expect(fired).toBe(1);
  });
});

describe("createRemoteSession checkoutRoot 落地邊界", () => {
  const info: RemoteOpenInfo = {
    projectKey: "demo",
    projectName: "Demo",
    repoKey: "backend",
    repoName: "Backend",
    capabilities: REMOTE_CAPS,
  };

  it("把 checkoutRoot 寫入 locator，但 locator key 維持 scope 身分", () => {
    const session = createRemoteSession("c1", info, "/work/backend", {
      invoke: fakeInvoke().invoke,
    });
    expect(session.locator).toEqual({
      kind: "remote",
      connectionId: "c1",
      projectId: "demo",
      repoId: "backend",
      checkoutRoot: "/work/backend",
    });
    expect(session.id).toBe("remote:c1/demo/backend");
  });

  it("checkoutRoot 不改變 capability 描述", () => {
    const invoke = fakeInvoke().invoke;
    expect(createRemoteSession("c1", info, "/work/backend", { invoke }).capabilities).toEqual(
      createRemoteSession("c1", info, undefined, { invoke }).capabilities,
    );
  });

  it("共用狀態投影依序裁決 recovery、connection state 與 ready", () => {
    const session = createRemoteSession("c1", info, undefined, { invoke: fakeInvoke().invoke });
    const restoring: RemoteWorkspaceRecoveryState = { status: "restoring", failure: null };
    const error: RemoteWorkspaceRecoveryState = {
      status: "error",
      failure: { kind: "unreachable", message: "offline", reason: null, status: null },
    };

    expect(remoteWorkspaceStatus(undefined, restoring)).toBe("restoring");
    expect(remoteWorkspaceStatus(undefined, error)).toBe("error");
    expect(remoteWorkspaceStatus(session, undefined)).toBe("ready");
    expect(
      remoteWorkspaceStatus(
        { ...session, connectionState: { connectionId: "c1", state: "offline", message: "x" } },
        undefined,
      ),
    ).toBe("offline");
    expect(
      remoteWorkspaceStatus(
        {
          ...session,
          connectionState: { connectionId: "c1", state: "needs-reauth", message: "x" },
        },
        undefined,
      ),
    ).toBe("needs-reauth");
  });
});

describe("upsertTab 以 locator key 去重（spec「同一專案重複開啟仍去重」）", () => {
  const local = (root: string): WorkspaceLocator => ({ kind: "local", root });
  const tab = (root: string, name = root): ProjectTab => ({
    locator: local(root),
    name,
    badge: null,
  });

  it("appends a tab with a distinct locator", () => {
    const tabs = upsertTab([tab("A")], { locator: local("B"), name: "B" });
    expect(tabs.map((t) => locatorKey(t.locator))).toEqual(["local:A", "local:B"]);
  });

  it("reopening the same locator updates in place without touching other tabs", () => {
    const tabs = upsertTab([tab("A", "old"), tab("B", "beta")], {
      locator: local("A"),
      name: "new",
    });
    expect(tabs.map((t) => locatorKey(t.locator))).toEqual(["local:A", "local:B"]);
    expect(tabs[0].name).toBe("new");
    expect(tabs[1].name).toBe("beta");
  });

  it("同一 remote scope 重綁 checkout 會原地覆寫 locator，不分裂分頁", () => {
    const oldLocator: WorkspaceLocator = {
      kind: "remote",
      connectionId: "c1",
      projectId: "demo",
      repoId: "backend",
      checkoutRoot: "/work/old",
    };
    const newLocator: WorkspaceLocator = { ...oldLocator, checkoutRoot: "/work/new" };
    const tabs = upsertTab([{ locator: oldLocator, name: "Demo/Backend", badge: null }], {
      locator: newLocator,
      name: "Demo/Backend",
    });
    expect(tabs).toHaveLength(1);
    expect(tabs[0].locator).toEqual(newLocator);
  });
});

describe("createRemoteSession 子代理模型寫入（desktop-subagent-model-page）", () => {
  it("送 remote_write_workflow_content、只帶 subagentModel，並附讀得的 expectedRevision；成功回新 revision", async () => {
    const calls: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    const invoke = async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> => {
      calls.push({ cmd, args });
      const results: Record<string, unknown> = {
        remote_read_settings: { app: { tools: [], customTools: [], parseError: null }, workflow: { revision: 7 } },
        remote_write_workflow_content: 8,
      };
      return results[cmd] as T;
    };
    const info: RemoteOpenInfo = {
      projectKey: "demo",
      projectName: "Demo",
      repoKey: "backend",
      repoName: "Backend",
      capabilities: REMOTE_CAPS,
    };
    const settings = createRemoteSession("c1", info, undefined, { invoke }).settings;
    await settings.readSettings();
    const subagentModel = { review: { claude: "opus" }, verify: {}, choices: {} };
    await expect(settings.writeWorkflowSubagentModel(subagentModel)).resolves.toBe(8);
    expect(calls.find((call) => call.cmd === "remote_write_workflow_content")?.args).toEqual({
      connectionId: "c1",
      project: "demo",
      repo: "backend",
      context: null,
      rules: null,
      review: null,
      subagentModel,
      expectedRevision: 7,
    });
  });
});
