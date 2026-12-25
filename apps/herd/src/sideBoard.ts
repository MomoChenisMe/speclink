// 還沒標記的 agent 旁邊的看板清單：怎麼分組、哪幾組打開著，以及每個終端機打開了哪一項。
import { useState } from "react";
import { changeStage, isCollapsedPromoted, type ChangeItem, type DiscussionItem, type Stage } from "@speclink/ui";

import type { Board } from "./board";
import { workOf, type Marked } from "./detail";
import type { Row } from "./herdState";

/** 使用者還沒動過時，每一組有沒有打開。 */
const STARTS_OPEN = { proposed: true, "in-progress": true, ready: true, discussions: true, promoted: false };

export type GroupId = keyof typeof STARTS_OPEN;

export type BoardItem = { change: ChangeItem; discussion?: never } | { change?: never; discussion: DiscussionItem };

export interface BoardGroup {
  id: GroupId;
  items: BoardItem[];
}

/** 由上到下的每一組，組裡的順序和看板相同；沒有已轉出的討論時沒有那一組。 */
export function boardGroups({ changes, discussions: { active } }: Board): BoardGroup[] {
  const at = (id: Stage) => ({ id, items: changes.filter((one) => changeStage(one) === id).map((change) => ({ change })) });
  const talks = (id: GroupId, isPromoted: boolean) => ({
    id,
    items: active.filter((one) => isCollapsedPromoted(one) === isPromoted).map((discussion) => ({ discussion })),
  });
  const promoted = talks("promoted", true);
  return [at("proposed"), at("in-progress"), at("ready"), talks("discussions", false), ...(promoted.items.length > 0 ? [promoted] : [])];
}

const STORAGE_KEY = "speclink-herd.side-board";

/** 使用者打開或收起過的那幾組。 */
type Groups = Partial<Record<GroupId, boolean>>;

/** 沒有動過、值被改壞，或儲存區不能用的那幾組不在裡面。 */
export function readGroups(storage: Storage = localStorage): Groups {
  try {
    const stored = Object.entries(JSON.parse(storage.getItem(STORAGE_KEY)!) ?? {});
    return Object.fromEntries(stored.filter(([key, isOpen]) => key in STARTS_OPEN && typeof isOpen === "boolean"));
  } catch {
    return {};
  }
}

/** 儲存區不能用時略過：這次照常，下次打開回到一開始的狀態。 */
export function writeGroups(groups: Groups, storage: Storage = localStorage): void {
  try {
    storage.setItem(STORAGE_KEY, JSON.stringify(groups));
  } catch {
    // 見上。
  }
}

/**
 * 看板清單停在哪裡。哪幾組打開著由所有專案共用；打開了哪一項是每個終端機各記一份，關掉 app 就忘記。
 * `rows` 是全部的終端機：有了標記的就忘記它打開的那一項，之後清掉標記時回到清單。
 */
export function useSideBoard(rows: Row[]) {
  const [groups, setGroups] = useState(readGroups);
  const [picked, setPicked] = useState<Record<string, Marked | undefined>>({});
  const pick = (address: string, item: Marked | undefined) => setPicked((all) => ({ ...all, [address]: item }));
  const marked = rows.find((row) => picked[row.address] && workOf(row));
  if (marked) pick(marked.address, undefined);
  const isOpen = (id: GroupId) => groups[id] ?? STARTS_OPEN[id];
  return {
    isOpen,
    toggle: (id: GroupId) => {
      const next = { ...groups, [id]: !isOpen(id) };
      setGroups(next);
      writeGroups(next);
    },
    picked: (address: string) => picked[address] ?? null,
    pick,
  };
}

export type SideBoardState = ReturnType<typeof useSideBoard>;
