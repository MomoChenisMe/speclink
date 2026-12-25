// 看板的資料與動作。欄位的意義見 apps/herd/core/src/board.rs，卡片的欄位見 @speclink/ui 的 ChangeItem 與 DiscussionItem。
import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ArchivedItem, BoardMode, CardKind, ChangeListPayload, DiscussionLists, SearchHit } from "@speclink/ui";

export interface Board extends ChangeListPayload {
  discussions: DiscussionLists;
  archivedChanges: ArchivedItem[];
  /** 規格資料夾的名稱。 */
  specDir: string;
  /** 專案開著 worktree 流程。 */
  worktree: boolean;
}

/** 「變更」頁的看法：看板、路線圖，或手動驗收。 */
export type ViewMode = BoardMode | "checks";

/** 失敗時 reject 一行字串：介面字典的鍵，或系統與引擎的原文；用 t() 顯示。 */
export const board = {
  read: (project: string) => invoke<Board>("read_board", { project }),
  /** 監看這個專案，改變時收到 `project-changed`；null 時停止。 */
  watch: (project: string | null) => invoke<void>("watch_board", { project }),
  /** 文件的全文裡找得到 `query` 的卡片。 */
  search: (project: string, query: string) => invoke<SearchHit[]>("search_board", { project, query }),
  /** 結論註明這一刀的提案要先等什麼；沒有註明時是 null。 */
  cutWaits: (project: string, discussion: string, cut: string) =>
    invoke<string | null>("cut_waits", { project, discussion, cut }),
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

/** `project` 的看板，以及到目前為止讀過幾次。 */
type Reads = Shown & { project: string; reads: number };

const unread = (project: string): Reads => ({ project, data: null, problem: null, reads: 0 });

/**
 * 讀一個專案的看板。一次只讀一份，舊的回應才不會蓋掉新的；讀的時候又要讀的，合成讀完之後的那一次。
 * `read` 等到呼叫之後才開始的那一次讀完。`isHeld` 成立時先不讀也不換掉畫面，放開之後呼叫 `catchUp`。
 */
function boardReader(project: string, show: (next: Partial<Shown>) => void, isHeld = () => false) {
  let live = true;
  /** 擋著的時候要讀的，放開之後要補。 */
  let missed = false;
  let reading: Promise<void> | null = null;
  let next: Promise<void> | null = null;
  const readOnce = async () => {
    const found = await board.read(project).then(
      (data): Partial<Shown> => ({ data, problem: null }),
      (reason): Partial<Shown> => ({ problem: String(reason) }),
    );
    reading = null;
    if (isHeld()) missed = true;
    else if (live) show(found);
  };
  const read = async (): Promise<void> => {
    if (!live) return;
    if (isHeld()) {
      missed = true;
      return;
    }
    if (!reading) return (reading = readOnce());
    next ??= reading.then(() => {
      next = null;
      return read();
    });
    return next;
  };
  const catchUp = () => {
    if (!missed) return;
    missed = false;
    void read();
  };
  return { read, catchUp, stop: () => void (live = false) };
}

/** 後端以 `event` 說這個專案改變時呼叫 `onChange`。`ready` 是開始聽了：先聽才讀，中間的改變才不會漏掉。 */
function onChanged(event: string, project: string, onChange: () => void) {
  let live = true;
  const ready = listen<string>(event, ({ payload }) => {
    if (live && payload === project) onChange();
  });
  const stop = () => {
    live = false;
    void ready.then((unlisten) => unlisten());
  };
  return { ready, stop };
}

/** 正在監看的專案，每個地方一項。後端一次只看一個；技能跳窗和它後面的看板會同時看同一個。 */
const followed: string[] = [];

/**
 * 監看一個專案，改變時呼叫 `onChange`；`follow` 再監看一次並呼叫。
 * 先聽、再監看、最後才呼叫，中間的改變才不會漏掉。
 */
export function followProject(project: string, onChange: () => void) {
  let live = true;
  // 檔案改變之後再監看一次：可能多了或少了 worktree。
  const follow = async () => {
    await changed.ready;
    if (!live) return;
    // 監看掛不上時照樣能看，只是不會自己更新。
    await board.watch(project).catch(() => {});
    if (live) onChange();
  };
  const changed = onChanged("project-changed", project, () => void follow());
  followed.push(project);
  const stop = () => {
    live = false;
    changed.stop();
    followed.splice(followed.indexOf(project), 1);
    if (!followed.includes(project)) void board.watch(null).catch(() => {});
  };
  return { ready: changed.ready, follow: () => void follow(), stop };
}

/** 專案的看板，檔案改變時自動更新；換專案時從還沒讀到開始。使用者每次點專案，`visit` 都不同，會重讀一次。 */
export function useBoard(project: string, visit: number) {
  const [latest, setLatest] = useState(() => unread(project));
  const { data, problem, reads } = latest.project === project ? latest : unread(project);
  const dragging = useRef(false);
  const run = useRef({ read: async () => {}, catchUp: () => {}, follow: () => {} });

  useEffect(() => {
    // 拖曳中換掉卡片會打斷拖曳。
    const show = (next: Partial<Shown>) =>
      setLatest((now) => {
        const before = now.project === project ? now : unread(project);
        return { ...before, ...next, reads: before.reads + 1 };
      });
    const { read, catchUp, stop } = boardReader(project, show, () => dragging.current);
    const changes = followProject(project, () => void read());
    // 剛打開時不等監看，掛好之後再補讀：監看要排隊，上一個專案很慢時會卡住這一個。
    void changes.ready.then(read);
    run.current = { read, catchUp, follow: changes.follow };
    return () => {
      stop();
      changes.stop();
    };
  }, [project]);
  useEffect(() => run.current.follow(), [project, visit]);

  const refresh = useCallback(() => run.current.read(), []);
  /** 拖曳中先不更新，放開之後再補。 */
  const hold = useCallback((active: boolean) => {
    dragging.current = active;
    if (!active) run.current.catchUp();
  }, []);
  return { data, problem, reads, refresh, hold };
}

/** 不一定在主區的專案的看板；裡面有 agent 標記了變更或討論時，後端會通知改變。 */
export function useFollowedBoard(project: string): Shown {
  const [shown, setShown] = useState<Shown>({ data: null, problem: null });
  useEffect(() => {
    const { read, stop } = boardReader(project, (next) => setShown((now) => ({ ...now, ...next })));
    const changed = onChanged("work-changed", project, () => void read());
    void changed.ready.then(read);
    return () => {
      stop();
      changed.stop();
    };
  }, [project]);
  return shown;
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
