import type { ReactElement } from "react";

import type { ChangeItem, TicketStation } from "../adapter";
import { REVIEW_ICON, REVIEW_LABEL_KEY, REVIEW_PILL_TONE } from "./reviewStyle";
import { StatusPill, type StatusPillTone } from "./ui/status-pill";
import { Tooltip, TooltipContent, TooltipTrigger } from "./ui/tooltip";
import { VERIFY_ICON, VERIFY_LABEL_KEY, VERIFY_PILL_TONE } from "./verifyStyle";

/** 一站的章籤資料：狀態非 none 才有。 */
interface Stamp {
  station: TicketStation;
  tone: StatusPillTone;
  icon: ReactElement;
  label: string;
  /** 蓋章日期與蓋章者——進行中（inReview／inVerify）不帶。 */
  at?: string | null;
  by?: string | null;
}

/** 變更的兩站章籤，審查在前：圖示＋狀態詞依四態上色（stamp／progress／warning／destructive）。沒跑過的那一站沒有。 */
export function qualityStamps(change: ChangeItem, t: (key: string) => string): Stamp[] {
  const stamps: Stamp[] = [];
  const { reviewStatus = "none", verifyStatus = "none" } = change;
  if (reviewStatus !== "none") {
    stamps.push({
      station: "review",
      tone: REVIEW_PILL_TONE[reviewStatus],
      icon: REVIEW_ICON[reviewStatus],
      label: t(REVIEW_LABEL_KEY[reviewStatus]),
      at: reviewStatus === "inReview" ? undefined : change.reviewedAt,
      by: reviewStatus === "inReview" ? undefined : change.reviewedBy,
    });
  }
  if (verifyStatus !== "none") {
    stamps.push({
      station: "verify",
      tone: VERIFY_PILL_TONE[verifyStatus],
      icon: VERIFY_ICON[verifyStatus],
      label: t(VERIFY_LABEL_KEY[verifyStatus]),
      at: verifyStatus === "inVerify" ? undefined : change.verifiedAt,
      by: verifyStatus === "inVerify" ? undefined : change.verifiedBy,
    });
  }
  return stamps;
}

/** 站章籤：圖示＋狀態詞，已蓋章時旁接蓋章日期；蓋章日期與蓋章者完整識別（含 email）收進提示，整枚章籤（含日期）
 * 為觸發點，可用鍵盤聚焦叫出。兩站同構，只換站別——資料缺席（進行中、無戳記）時整個提示缺席，章籤也不進 Tab 序。 */
export function QualityStamp({ stamp }: { stamp: Stamp }) {
  // 既有 data 標記維持站別各一份（回歸對照沿用 data-review-row／data-verify-row）。
  const rowMark = stamp.station === "review" ? { "data-review-row": "" } : { "data-verify-row": "" };
  const toneMark = stamp.station === "review" ? { "data-review-tone": "" } : { "data-verify-tone": "" };
  const detail = [stamp.at, stamp.by].filter(Boolean).join(" · ");
  const chip = (
    <span {...rowMark} tabIndex={detail ? 0 : undefined} className="inline-flex shrink-0 items-center gap-1.5">
      <StatusPill {...toneMark} tone={stamp.tone} icon={stamp.icon}>
        {stamp.label}
      </StatusPill>
      {stamp.at && <span className="font-mono text-[11px] text-muted-foreground">{stamp.at}</span>}
    </span>
  );
  if (!detail) return chip;
  return (
    <Tooltip>
      <TooltipTrigger asChild>{chip}</TooltipTrigger>
      <TooltipContent>{detail}</TooltipContent>
    </Tooltip>
  );
}
