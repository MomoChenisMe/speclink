import { createContext, useContext, useEffect, useState } from "react";
import { useI18n } from "@speclink/ui";

import { agents } from "../agents";

/** 目前畫面的最後幾行；讀不到時是 null。 */
export type Lines = string[] | null;

/** 畫面多久重讀一次。3 秒內要看得到新的輸出，留一點時間給讀取。 */
const READ_MS = 2500;

/** 所在的頁面藏起來了：讀到的留著，但先不重讀。 */
export const LinesPaused = createContext(false);

/** 每個終端機目前畫面的最後幾行。視窗或所在的頁面看不到時不讀。 */
export function useLines(addresses: string[]): Record<string, Lines> {
  const [lines, setLines] = useState<Record<string, Lines>>({});
  const wanted = addresses.join();
  const paused = useContext(LinesPaused);
  useEffect(() => {
    if (!wanted || paused) return;
    let live = true;
    let reading = false;
    const read = async () => {
      if (reading || document.visibilityState === "hidden") return;
      reading = true;
      // 讀不到時留著上一次的，下一次再試。
      const cards = await agents.cards(wanted.split(",")).catch(() => null);
      reading = false;
      if (live && cards) setLines(Object.fromEntries(cards.map((card) => [card.address, card.lines])));
    };
    void read();
    const timer = setInterval(() => void read(), READ_MS);
    const onVisible = () => void read();
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      live = false;
      clearInterval(timer);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, [wanted, paused]);
  return lines;
}

/** 最後 6 行；還沒讀到時沒有 `lines`。 */
export function LastLines({ lines }: { lines: Lines | undefined }) {
  const { t } = useI18n();
  return (
    <div className="h-[104px] overflow-hidden rounded-md bg-muted/60 px-2 py-1 text-[11px] leading-4 text-muted-foreground">
      {lines ? (
        lines.map((line, index) => (
          <p key={index} className="truncate whitespace-pre font-mono">
            {line}
          </p>
        ))
      ) : (
        <p>{t(lines === null ? "card.unreadable" : "column.reading")}</p>
      )}
    </div>
  );
}
