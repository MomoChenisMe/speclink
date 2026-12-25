import type { TicketFinding, TicketStation } from "../adapter";
import { findingAxis } from "../docModel";
import { useI18n } from "../i18n";
import { SeverityTag } from "./SeverityTag";
import { Badge } from "./ui/badge";

export const STATION_LABEL_KEY: Record<TicketStation, string> = { review: "drawer.tab.review", verify: "drawer.tab.verify" };

/** 描述行尾的結構 token `(accepted)`，允許尾端空白；只在行尾辨識，行中出現原樣顯示。 */
const ACCEPTED_TAIL = /\s*\(accepted\)\s*$/;

/** 描述原文 → 顯示文字＋是否標「已接受」（design D4）。 */
function splitAcceptedToken(text: string): { shown: string; accepted: boolean } {
  return ACCEPTED_TAIL.test(text)
    ? { shown: text.replace(ACCEPTED_TAIL, ""), accepted: true }
    : { shown: text, accepted: false };
}

/** 一條發現：色章、軸向籤、等寬路徑、原文描述與行尾 accepted 籤；兩站的發現排在一起時以 `station` 寫出站名，
 * 宿主由 `data-station` 認得它在哪一站的紀錄裡。 */
export function FindingRow({ finding, station }: { finding: TicketFinding; station?: TicketStation }) {
  const { t } = useI18n();
  // 先切行尾 accepted token、再取開頭的軸向前綴（「Standards: (accepted) 語意不清」的 token 在行中，原樣）。
  const { shown: tail, accepted } = splitAcceptedToken(finding.text);
  const { axis, text: shown } = findingAxis(tail);
  return (
    <li data-ticket-finding data-station={station} className="flex flex-wrap items-center gap-x-1.5 gap-y-0.5 text-xs">
      <SeverityTag data-ticket-severity severity={finding.severity} />
      {station && (
        <Badge data-ticket-station variant="secondary" className="shrink-0">
          {t(STATION_LABEL_KEY[station])}
        </Badge>
      )}
      {axis && (
        <Badge data-ticket-axis variant="outline" className="shrink-0">
          {axis}
        </Badge>
      )}
      <span data-ticket-path className="min-w-0 break-all font-mono text-[11px] text-muted-foreground">
        {finding.path}
      </span>
      {accepted && (
        <span
          data-ticket-accepted
          className="shrink-0 rounded border border-border/60 px-1 py-0.5 text-[10px] font-medium text-muted-foreground"
        >
          {t("ticket.accepted")}
        </span>
      )}
      {/* 描述原文：不翻譯、不截斷、可換行。 */}
      <span data-ticket-text className="min-w-0 basis-full whitespace-pre-wrap break-words">
        {shown}
      </span>
    </li>
  );
}
