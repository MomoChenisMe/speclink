import { expect, it } from "vitest";

import { archivedName } from "../archived";

it("封存目錄的名稱去掉開頭的日期，名稱裡的日期不動", () => {
  expect(archivedName("2026-12-20-add-rate-limit")).toBe("add-rate-limit");
  expect(archivedName("2026-12-20-import-2025-01-01-data")).toBe("import-2025-01-01-data");
  expect(archivedName("add-rate-limit")).toBe("add-rate-limit");
});
