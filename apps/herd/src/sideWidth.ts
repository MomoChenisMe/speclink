// 終端機右邊那一欄多寬。和寬度有關的數字都在這裡；單位是 px，`area` 是終端機與右欄合起來的寬度。
import type { Marked } from "./detail";

/** 終端機的 80 欄與 60 欄（一欄最寬 8.5px），加上卡片外的留白、邊、內距與捲軸。沒拖過時留 80 欄，拖的時候最少留 60 欄。 */
const [TERMINAL_80, TERMINAL_60] = [736, 566];
/** 右欄最窄多寬。 */
const LEAST = 380;
/** 沒拖過時占 `area` 的多少，與最寬多寬。 */
const DEFAULT = { change: { share: 0.36, most: 440 }, discussion: { share: 0.35, most: 400 } };

export interface SideWidth {
  now: number;
  /** 拖得到的最窄與最寬。 */
  least: number;
  most: number;
}

/** 放得下終端機 80 欄加上最窄的右欄。 */
export const hasRoomFor = (area: number) => area >= TERMINAL_80 + LEAST;

/** `chosen` 是使用者決定的寬度，還沒決定過時是 null。放不下右欄時回傳 null。 */
export function sideWidth(area: number, kind: Marked["kind"], chosen: number | null): SideWidth | null {
  if (!hasRoomFor(area)) return null;
  const most = area - TERMINAL_60;
  const { share, most: widest } = DEFAULT[kind];
  const wanted = chosen === null ? Math.min(area * share, widest, area - TERMINAL_80) : Math.min(chosen, most);
  return { now: Math.round(Math.max(wanted, LEAST)), least: LEAST, most };
}

const STORAGE_KEY = "speclink-herd.side-width";

/** 使用者決定的寬度；還沒決定過、值被改壞，或儲存區不能用時是 null。 */
export function readSideWidth(storage: Storage = localStorage): number | null {
  try {
    const width = Number(storage.getItem(STORAGE_KEY));
    return Number.isFinite(width) && width > 0 ? width : null;
  } catch {
    return null;
  }
}

/** 記住使用者決定的寬度，null 是忘記它。儲存區不能用時略過：這次照常，下次打開回到預設。 */
export function writeSideWidth(width: number | null, storage: Storage = localStorage): void {
  try {
    if (width === null) storage.removeItem(STORAGE_KEY);
    else storage.setItem(STORAGE_KEY, String(width));
  } catch {
    // 見上。
  }
}
