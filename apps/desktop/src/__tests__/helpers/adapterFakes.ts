// 測試共用的假 adapter：每個方法都有安全的預設，個別測試只覆寫它在意的方法。介面新增方法時
// 只要補這裡，各測試的假物件不必逐一跟著改。
import { vi } from "vitest";

import type { ConnectionsAdapter, MarkerLocation } from "../../adapter/connections";
import type { WorkspaceAdapter } from "../../adapter/workspace";

/** 假的 markerLocation：照 Rust 那條位址規則的樣子切測試用的網址——伺服器根切在
 * `/api/speclink/v1` 之前、主機轉小寫、路徑與埠照原樣、專案代號解碼。真的規則只有 Rust
 * 那一份；失敗時和 Rust 一樣以字串 reject。 */
export async function fakeMarkerLocation(url: string): Promise<MarkerLocation> {
  const match = /^(https?:\/\/[^/]+)(.*?)\/api\/speclink\/v1\/projects\/([^/]+)/i.exec(url);
  if (!match) throw "remote marker 的 url 未包含 project 識別";
  return { serverRoot: `${match[1].toLowerCase()}${match[2]}`, project: decodeURIComponent(match[3]) };
}

/** 假 connections adapter：清單為空、連線檢查回 online、狀態訂閱不會送事件。 */
export function fakeConnectionsAdapter(over: Partial<ConnectionsAdapter> = {}): ConnectionsAdapter {
  return {
    list: vi.fn().mockResolvedValue([]),
    add: vi.fn(),
    remove: vi.fn().mockResolvedValue(undefined),
    loginStart: vi.fn(),
    loginCancel: vi.fn().mockResolvedValue(undefined),
    patLogin: vi.fn(),
    logout: vi.fn().mockResolvedValue({ revokedOnServer: true, patNotice: false }),
    scopes: vi.fn().mockResolvedValue({ projects: [] }),
    checkConnection: vi.fn(async (connectionId: string) => ({ connectionId, state: "online" as const, message: null })),
    onConnectionState: vi.fn().mockResolvedValue(() => {}),
    markerLocation: vi.fn(fakeMarkerLocation),
    inspectCheckout: vi.fn(),
    bindCheckout: vi.fn(),
    ...over,
  };
}

/** 假 workspace adapter：不是專案目錄、沒有啟動目錄、背景探測成功。 */
export function fakeWorkspaceAdapter(over: Partial<WorkspaceAdapter> = {}): WorkspaceAdapter {
  return {
    openProject: vi.fn().mockRejectedValue("not a project"),
    initProject: vi.fn(),
    startupDir: vi.fn().mockRejectedValue("no startup dir"),
    projectStats: vi.fn().mockResolvedValue({ pendingWrapUp: 0 }),
    watchWorkspace: vi.fn().mockResolvedValue(undefined),
    pickFolder: vi.fn().mockResolvedValue(null),
    saveRecentProjects: vi.fn().mockResolvedValue(undefined),
    ...over,
  } as unknown as WorkspaceAdapter;
}
