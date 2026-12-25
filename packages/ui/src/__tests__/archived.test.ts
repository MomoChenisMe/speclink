import { expect, it } from "vitest";

import { archivedName, latestArchived } from "../archived";

it("封存目錄的名稱去掉開頭的日期，名稱裡的日期不動", () => {
  expect(archivedName("2026-12-20-add-rate-limit")).toBe("add-rate-limit");
  expect(archivedName("2026-12-20-import-2025-01-01-data")).toBe("import-2025-01-01-data");
  expect(archivedName("add-rate-limit")).toBe("add-rate-limit");
});

it("名稱封存過好幾次時，是最近的那一份，和清單的順序無關", () => {
  // 手動放進封存資料夾的，沒有日期。
  const dates = ["2026-06-01", "2026-12-20", ""];
  const list = [...dates.map((date) => ({ date, name: "bump-deps" })), { date: "2026-12-24", name: "add-login" }, { date: "", name: "notes" }];
  expect(latestArchived(list, "bump-deps")).toBe(list[1]);
  expect(latestArchived([...list].reverse(), "bump-deps")).toBe(list[1]);
  expect(latestArchived(list, "notes")).toBe(list[4]);
  expect(latestArchived(list, "bump")).toBeUndefined();
});
