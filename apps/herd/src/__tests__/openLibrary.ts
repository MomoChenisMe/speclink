// 規格、手冊與已封存三頁的假資料；檔案的內容放在 `Library` 裡，測試可以中途改，像 agent 改了檔案。
import type { ArchivedItem, ManualIndex, ManualPageItem, SpecItem } from "@speclink/ui";

export const specItem = (id: string, extra: Partial<SpecItem> = {}): SpecItem => ({
  id,
  modifiedAt: "2026-12-20",
  requirementCount: 1,
  purposeExcerpt: `${id} 的說明`,
  purposeTbd: false,
  traceCount: 1,
  ...extra,
});

/** 只有一條需求的規格，由 `source` 這個變更寫的。 */
export const specText = (id: string, source: string, purpose = `${id} 的內文`) => `# ${id} Specification

## Purpose

${purpose}

## Requirements

### Requirement: 每分鐘的上限

超過時 SHALL 回傳 429。

#### Scenario: 第 61 次

- **WHEN** 同一分鐘送出第 61 次
- **THEN** 回傳 429

<!-- @trace
source: ${source}
updated: 2026-12-20T10:00:00+08:00
-->
`;

export const manualItem = (slug: string, title: string, extra: Partial<ManualPageItem> = {}): ManualPageItem => ({
  slug,
  title,
  section: "日常操作",
  order: 1,
  keywords: [],
  sources: [],
  generated: "2026-12-01",
  stale: false,
  ...extra,
});

export const manualIndex = (...pages: ManualPageItem[]): ManualIndex => ({
  present: pages.length > 0,
  reason: null,
  pages,
  uncoveredNew: [],
  malformed: [],
});

/** 2026-12-20 封存的變更。 */
export const archivedItem = (name: string, extra: Partial<ArchivedItem> = {}): ArchivedItem => ({
  datedName: `2026-12-20-${name}`,
  date: "2026-12-20",
  name,
  ...extra,
});

export interface Library {
  specs: SpecItem[];
  manual: ManualIndex;
  /** 以 `spec/名稱`、`manual/檔名`、`封存目錄/檔案` 為鍵；`Error` 是檔案在、讀不到。 */
  files: Record<string, string | Error | undefined>;
  /** 清單讀不到的原因。 */
  problems: { specs?: string; manual?: string };
}

const read = (found: string | Error | undefined) => (found instanceof Error ? Promise.reject(found.message) : (found ?? null));

/** 讀 `library` 的 command。 */
export const reads = (library: Library) => ({
  list_specs: () => (library.problems.specs ? Promise.reject(library.problems.specs) : { specs: library.specs }),
  spec_document: ({ name }: Record<string, unknown>) => read(library.files[`spec/${name}`]),
  list_manual_pages: () => (library.problems.manual ? Promise.reject(library.problems.manual) : library.manual),
  manual_page: ({ slug }: Record<string, unknown>) => read(library.files[`manual/${slug}`]),
  archived_document: ({ change, artifact }: Record<string, unknown>) => read(library.files[`${change}/${artifact}`]),
  archived_capabilities: ({ change }: Record<string, unknown>) =>
    Object.keys(library.files).flatMap((path) => path.match(`^${change}/specs/([^/]+)/`)?.[1] ?? []),
  archived_ticket: () => null,
});

/** 兩份規格、兩頁手冊，和寫了 `api-rate-limit` 的已封存變更。 */
export const acme = (): Library => ({
  specs: [specItem("api-rate-limit"), specItem("export-csv")],
  manual: manualIndex(
    manualItem("index", "手冊首頁"),
    manualItem("export", "匯出", { order: 2, keywords: ["csv"], sources: ["api-rate-limit"] }),
  ),
  files: {
    "spec/api-rate-limit": specText("api-rate-limit", "add-rate-limit"),
    "spec/export-csv": specText("export-csv", "add-export"),
    "manual/index": "# 手冊首頁\n\n從這裡開始，先看[匯出](export.md)。\n",
    "manual/export": "# 匯出\n\n按「匯出」下載。\n",
    "2026-12-20-add-rate-limit/proposal.md": "## Why\n\n有人一直重試。\n",
    "2026-12-20-add-rate-limit/tasks.md": "## 1. 限制\n\n- [x] 1.1 計數\n",
    "2026-12-20-add-rate-limit/specs/api-rate-limit/spec.md": "## ADDED Requirements\n\n### Requirement: 每分鐘的上限\n\n超過時 SHALL 回傳 429。\n",
  },
  problems: {},
});
