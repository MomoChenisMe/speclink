// 從 Finder 等其他 app 拖東西進來，全部由這裡接。Tauri 攔下了系統的拖放，網頁自己的拖放事件不會發生。
import { useEffect, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { detectPlatform } from "@speclink/ui";

/** 可以放開的區域：左欄收資料夾，終端機卡收圖片。 */
export type Zone = "projects" | "terminal";

/** 加在區域最外層的元素上。 */
export const dropZone = (zone: Zone) => ({ "data-drop-zone": zone });

/** 拖著東西經過時的外框；疊在內容上面，所以元素要是 `relative`。 */
export const DROP_OUTLINE =
  "after:pointer-events-none after:absolute after:inset-0 after:z-10 after:rounded-[inherit] after:border-2 after:border-primary";

/** 型別寫實體像素，但只有 Windows 給的是；macOS 與 Linux 給的已經是畫面的單位（wry 0.55.1）。 */
function zoneAt({ x, y }: { x: number; y: number }): Zone | null {
  const scale = detectPlatform() === "windows" ? window.devicePixelRatio : 1;
  // 對話框開著時找到的是它或它的遮罩，不在任何一區裡。
  const area = document.elementFromPoint(x / scale, y / scale)?.closest<HTMLElement>("[data-drop-zone]");
  return (area?.dataset.dropZone as Zone | undefined) ?? null;
}

/** 接收拖放，整個 app 只用一次。放開時呼叫那一區的動作，回傳現在經過哪一區。 */
export function useDropZone(onDrop: Record<Zone, (paths: string[]) => void>): Zone | null {
  const [over, setOver] = useState<Zone | null>(null);
  const latest = useRef(onDrop);
  latest.current = onDrop;
  useEffect(() => {
    const listening = getCurrentWebview().onDragDropEvent(({ payload }) => {
      const zone = payload.type === "leave" ? null : zoneAt(payload.position);
      setOver(payload.type === "drop" ? null : zone);
      if (payload.type === "drop" && zone) latest.current[zone](payload.paths);
    });
    return () => void listening.then((stop) => stop());
  }, []);
  return over;
}

/** 沒有收下的檔案或資料夾；`reason` 是介面字典的鍵，或系統與 hc 的原文。 */
export interface Refused {
  path: string;
  reason: string;
}

/** 說明沒有收下哪些：相同的原因寫成一行，後面列出名稱。 */
export function explain(refused: Refused[], t: (key: string) => string): string {
  const names = new Map<string, string[]>();
  for (const { path, reason } of refused) {
    const name = path.split(/[\\/]/).filter(Boolean).pop() ?? path;
    names.set(reason, [...(names.get(reason) ?? []), name]);
  }
  return [...names].map(([reason, which]) => `${t(reason)}：${which.join("、")}`).join("\n");
}
