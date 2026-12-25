import type { TicketFinding, TicketStation } from "../adapter";
import { findingAxis } from "../docModel";
import { useI18n } from "../i18n";
import { cn } from "../lib/utils";
import { DOC_TITLE_KEYS } from "./DetailShell";
import { SeverityTag } from "./SeverityTag";
import { Badge } from "./ui/badge";

/** 描述行尾的結構 token `(accepted)`，允許尾端空白；只在行尾辨識，行中出現原樣顯示。 */
const ACCEPTED_TAIL = /\s*\(accepted\)\s*$/;

/** 描述原文 → 顯示文字＋是否標「已接受」（design D4）。 */
function splitAcceptedToken(text: string): { shown: string; accepted: boolean } {
  return ACCEPTED_TAIL.test(text)
    ? { shown: text.replace(ACCEPTED_TAIL, ""), accepted: true }
    : { shown: text, accepted: false };
}

export interface FindingRowProps {
  finding: TicketFinding;
  /** 兩站的發現排在一起時給：寫出站名，宿主也由 `data-station` 認得它在哪一站的紀錄裡。 */
  station?: TicketStation;
  /** 用在一輪一張的卡片裡：說明大一點，路徑放在它下面自己一行，內距和卡片的標題列對齊。省略時是工單的一列。 */
  inCard?: boolean;
}

/** 一條發現：色章、軸向籤、等寬路徑、原文描述與行尾 accepted 籤。 */
export function FindingRow({ finding, station, inCard = false }: FindingRowProps) {
  const { t } = useI18n();
  // 先切行尾 accepted token、再取開頭的軸向前綴（「Standards: (accepted) 語意不清」的 token 在行中，原樣）。
  const { shown: tail, accepted } = splitAcceptedToken(finding.text);
  const { axis, text: shown } = findingAxis(tail);
  const path = (
    <span data-ticket-path className={cn("min-w-0 break-all font-mono text-[11px] text-muted-foreground", inCard && "basis-full")}>
      {finding.path}
    </span>
  );
  return (
    <li
      data-ticket-finding
      data-station={station}
      className={cn("flex flex-wrap items-center gap-x-1.5 gap-y-0.5 text-xs", inCard && "gap-x-2 gap-y-1 px-3 py-2.5")}
    >
      <SeverityTag data-ticket-severity severity={finding.severity} />
      {station && (
        <span data-ticket-station className="shrink-0 text-muted-foreground">
          {t(DOC_TITLE_KEYS[station])}
        </span>
      )}
      {axis && (
        <Badge data-ticket-axis variant="outline" className="shrink-0">
          {axis}
        </Badge>
      )}
      {!inCard && path}
      {accepted && (
        <span
          data-ticket-accepted
          className="shrink-0 rounded border border-border/60 px-1 py-0.5 text-[10px] font-medium text-muted-foreground"
        >
          {t("ticket.accepted")}
        </span>
      )}
      {/* 描述原文：不翻譯、不截斷、可換行。 */}
      <span data-ticket-text className={cn("min-w-0 basis-full whitespace-pre-wrap break-words", inCard && "text-[13px] leading-normal")}>
        {shown}
      </span>
      {inCard && path}
    </li>
  );
}
