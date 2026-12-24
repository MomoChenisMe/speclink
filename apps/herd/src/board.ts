// 看板的資料與動作。欄位的意義見 apps/herd/core/src/board.rs，卡片的欄位見 @speclink/ui 的 ChangeItem 與 DiscussionItem。
import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ArchivedItem, CardKind, ChangeListPayload, DiscussionLists, SearchHit } from "@speclink/ui";

export interface Board extends ChangeListPayload {
  discussions: DiscussionLists;
  archivedChanges: ArchivedItem[];
  /** 規格資料夾的名稱。 */
  specDir: string;
  /** 專案開著 worktree 流程。 */
  worktree: boolean;
}

/** 失敗時 reject 一行字串：介面字典的鍵，或系統與引擎的原文；用 t() 顯示。 */
export const board = {
  read: (project: string) => invoke<Board>("read_board", { project }),
  /** 監看這個專案，改變時收到 `project-changed`；null 時停止。 */
  watch: (project: string | null) => invoke<void>("watch_board", { project }),
  /** 文件的全文裡找得到 `query` 的卡片。 */
  search: (project: string, query: string) => invoke<SearchHit[]>("search_board", { project, query }),
  /** 移到同一欄的 `prev` 與 `next` 之間；null 是欄頂或欄底。 */
  reorder: (project: string, kind: CardKind, id: string, prev: string | null, next: string | null) =>
    invoke<void>("reorder_card", { project, kind, id, prev, next }),
  /** 已經有做過的痕跡時，原因要用 `toRevertError` 讀。 */
  revert: (project: string, change: string) => invoke<void>("revert_change", { project, change }),
  /** 換掉 agent 標記的變更；null 是不標記。 */
  setWork: (address: string, change: string | null) => invoke<void>("set_work_change", { address, change }),
};

/** 打字停這麼久才查文件的全文。 */
const SEARCH_AFTER_MS = 200;

interface Shown {
  /** 最後一次讀到的；還沒讀到時是 null。 */
  data: Board | null;
  /** 最近一次讀不到的原因。 */
  problem: string | null;
}

/** 專案的看板，檔案改變時自動更新。使用者每次點專案，`visit` 都不同，會重讀一次。 */
export function useBoard(project: string, visit: number) {
  const [shown, setShown] = useState<Shown>({ data: null, problem: null });
  const dragging = useRef(false);
  /** 有還沒讀進來的改變。 */
  const stale = useRef(false);
  const run = useRef({ read: () => {}, follow: () => {} });

  useEffect(() => {
    let live = true;
    let reading = false;
    let first = true;
    const read = async () => {
      stale.current = true;
      if (reading) return;
      reading = true;
      while (live && stale.current && !dragging.current) {
        stale.current = false;
        const next = await board.read(project).then(
          (data): Shown => ({ data, problem: null }),
          (reason): Partial<Shown> => ({ problem: String(reason) }),
        );
        // 讀的時候開始拖曳了：這時換掉卡片會打斷拖曳，放開之後再讀。
        if (dragging.current) stale.current = true;
        else if (live) setShown((now) => ({ ...now, ...next }));
      }
      reading = false;
    };
    const listening = listen<string>("project-changed", ({ payload }) => {
      if (live && payload === project) void follow();
    });
    // 先聽、再監看、最後才讀，中間的改變才不會漏掉。檔案改變之後再監看一次：可能多了或少了 worktree。
    const follow = async () => {
      await listening;
      if (!live) return;
      // 剛打開時不等監看，掛好之後再補讀：監看要排隊，上一個專案很慢時會卡住這一個。
      if (first) void read();
      first = false;
      // 監看掛不上時照樣能看，只是不會自己更新。
      await board.watch(project).catch(() => {});
      await read();
    };
    run.current = { read: () => void read(), follow: () => void follow() };
    return () => {
      live = false;
      void listening.then((stop) => stop());
      void board.watch(null).catch(() => {});
    };
  }, [project]);
  useEffect(() => run.current.follow(), [project, visit]);

  const refresh = useCallback(() => run.current.read(), []);
  /** 拖曳中先不更新，放開之後再補。 */
  const hold = useCallback((active: boolean) => {
    dragging.current = active;
    if (!active && stale.current) run.current.read();
  }, []);
  return { ...shown, refresh, hold };
}

/** 不一定在主區的專案的看板；裡面有 agent 標記了變更時，後端會通知改變。還沒讀到時是 null。 */
export function useFollowedBoard(project: string): Board | null {
  const [data, setData] = useState<Board | null>(null);
  useEffect(() => {
    let live = true;
    let asked = 0;
    let shown = 0;
    const read = async () => {
      if (!live) return;
      const turn = ++asked;
      // 讀不到時留著上一次的。
      const next = await board.read(project).catch(() => null);
      // 先問的可能比較晚回來，不能蓋掉新的。
      if (!live || !next || turn < shown) return;
      shown = turn;
      setData(next);
    };
    const listening = listen<string>("work-changed", ({ payload }) => void (payload === project && read()));
    // 先聽才讀，中間的改變才不會漏掉。
    void listening.then(read);
    return () => {
      live = false;
      void listening.then((stop) => stop());
    };
  }, [project]);
  return data;
}

/** 文件的全文裡找得到 `query` 的卡片。查不到或失敗時是空的，看板仍然比對名稱與描述。 */
export function useSearch(project: string, query: string): SearchHit[] {
  const [hits, setHits] = useState<SearchHit[]>([]);
  useEffect(() => {
    if (!query.trim()) {
      setHits([]);
      return;
    }
    let live = true;
    const show = (found: SearchHit[]) => live && setHits(found);
    const timer = setTimeout(() => void board.search(project, query).then(show, () => show([])), SEARCH_AFTER_MS);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [project, query]);
  return hits;
}
