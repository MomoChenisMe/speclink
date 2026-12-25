import type { ReactNode } from "react";

import type { ChangeItem, StationTicket, TicketRound, TicketStation } from "../adapter";
import { useI18n } from "../i18n";
import { StatusRow } from "./DetailHeader";
import { DetailStatus, type DocSummary } from "./DetailShell";
import { SECTION_HEADING_CLS } from "./DocParts";
import { FindingRow, STATION_LABEL_KEY } from "./FindingRow";
import { REVIEW_ICON, REVIEW_LABEL_KEY, REVIEW_PILL_TONE } from "./reviewStyle";
import { DocSkeleton } from "./skeletons";
import { RoundBlock, SEVERITIES, roundLabel, severityCounts, sortedRounds, type TicketDoc } from "./TicketView";
import { Badge } from "./ui/badge";
import { StatusPill } from "./ui/status-pill";
import { VERIFY_ICON, VERIFY_LABEL_KEY, VERIFY_PILL_TONE } from "./verifyStyle";

/** 同一級嚴重度時審查在前。 */
const STATIONS: TicketStation[] = ["review", "verify"];

type Tickets = Record<TicketStation, TicketDoc>;

/** 有品質關卡的紀錄：任何一站正在進行，或蓋過章。 */
export const hasQuality = ({ reviewStatus = "none", verifyStatus = "none" }: ChangeItem) =>
  reviewStatus !== "none" || verifyStatus !== "none";

const lastRound = (ticket: TicketDoc): TicketRound | undefined => (ticket ? sortedRounds(ticket).pop() : undefined);

/** 每一站自己最後一輪的發現，合在一起由嚴重到輕。 */
function latestFindings(tickets: Tickets) {
  const all = STATIONS.flatMap((station) =>
    (lastRound(tickets[station])?.findings ?? []).map((finding) => ({ station, finding })),
  );
  return SEVERITIES.flatMap((severity) => all.filter(({ finding }) => finding.severity === severity));
}

/** 品質的籤與數字格：目前是第幾輪，與最新一輪三級各幾條。 */
export function qualitySummary(tickets: Tickets, t: (key: string) => string): DocSummary {
  const rounds = STATIONS.flatMap((station) => lastRound(tickets[station])?.index ?? []);
  if (rounds.length === 0) return { badges: null, tiles: [], callout: null };
  const counts = severityCounts(latestFindings(tickets).map(({ finding }) => finding));
  return {
    badges: <Badge variant="secondary">{roundLabel(t, Math.max(...rounds))}</Badge>,
    tiles: SEVERITIES.map((severity) => ({ value: counts[severity], label: severity })),
    callout: null,
  };
}

/** 一站蓋過的章；還沒跑或正在進行時沒有。 */
function stampOf(station: TicketStation, change: ChangeItem) {
  if (station === "review") {
    const status = change.reviewStatus ?? "none";
    if (status === "none" || status === "inReview") return null;
    return { tone: REVIEW_PILL_TONE[status], icon: REVIEW_ICON[status], label: REVIEW_LABEL_KEY[status], at: change.reviewedAt };
  }
  const status = change.verifyStatus ?? "none";
  if (status === "none" || status === "inVerify") return null;
  return { tone: VERIFY_PILL_TONE[status], icon: VERIFY_ICON[status], label: VERIFY_LABEL_KEY[status], at: change.verifiedAt };
}

export interface QualityDocProps {
  change: ChangeItem;
  /** 兩站的工單；沒有在進行的那一站不看。 */
  tickets: Tickets;
  /** 工單讀不到時的原因。 */
  failures?: Partial<Record<TicketStation, string>>;
}

/**
 * 品質（add-herd-side-detail design D3）：審查與驗證合成一頁，用在詳情的一欄版面。先寫兩站各到哪裡，再列最新
 * 一輪的發現，較早的輪次各收成一行。只能看：要修哪些在終端機裡回答，兩邊才不會不同步。
 */
export function QualityDoc({ change, tickets, failures }: QualityDocProps) {
  const { t, tn } = useI18n();
  const running: Record<TicketStation, boolean> = {
    review: change.reviewStatus === "inReview",
    verify: change.verifyStatus === "inVerify",
  };
  if (STATIONS.some((station) => running[station] && tickets[station] === undefined)) return <DocSkeleton />;

  const muted = (text: ReactNode) => <span className="text-muted-foreground">{text}</span>;
  const progress = (station: TicketStation) => {
    const stamp = stampOf(station, change);
    if (stamp) {
      return (
        <>
          <StatusPill tone={stamp.tone} icon={stamp.icon}>
            {t(stamp.label)}
          </StatusPill>
          {stamp.at && <span className="font-mono text-[11px] text-muted-foreground">{stamp.at}</span>}
        </>
      );
    }
    if (!running[station]) return muted(t("quality.notRun"));
    const last = lastRound(tickets[station]);
    if (last) return `${roundLabel(t, last.index)} · ${tn("ticket.findings", last.findings.length)}`;
    return muted(tickets[station] ? t("quality.noRounds") : (failures?.[station] ?? t("ticket.empty")));
  };
  const latest = latestFindings(tickets);
  const checked = STATIONS.some((station) => lastRound(tickets[station]));
  const earlier = STATIONS.flatMap((station) => {
    const ticket: StationTicket | null | undefined = tickets[station];
    return ticket ? sortedRounds(ticket).slice(0, -1).map((round) => ({ station, round, smells: ticket.reviewBaselineSmells ?? [] })) : [];
  });
  return (
    <div data-quality-doc className="flex flex-col gap-4">
      <DetailStatus>
        {STATIONS.map((station) => (
          <StatusRow key={station} mark={station} label={t(STATION_LABEL_KEY[station])} wrap>
            {progress(station)}
          </StatusRow>
        ))}
      </DetailStatus>
      <p className="text-sm text-muted-foreground">{t("quality.readOnly")}</p>
      {checked && (
        <section data-quality-latest className="flex flex-col gap-2">
          <h3 data-doc-heading className={SECTION_HEADING_CLS}>
            {t("quality.latest")}
          </h3>
          {latest.length === 0 ? (
            <p className="text-sm text-muted-foreground">{t("ticket.noFindings")}</p>
          ) : (
            <ul className="flex flex-col gap-3">
              {latest.map(({ station, finding }, i) => (
                <FindingRow key={i} finding={finding} station={station} />
              ))}
            </ul>
          )}
        </section>
      )}
      {earlier.length > 0 && (
        <ul data-quality-earlier aria-label={t("quality.earlier")} className="flex flex-col gap-1.5">
          {earlier.map(({ station, round, smells }, i) => (
            <RoundBlock key={`${station}-${i}`} station={station} round={round} smells={smells} defaultOpen={false} />
          ))}
        </ul>
      )}
    </div>
  );
}
