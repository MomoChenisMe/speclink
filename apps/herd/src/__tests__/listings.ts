// 搜尋測試共用的名單，樣子和後端送來的一樣。
import type { ListedEntry, Listing } from "../search";

export const WEB = "/work/acme-web";
export const API = "/work/acme-api";

export const item = (kind: ListedEntry["kind"], name: string, line: string | null = null, extra: Partial<ListedEntry> = {}): ListedEntry => ({ kind, name, line, ...extra });
export const listing = (path: string, ...entries: ListedEntry[]): Listing => ({ project: path, entries, failed: null });
