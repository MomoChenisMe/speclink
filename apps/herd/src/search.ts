// 跨專案的搜尋：名單從後端逐一專案讀進來，在這裡比對與排序。只找名稱、一行說明與需求標題，不找全文。
import { useEffect, useRef, useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";
import { archivedName, matchesQuery } from "@speclink/ui";

import { nameText, stepText } from "./components/TerminalRow";
import type { Project, Row } from "./herdState";

/** 結果的分組，依這個順序。 */
export const KINDS = ["agent", "change", "discussion", "spec", "manual", "archived"] as const;
export type Kind = (typeof KINDS)[number];

/** 後端讀到的一項，欄位的意義見 apps/herd/core/src/search.rs。 */
export interface ListedEntry {
  kind: Exclude<Kind, "agent">;
  name: string;
  line: string | null;
  headings?: string[];
  worktree?: string;
}

/** 一個專案的名單。 */
export interface Listing {
  project: string;
  entries: ListedEntry[];
  /** 讀不到的原因；讀得到的那一部分仍在 `entries`。 */
  failed: string | null;
}

/** 每個專案讀到的名單，以專案的資料夾為鍵；還沒讀到的沒有。 */
export type Listings = Record<string, Listing | undefined>;

interface Findable {
  project: Project;
  /** 打開它要用的名稱：agent 是編號，手冊是檔名，已封存的帶日期。 */
  name: string;
  /** 畫面上的名稱。 */
  title: string;
  /** 和名稱一樣看待、但不是名稱的：agent 的編號與專案。 */
  aliases: string[];
  line: string | null;
  headings: string[];
  /** 不比對，只在沒有說明時寫出來：agent 正在做的事、封存的日期。 */
  note: string | null;
}

/** 可以找到的一項。 */
export type Entry = Findable & ({ kind: "agent"; row: Row } | { kind: ListedEntry["kind"]; worktree?: string });

/** 一組結果。 */
export interface Group {
  kind: Kind;
  entries: Entry[];
}

const agentEntry = (project: Project, row: Row, t: (key: string) => string): Entry => ({
  kind: "agent",
  project,
  name: row.address,
  title: nameText(row, t),
  aliases: [row.address, project.name],
  line: null,
  headings: [],
  note: stepText(row, t),
  row,
});

function listedEntry(project: Project, { kind, name, line, headings = [], worktree }: ListedEntry): Entry {
  const entry = { kind, project, name, title: name, aliases: [], line, headings, note: null, worktree };
  // 手冊的檔名畫面上看不到，只比對標題。
  if (kind === "manual") return { ...entry, title: line ?? name, line: null };
  if (kind !== "archived") return entry;
  const title = archivedName(name);
  // 手動放進去的資料夾，名稱不一定有日期。
  return { ...entry, title, note: title === name ? null : name.slice(0, 10) };
}

/** 清單上每個專案的 agent，與已經讀到的名單。 */
export function entriesOf(projects: Project[], listings: Listings, t: (key: string) => string): Entry[] {
  const agents = projects.flatMap((project) =>
    project.rows.filter(({ agent }) => agent !== "terminal").map((row) => agentEntry(project, row, t)),
  );
  const listed = projects.flatMap((project) => (listings[project.path]?.entries ?? []).map((one) => listedEntry(project, one)));
  // 好幾個專案的合在一起時也要最近的在前；沒有日期的在最後。
  const archived = listed.filter(({ kind }) => kind === "archived").sort((a, b) => (b.note ?? "").localeCompare(a.note ?? ""));
  return [...agents, ...listed.filter(({ kind }) => kind !== "archived"), ...archived];
}

export const wordsOf = (query: string) => query.split(/\s+/).filter(Boolean);

/** 每個詞都符合的，依種類分組；名稱符合的在前，再來是 `current` 這個專案的。還沒輸入時是所有 agent，在等使用者的在前。 */
export function match(entries: Entry[], query: string, current: string | undefined): Group[] {
  const words = wordsOf(query);
  /** 越小越前面；不符合的是 null。 */
  const rankOf = (entry: Entry): number | null => {
    if (words.length === 0) return entry.kind === "agent" ? Number(entry.row.state !== "blocked") : null;
    const { project, title, aliases, line, headings } = entry;
    const names = [title, ...aliases];
    const elsewhere = Number(project.path !== current);
    if (words.every((word) => matchesQuery(word, ...names))) return elsewhere;
    return words.every((word) => matchesQuery(word, ...names, line, ...headings)) ? 2 + elsewhere : null;
  };
  const found = entries.flatMap((entry) => {
    const rank = rankOf(entry);
    return rank === null ? [] : { entry, rank };
  });
  found.sort((a, b) => a.rank - b.rank);
  const groups = KINDS.map((kind) => ({ kind, entries: found.filter((one) => one.entry.kind === kind).map(({ entry }) => entry) }));
  return groups.filter(({ entries }) => entries.length > 0);
}

/** 結果上寫的那一行：說明與需求標題裡，符合最多詞的那一個。 */
export function lineOf({ line, headings, note }: Entry, query: string): string | null {
  const words = wordsOf(query);
  const count = (text: string | null) => words.filter((word) => matchesQuery(word, text)).length;
  return headings.reduce((best, heading) => (count(heading) > count(best) ? heading : best), line) ?? note;
}

/** 讀名單的時機：搜尋打開時才讀，讀到的記住；之後每次打開先用記住的，同時在背景重讀。 */
export function useListings(projects: Project[], isOpen: boolean) {
  const [listings, setListings] = useState<Listings>({});
  /** 最近一次整個讀不起來的原因；`t()` 的鍵或系統的原文。 */
  const [problem, setProblem] = useState<string | null>(null);
  const queue = useRef(Promise.resolve());
  const latest = useRef(0);
  const paths = JSON.stringify(projects.map(({ path }) => path));
  useEffect(() => {
    if (!isOpen) return;
    const mine = ++latest.current;
    setProblem(null);
    queue.current = queue.current.then(async () => {
      // 上一次還在讀的時候又打開了好幾次，之後只補讀一次。
      if (mine !== latest.current) return;
      const channel = new Channel<Listing>((one) => setListings((now) => ({ ...now, [one.project]: one })));
      await invoke("search_entries", { listings: channel }).catch((reason) => setProblem(String(reason)));
    });
  }, [isOpen, paths]);
  return { listings, problem };
}
