// 搜尋的比對與排序。打開、選擇與導覽見 searchDialog.test.tsx。
import { describe, expect, it } from "vitest";

import { APP_MESSAGES } from "../i18n/messages";
import { entriesOf, lineOf, match, type ListedEntry, type Listing } from "../search";
import { API, item, listing, WEB } from "./listings";
import { project, row } from "./openApp";

const t = (key: string) => APP_MESSAGES["zh-TW"][key] ?? key;
const spec = (name: string, line: string | null, ...headings: string[]) => item("spec", name, line, { headings });

const agents = {
  web: [row({ address: "t17p" }), row({ address: "t18k", state: "blocked", name: { kind: "speclink", text: "bulk-export" } })],
  api: [row({ address: "t19a", name: { kind: "text", text: "" }, agent: "codex" }), row({ address: "t20b", agent: "terminal" })],
};

/** 兩個專案的名單裡，找 `query` 的結果：每一組的種類，與依序的「專案 名稱」。 */
function find(query: string, listings: Listing[] = [], current = WEB, rows = agents) {
  const projects = [project("acme-web", rows.web), project("acme-api", rows.api)];
  const read = Object.fromEntries(listings.map((one) => [one.project, one]));
  return match(entriesOf(projects, read, t), query, current).map(({ kind, entries }) => [
    kind,
    ...entries.map((entry) => `${entry.project.name} ${entry.name}`),
  ]);
}

/** 只有一份規格時，結果上寫的那一行。 */
function line(query: string, entry: ListedEntry) {
  const entries = entriesOf([project("acme-web")], { [WEB]: listing(WEB, entry) }, t);
  const [group] = match(entries, query, WEB);
  return lineOf(group.entries[0], query);
}

describe("還沒輸入", () => {
  it.each(["", "  "])("列出所有 agent，在等使用者的在最前面；一般終端機與其他種類都不列（%j）", (query) => {
    expect(find(query, [listing(WEB, item("change", "bulk-export"))])).toEqual([
      ["agent", "acme-web t18k", "acme-web t17p", "acme-api t19a"],
    ]);
  });

  it("沒有 agent 時沒有任何一組", () => {
    expect(find("", [], WEB, { web: [], api: [] })).toEqual([]);
  });
});

describe("找得到的內容", () => {
  it.each([
    ["名稱", "登入頁", ["acme-web t17p"]],
    ["編號", "T18K", ["acme-web t18k"]],
    ["標籤上的變更", "bulk", ["acme-web t18k"]],
    ["所屬專案", "acme-api", ["acme-api t19a"]],
    ["還不知道叫什麼時，畫面上寫的種類", "codex", ["acme-api t19a"]],
  ])("agent 比對%s", (_, query, found) => {
    expect(find(query)).toEqual([["agent", ...found]]);
  });

  it("agent 正在做的那一步不比對", () => {
    expect(find("測試都通過了")).toEqual([]);
  });

  const all = listing(
    API,
    item("change", "add-api-tokens", "同事要自己產生金鑰。"),
    item("discussion", "token-lifetime", "金鑰多久過期"),
    spec("api-rate-limit", "每個帳號每分鐘的請求上限。", "超過上限時回傳 429", "計數每分鐘歸零"),
    item("manual", "keys", "管理金鑰"),
    item("archived", "2026-06-30-add-audit-log"),
  );
  it.each([
    ["變更的名稱，不分大小寫", "API-Tokens", ["change", "acme-api add-api-tokens"]],
    ["變更的一行說明", "同事", ["change", "acme-api add-api-tokens"]],
    ["討論的名稱", "lifetime", ["discussion", "acme-api token-lifetime"]],
    ["討論的主題", "多久過期", ["discussion", "acme-api token-lifetime"]],
    ["規格的名稱", "rate", ["spec", "acme-api api-rate-limit"]],
    ["規格的用途", "每個帳號", ["spec", "acme-api api-rate-limit"]],
    ["規格的需求標題", "超過上限", ["spec", "acme-api api-rate-limit"]],
    ["手冊的頁面標題", "管理", ["manual", "acme-api keys"]],
    ["已封存的變更名稱", "audit", ["archived", "acme-api 2026-06-30-add-audit-log"]],
  ])("比對%s", (_, query, group) => {
    expect(find(query, [all])).toEqual([group]);
  });

  it.each([
    ["手冊的檔名", "keys"],
    ["封存的日期", "2026-06-30"],
    ["變更所在的專案", "acme-api add"],
  ])("%s不比對", (_, query) => {
    expect(find(query, [all], WEB, { web: [], api: [] })).toEqual([]);
  });

  it("好幾個詞時每個都要符合，可以在不同的地方，全形空白也算分開", () => {
    const web = listing(WEB, item("change", "add-export-queue", "大量匯出會逾時。"), item("change", "bulk-export", "整批匯出。"));
    expect(find("export queue", [web])).toEqual([["change", "acme-web add-export-queue"]]);
    expect(find("逾時　queue", [web])).toEqual([["change", "acme-web add-export-queue"]]);
  });

  it("已經移出清單的專案，記得的名單不再出現", () => {
    expect(find("notes", [listing("/work/gone", item("change", "notes"))])).toEqual([]);
  });
});

describe("結果上寫的那一行", () => {
  const limit = spec("api-rate-limit", "每分鐘的請求上限。", "超過上限時回傳 429", "上限依帳號計算");
  it.each([
    ["名稱符合時是說明", "rate", "每分鐘的請求上限。"],
    ["說明符合時是說明", "請求", "每分鐘的請求上限。"],
    ["需求標題符合時是那一條", "超過上限", "超過上限時回傳 429"],
    ["說明與標題都符合時是說明", "上限", "每分鐘的請求上限。"],
    ["符合最多詞的那一條", "上限 帳號", "上限依帳號計算"],
    ["名稱和標題各符合一個詞", "rate 429", "超過上限時回傳 429"],
  ])("%s", (_, query, expected) => {
    expect(line(query, limit)).toBe(expected);
  });

  it("沒有說明的規格只在標題符合時才有；已封存的寫日期", () => {
    expect(line("rate", spec("api-rate-limit", null, "超過上限"))).toBeNull();
    expect(line("超過", spec("api-rate-limit", null, "超過上限"))).toBe("超過上限");
    expect(line("audit", item("archived", "2026-06-30-add-audit-log"))).toBe("2026-06-30");
  });
});

describe("結果的排列", () => {
  it("分組的順序固定，和讀到的順序無關", () => {
    const names = ["archived", "manual", "spec", "discussion", "change"] as const;
    const web = listing(WEB, ...names.map((kind) => item(kind, kind === "archived" ? "2026-06-30-bulk" : "bulk", "bulk")));
    expect(find("bulk", [web]).map(([kind]) => kind)).toEqual(["agent", "change", "discussion", "spec", "manual", "archived"]);
  });

  it("名稱符合的先，再來是目前的專案，其他照原本的順序", () => {
    const web = listing(WEB, spec("sessions", "login 之後的狀態"), spec("login-page", null), spec("login-audit", null));
    const api = listing(API, spec("tokens", null, "login 時發出"), spec("login", null));
    const ranked = ["acme-web login-page", "acme-web login-audit", "acme-api login", "acme-web sessions", "acme-api tokens"];
    expect(find("login", [web, api])).toEqual([["spec", ...ranked]]);
    const fromApi = ["acme-api login", "acme-web login-page", "acme-web login-audit", "acme-api tokens", "acme-web sessions"];
    expect(find("login", [web, api], API)).toEqual([["spec", ...fromApi]]);
  });

  it("已封存的最近的在前，不分專案", () => {
    const web = listing(WEB, item("archived", "2026-06-30-login"), item("archived", "2026-06-01-login-page"));
    const api = listing(API, item("archived", "2026-07-02-login"), item("archived", "2026-06-15-login"));
    const newest = ["acme-api 2026-07-02-login", "acme-web 2026-06-30-login", "acme-api 2026-06-15-login", "acme-web 2026-06-01-login-page"];
    expect(find("login", [web, api], "")).toEqual([["archived", ...newest]]);
  });

  it("封存的資料夾名稱沒有日期：排在最後，不把名稱當成日期", () => {
    const old = item("archived", "legacy-import-login");
    const web = listing(WEB, old, item("archived", "2026-06-30-login"));
    expect(find("login", [web], "")).toEqual([["archived", "acme-web 2026-06-30-login", "acme-web legacy-import-login"]]);
    expect(lineOf(entriesOf([project("acme-web")], { [WEB]: listing(WEB, old) }, t)[0], "login")).toBeNull();
  });
});

it("10 個專案共 3,000 個項目，找一次遠低於 100 毫秒", () => {
  const projects = Array.from({ length: 10 }, (_, n) => project(`acme-${n}`));
  const headings = Array.from({ length: 8 }, (_, n) => `第 ${n} 條需求：超過上限時回傳的內容`);
  const entries = Array.from({ length: 300 }, (_, n) => spec(`capability-${n}`, `第 ${n} 份規格的用途，一句大約這麼長的說明。`, ...headings));
  const read = Object.fromEntries(projects.map(({ path }) => [path, listing(path, ...entries)]));
  const all = entriesOf(projects, read, t);
  expect(all).toHaveLength(3000);
  // 取最快的一次：同時在跑的其他測試會佔住處理器。
  const times = ["c", "上限", "capability 299 回傳", "沒有這個"].map((query) => {
    const runs = Array.from({ length: 5 }, () => {
      const began = performance.now();
      match(all, query, projects[3].path);
      return performance.now() - began;
    });
    return Math.min(...runs);
  });
  expect(Math.max(...times)).toBeLessThan(50);
});
