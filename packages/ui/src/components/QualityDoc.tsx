import { useState, type ReactNode } from "react";

import type { ChangeItem, TicketFinding, TicketRound, TicketStation } from "../adapter";
import { useI18n } from "../i18n";
import { StatusRow } from "./DetailHeader";
import { DOC_TITLE_KEYS, DetailStatus, type DocSummary } from "./DetailShell";
import { ExpandToggle, SUB_LABEL_CLS } from "./DocParts";
import { FindingRow } from "./FindingRow";
import { QualityStamp, qualityStamps } from "./QualityStamp";
import { DocSkeleton } from "./skeletons";
import { SEVERITIES, roundLabel, severityCounts, sortedRounds, type TicketDoc } from "./TicketView";
import { Badge } from "./ui/badge";
import { Card } from "./ui/card";

/** 同一級嚴重度時審查在前。 */
const STATIONS: TicketStation[] = ["review", "verify"];

type Tickets = Record<TicketStation, TicketDoc>;

/** 有品質關卡的紀錄：任何一站正在進行，或蓋過章。 */
export const hasQuality = ({ reviewStatus = "none", verifyStatus = "none" }: ChangeItem) =>
  reviewStatus !== "none" || verifyStatus !== "none";

const lastRound = (ticket: TicketDoc): TicketRound | undefined => (ticket ? sortedRounds(ticket).pop() : undefined);

/** 一條發現，與它是哪一站的。 */
type StationFinding = { station: TicketStation; finding: TicketFinding };

/** 兩站的發現合在一起，由嚴重到輕。 */
function merged(roundsOf: (station: TicketStation) => TicketRound[]): StationFinding[] {
  const all = STATIONS.flatMap((station) =>
    roundsOf(station).flatMap(({ findings }) => findings.map((finding) => ({ station, finding }))),
  );
  return SEVERITIES.flatMap((severity) => all.filter(({ finding }) => finding.severity === severity));
}

/** 每一站自己最後一輪的發現。 */
const latestFindings = (tickets: Tickets) => merged((station) => (tickets[station] ? sortedRounds(tickets[station]).slice(-1) : []));

/** 品質的籤與數字磚：目前是第幾輪，與最新一輪三級各幾條。 */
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

export interface QualityDocProps {
  change: ChangeItem;
  /** 兩站的工單；沒有在進行的那一站不看。 */
  tickets: Tickets;
  /** 工單讀不到時的原因。 */
  failures?: Partial<Record<TicketStation, string>>;
}

/** 一輪一張卡：標題列寫第幾輪與幾條，下面每一條以線隔開。 */
function RoundCard({ title, findings, collapsible }: { title: string; findings: StationFinding[]; collapsible: boolean }) {
  const { t, tn } = useI18n();
  const [open, setOpen] = useState(!collapsible);
  const heading = (
    <>
      <h3 data-doc-heading data-round-title className={`${SUB_LABEL_CLS} min-w-0 flex-1`}>
        {title}
      </h3>
      <span data-round-count className="shrink-0 text-xs tabular-nums text-muted-foreground">
        {tn("ticket.findings", findings.length)}
      </span>
    </>
  );
  const row = "gap-2 px-3 py-2";
  return (
    <Card size="nested" data-quality-round className="overflow-hidden">
      {collapsible ? (
        <ExpandToggle open={open} onToggle={() => setOpen(!open)} className={row}>
          {heading}
        </ExpandToggle>
      ) : (
        <div className={`flex items-center ${row}`}>{heading}</div>
      )}
      {open &&
        (findings.length === 0 ? (
          <p className="border-t border-border px-3 py-2 text-[13px] text-muted-foreground">{t("ticket.noFindings")}</p>
        ) : (
          <ul className="divide-y divide-border border-t border-border [&>li]:px-3 [&>li]:py-2.5">
            {findings.map(({ station, finding }, i) => (
              <FindingRow key={i} finding={finding} station={station} pathLast />
            ))}
          </ul>
        ))}
    </Card>
  );
}

/**
 * 品質（align-herd-agent-view design D5）：審查與驗證合成一頁，用在詳情的一欄版面。沒有在進行的那一站先寫它的
 * 狀態，再來是最新一輪的卡，較早的輪次各收成一行。只能看：要修哪些在終端機裡回答，兩邊才不會不同步。
 */
export function QualityDoc({ change, tickets, failures }: QualityDocProps) {
  const { t } = useI18n();
  const running: Record<TicketStation, boolean> = {
    review: change.reviewStatus === "inReview",
    verify: change.verifyStatus === "inVerify",
  };
  if (STATIONS.some((station) => running[station] && tickets[station] === undefined)) return <DocSkeleton />;

  const stamps = qualityStamps(change, t);
  const muted = (text: ReactNode) => <span className="text-muted-foreground">{text}</span>;
  const status = (station: TicketStation) => {
    if (!running[station]) {
      const stamp = stamps.find((one) => one.station === station);
      return stamp ? <QualityStamp stamp={stamp} /> : muted(t("quality.notRun"));
    }
    return muted(tickets[station] ? t("quality.noRounds") : (failures?.[station] ?? t("ticket.empty")));
  };
  const latest = STATIONS.flatMap((station) => {
    const round = lastRound(tickets[station]);
    return round ? [{ station, index: round.index }] : [];
  });
  const quiet = STATIONS.filter((station) => !latest.some((one) => one.station === station));
  const isSameRound = latest.every(({ index }) => index === latest[0].index);
  const earlier: Record<TicketStation, TicketRound[]> = {
    review: sortedRounds(tickets.review ?? { rounds: [] }).slice(0, -1),
    verify: sortedRounds(tickets.verify ?? { rounds: [] }).slice(0, -1),
  };
  const earlierRounds = [...new Set(STATIONS.flatMap((station) => earlier[station].map(({ index }) => index)))].sort((a, b) => b - a);
  return (
    <div data-quality-doc className="flex flex-col gap-2.5">
      {quiet.length > 0 && (
        <Card size="nested" data-quality-status className="[&_[data-status-card]>div]:px-3">
          <DetailStatus>
            {quiet.map((station) => (
              <StatusRow key={station} mark={station} label={t(DOC_TITLE_KEYS[station])} wrap>
                {status(station)}
              </StatusRow>
            ))}
          </DetailStatus>
        </Card>
      )}
      {latest.length > 0 && (
        <div data-quality-latest>
          <RoundCard
            collapsible={false}
            title={
              isSameRound
                ? roundLabel(t, latest[0].index)
                : latest
                    .map(({ station, index }) =>
                      t("quality.stationRound").replace("{station}", t(DOC_TITLE_KEYS[station])).replace("{n}", String(index)),
                    )
                    .join(t("common.listSeparator"))
            }
            findings={latestFindings(tickets)}
          />
        </div>
      )}
      {earlierRounds.length > 0 && (
        <section data-quality-earlier aria-label={t("quality.earlier")} className="flex flex-col gap-2.5">
          {earlierRounds.map((index) => (
            <RoundCard
              key={index}
              collapsible
              title={roundLabel(t, index)}
              findings={merged((station) => earlier[station].filter((round) => round.index === index))}
            />
          ))}
        </section>
      )}
      <p className="text-sm text-muted-foreground">{t("quality.readOnly")}</p>
    </div>
  );
}
