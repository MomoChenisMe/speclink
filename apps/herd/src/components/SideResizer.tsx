import { useEffect, useRef, useState, type KeyboardEvent as KeyPress } from "react";
import { useI18n } from "@speclink/ui";

import type { SideWidth } from "../sideWidth";

/** 按一次方向鍵變多少。 */
const STEP = 16;

export interface SideResizerProps {
  /** 右欄現在的寬度，與拖得到的範圍。 */
  size: SideWidth;
  /** 按住分隔線時的寬度；放開或取消時是 null。 */
  onDrag: (width: number | null) => void;
  /** 決定了新的寬度；null 是回到預設。 */
  onChange: (width: number | null) => void;
}

/** 終端機與右欄之間的分隔線：可以拖，也可以用鍵盤；連按兩下或按 Enter 回到預設。 */
export function SideResizer({ size: { now, least, most }, onDrag, onChange }: SideResizerProps) {
  const { t } = useI18n();
  /** 從哪裡、多寬開始拖的；沒有在拖，或已經取消時是 null。 */
  const from = useRef<{ x: number; width: number } | null>(null);
  /** 按著分隔線的指標，包括取消之後；沒有按著時是 null。拖到一半碰到畫面的其他手指都不算。 */
  const [holder, setHolder] = useState<number | null>(null);
  const isPressed = holder !== null;
  const within = (width: number) => Math.min(Math.max(Math.round(width), least), most);
  const widthAt = (x: number) => within(from.current!.width + from.current!.x - x);

  const cancel = () => {
    if (!from.current) return;
    from.current = null;
    onDrag(null);
  };
  const release = () => {
    cancel();
    setHolder(null);
  };
  useEffect(() => {
    if (!isPressed) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      // 焦點還在終端機：這個 Esc 送進去的話，會中斷 agent。
      event.preventDefault();
      event.stopPropagation();
      cancel();
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [isPressed]);

  const onKeyDown = (event: KeyPress) => {
    const next = { ArrowLeft: now + STEP, ArrowRight: now - STEP, Home: least, End: most }[event.key];
    if (event.key === "Enter") onChange(null);
    if (next === undefined) return;
    event.preventDefault();
    if (within(next) !== now) onChange(within(next));
  };
  return (
    <div
      role="separator"
      tabIndex={0}
      aria-orientation="vertical"
      aria-label={t("side.resize")}
      aria-valuenow={now}
      aria-valuemin={least}
      aria-valuemax={most}
      aria-valuetext={`${now} px`}
      data-pressed={isPressed || undefined}
      // 落在終端機卡外面的留白與右欄的邊上，不會擋到選字。按著時蓋住整個視窗，游標經過哪裡都一樣。
      className="absolute inset-y-0 -left-[7px] z-10 w-2 cursor-col-resize touch-none outline-none after:absolute after:inset-y-0 after:right-0 after:w-0.5 hover:after:bg-primary/40 focus-visible:after:bg-primary data-pressed:before:fixed data-pressed:before:inset-0 data-pressed:after:bg-primary"
      // 不拿走終端機的鍵盤焦點，拖完接著打字。
      onMouseDown={(event) => event.preventDefault()}
      onPointerDown={(event) => {
        // macOS 的 Control＋點是右鍵。
        if (isPressed || event.button !== 0 || event.ctrlKey) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        from.current = { x: event.clientX, width: now };
        setHolder(event.pointerId);
        onDrag(now);
      }}
      onPointerMove={({ clientX, buttons, pointerId }) => {
        if (pointerId !== holder) return;
        // 放開的時候沒有通知，例如系統的選單擋住了。
        if (buttons === 0) release();
        else if (from.current) onDrag(widthAt(clientX));
      }}
      onPointerUp={({ clientX, pointerId }) => {
        if (pointerId !== holder) return;
        const chosen = from.current && widthAt(clientX);
        // 沒有動過就不算拖過，連按兩下的每一下也是。
        if (chosen !== null && chosen !== from.current!.width) onChange(chosen);
        release();
      }}
      onPointerCancel={({ pointerId }) => pointerId === holder && release()}
      onLostPointerCapture={({ pointerId }) => pointerId === holder && release()}
      onDoubleClick={() => onChange(null)}
      onKeyDown={onKeyDown}
    />
  );
}
