import type { ReactNode } from "react";

import { cn } from "../lib/utils";
import { CopyButton, REVEAL_ON_HOVER } from "./CopyButton";
import { HighlightText } from "./HighlightText";

/** 宿主可以加在名稱列上的東西，變更卡與討論卡共用；都沒有給時，名稱列只有名稱與複製鈕。 */
export interface CardNameOptions {
  /** 接在複製鈕後面的動作；按它不會打開卡片。 */
  nameActions?: ReactNode;
  /** 名稱是按鈕，鍵盤可以打開這張卡片。外層已經可以取得焦點的（看板）不需要。 */
  opensFromName?: boolean;
}

const NAME_CLS = "font-mono font-semibold text-sm leading-tight min-w-0 truncate";

/**
 * 看板全尺寸卡的識別列名稱＋複製鈕（spec「看板卡片統一解剖學」：標題恆單行、
 * 複製鈕同列尾隨）：複製鈕緊跟名稱最後一個字元後，不以 flex 推至卡片右緣。
 * 名稱過長時就地截斷、以省略號收尾（與全系統其餘截斷同一收尾），複製鈕收在
 * 同一列不落次行。變更卡與討論卡共用（骨架統一）。
 */
export function CardNameRow({
  text,
  copyLabel,
  highlight,
  nameActions,
  opensFromName,
}: {
  text: string;
  copyLabel: string;
  highlight?: string;
} & CardNameOptions) {
  const label = <HighlightText text={text} query={highlight} />;
  return (
    <span className="flex min-w-0 flex-1 items-center gap-1">
      {opensFromName ? (
        // 按下去的點擊會傳到卡片，由卡片打開，這裡不必再接一次。
        <button
          type="button"
          data-name
          className={cn(NAME_CLS, "rounded-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring")}
        >
          {label}
        </button>
      ) : (
        <span data-name className={NAME_CLS}>
          {label}
        </span>
      )}
      <CopyButton value={text} label={copyLabel} className={REVEAL_ON_HOVER} />
      {nameActions && (
        <span className="flex shrink-0 items-center" onClick={(event) => event.stopPropagation()}>
          {nameActions}
        </span>
      )}
    </span>
  );
}
