import type { ReactNode } from "react";
import { AlertTriangle, Archive, FileText, GitBranch, Hand, MessageSquareText, RefreshCw, Undo2 } from "lucide-react";

import type { ChangeItem, SearchHit } from "../adapter";
import { useI18n } from "../i18n";
import {
  awaitingManualCount,
  changeStage,
  planBlockedBy,
  planBlockedLabel,
  planWave,
  planWaveLabel,
  STAGE_BADGE,
} from "../stage";
import { SEMANTIC_TONE } from "../tone";
import { Button } from "./ui/button";
import { Card, CardContent, CardHeader } from "./ui/card";
import { CardFooterSlot } from "./CardFooterSlot";
import { CardNameRow } from "./CardNameRow";
import { HighlightText } from "./HighlightText";
import { LastUpdated } from "./LastUpdated";
import { REVIEW_ICON, REVIEW_LABEL_KEY, REVIEW_TONE, type ReviewBadgeStatus } from "./reviewStyle";
import { VERIFY_ICON, VERIFY_LABEL_KEY, VERIFY_TONE, type VerifyBadgeStatus } from "./verifyStyle";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "./ui/tooltip";

export interface ChangeCardProps {
  change: ChangeItem;
  onOpen?: (name: string) => void;
  /** 封存請求（僅「已就緒」階段的卡片顯示封存鈕；未提供時不渲染）。 */
  onArchive?: (name: string) => void;
  /** 退回提案中請求（僅派生「進行中」的卡片顯示退回鈕；未提供時不渲染）。 */
  onRevert?: (name: string) => void;
  /** 進度條填色 class（看板依階段配色）。 */
  barClass?: string;
  /** 搜尋字串（design D7）：名稱子字串命中時高亮命中原文。 */
  highlight?: string;
  /** 全文命中（design D6）：卡身呈 snippet 行（artifact 名＋前後文）。 */
  hit?: SearchHit;
  /** 拖曳時浮起的複本：不顯示最後更新。 */
  floating?: boolean;
  /** 卡片最下面由宿主提供的內容。 */
  footer?: ReactNode;
}

/** 看板卡片（極簡）：名稱＋複製鈕＋進度。點卡片開詳情頁；動作歸詳情頁，僅 ready 卡有封存。 */
export function ChangeCard({
  change,
  onOpen,
  onArchive,
  onRevert,
  barClass = "bg-primary",
  highlight,
  hit,
  floating,
  footer,
}: ChangeCardProps) {
  const { t } = useI18n();
  const pct =
    change.totalTasks > 0 ? Math.round((change.completedTasks / change.totalTasks) * 100) : 0;
  const stage = changeStage(change);
  // 波次與被擋（spec「看板卡片的波次與阻擋標示」；add-change-plan-desktop design D4）：
  // 判定歸 stage.ts 的 planWave／planBlockedBy 單一入口，缺 wave（remote、成環）
  // 無章也不變淡。被擋＝整卡變淡，與系統匣面板被擋列同一種語言：淡＝現在不能做。
  const wave = planWave(change);
  const blockedBy = planBlockedBy(change);
  const blocked = blockedBy.length > 0;
  const waveLabel = wave === null ? "" : planWaveLabel(wave, t);
  const waveTitle = blocked ? `${waveLabel} · ${planBlockedLabel(blockedBy, t)}` : waveLabel;
  return (
    <TooltipProvider>
    <Card
      data-change={change.name}
      data-blocked={blocked ? "true" : undefined}
      size="nested"
      interactive
      className={`group cursor-(--cursor-interaction)${blocked ? " opacity-60" : ""}`}
      onClick={() => onOpen?.(change.name)}
    >
      <CardHeader className="p-3 flex-row items-start gap-1.5">
        <CardNameRow text={change.name} copyLabel={t("common.copyName")} highlight={highlight} />
        {change.createdBy && (
          <Tooltip>
            <TooltipTrigger asChild>
              <span
                role="img"
                aria-label={change.createdBy}
                className="inline-flex h-4 w-4 shrink-0 items-center justify-center rounded-full bg-muted text-[9px] font-bold text-muted-foreground"
              >
                {change.createdBy.charAt(0).toUpperCase()}
              </span>
            </TooltipTrigger>
            <TooltipContent>{change.createdBy}</TooltipContent>
          </Tooltip>
        )}
        {/* 認領人（remote-claim-ownership D4）：沿建立者頭像的同款圓標，位置
            固定在其後——掃視看板時「誰在做」與「誰開的」讀成同一行。 */}
        {change.claimedBy && (
          <Tooltip>
            <TooltipTrigger asChild>
              <span
                role="img"
                aria-label={t("card.claimedBy").replace("{name}", change.claimedBy)}
                className="inline-flex h-4 w-4 shrink-0 items-center justify-center rounded-full bg-primary/15 text-[9px] font-bold text-primary"
              >
                {change.claimedBy.charAt(0).toUpperCase()}
              </span>
            </TooltipTrigger>
            <TooltipContent>
              {t("card.claimedBy").replace("{name}", change.claimedBy)}
            </TooltipContent>
          </Tooltip>
        )}
        {/* 審查章（spec「看板卡片的審查標示」）：行內小章＋tooltip 狀態詞，
            不加文字列維持卡片極簡；none 無任何審查元素。 */}
        {change.reviewStatus && change.reviewStatus !== "none" && (() => {
          const status: ReviewBadgeStatus = change.reviewStatus;
          const labelKey = REVIEW_LABEL_KEY[status];
          return (
            <Tooltip>
              <TooltipTrigger asChild>
                <span role="img" aria-label={t(labelKey)} className={`shrink-0 ${REVIEW_TONE[status]}`}>
                  {REVIEW_ICON[status]}
                </span>
              </TooltipTrigger>
              <TooltipContent>{t(labelKey)}</TooltipContent>
            </Tooltip>
          );
        })()}
        {/* 驗證章（spec「看板卡片的驗證標示」）：與審查章同構、順序固定在其後
            ——兩章位置每次刷新都一樣，掃視才有意義。 */}
        {change.verifyStatus && change.verifyStatus !== "none" && (() => {
          const status: VerifyBadgeStatus = change.verifyStatus;
          const labelKey = VERIFY_LABEL_KEY[status];
          return (
            <Tooltip>
              <TooltipTrigger asChild>
                <span role="img" aria-label={t(labelKey)} className={`shrink-0 ${VERIFY_TONE[status]}`}>
                  {VERIFY_ICON[status]}
                </span>
              </TooltipTrigger>
              <TooltipContent>{t(labelKey)}</TooltipContent>
            </Tooltip>
          );
        })()}
        {/* 待手動章（spec「看板卡片的待手動標示」；design D5）：寫碼任務全完成、
            尚有未勾 `[M]` 時浮現——判定歸 stage.ts 的 awaitingManualCount 單一
            入口（含 remote 缺欄位與 codeTotal=0 空真值兩個不浮現邊界），元件
            只讀結果。沿審查章的行內小章家族，不增加文字列。 */}
        {awaitingManualCount(change) > 0 && (
          <Tooltip>
            <TooltipTrigger asChild>
              <span
                role="img"
                aria-label={t("card.awaitingManual")}
                className={`shrink-0 ${SEMANTIC_TONE.manual}`}
              >
                <Hand className="h-3.5 w-3.5" />
              </span>
            </TooltipTrigger>
            <TooltipContent>
              {t("card.awaitingManualTitle").replace("{n}", String(awaitingManualCount(change)))}
            </TooltipContent>
          </Tooltip>
        )}
        {(change.fromDiscussions ?? []).length > 0 && (
          <Tooltip>
            <TooltipTrigger asChild>
              <span role="img" aria-label={t("card.fromDiscussion")} className="shrink-0 text-primary/60">
                <MessageSquareText className="h-3.5 w-3.5" />
              </span>
            </TooltipTrigger>
            <TooltipContent>
              {t("card.fromDiscussionTitle").replace("{name}", (change.fromDiscussions ?? []).join(", "))}
            </TooltipContent>
          </Tooltip>
        )}
        {change.worktree && (
          <Tooltip>
            <TooltipTrigger asChild>
              {/* worktree 掛著＝工作正於副本進行中，屬狀態非靜態 metadata。 */}
              <span
                role="img"
                aria-label={t("card.worktree")}
                className={`shrink-0 ${SEMANTIC_TONE.inProgress}`}
              >
                <GitBranch className="h-3.5 w-3.5" />
              </span>
            </TooltipTrigger>
            <TooltipContent>
              {t("card.worktreeTitle").replace("{branch}", change.worktree.branch)}
            </TooltipContent>
          </Tooltip>
        )}
        {(change.restaleFrom ?? []).length > 0 && (
          <Tooltip>
            <TooltipTrigger asChild>
              <span role="img" aria-label={t("card.restale")} className={`shrink-0 ${SEMANTIC_TONE.warning}`}>
                <RefreshCw className="h-3.5 w-3.5" />
              </span>
            </TooltipTrigger>
            <TooltipContent>
              {t("card.restaleTitle").replace("{name}", (change.restaleFrom ?? []).join(", "))}
            </TooltipContent>
          </Tooltip>
        )}
        {/* 最小 invalid 標記（design 決策四）：metadata 損壞卡照常顯示，
            操作由引擎錯誤拒絕；tooltip 載解析原因供修復。 */}
        {change.metaError && (
          <Tooltip>
            <TooltipTrigger asChild>
              <span role="img" aria-label={t("card.invalidMeta")} className="shrink-0 text-destructive">
                <AlertTriangle className="h-3.5 w-3.5" />
              </span>
            </TooltipTrigger>
            <TooltipContent>
              {t("card.invalidMetaTitle").replace("{reason}", change.metaError)}
            </TooltipContent>
          </Tooltip>
        )}
      </CardHeader>
      <CardContent className="p-3 pt-0 gap-2">
        {/* 描述列（anatomy 三列骨架）：proposal Why 首句一行截斷；null 時整列缺席。 */}
        {change.whyExcerpt && (
          <div data-desc className="truncate text-[11px] text-muted-foreground">
            {change.whyExcerpt}
          </div>
        )}
        <div className="flex items-center gap-2">
          {/* 波次章在進度列最左：圓圈數字（同波同號可並行），tooltip 帶前置清單；
              放這裡而不放標題列，名稱的空間才不被排程資訊佔用。 */}
          {wave !== null && (
            <Tooltip>
              <TooltipTrigger asChild>
                <span
                  role="img"
                  aria-label={waveLabel}
                  className={`inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-full px-1 text-[10px] font-semibold leading-none ${STAGE_BADGE[stage]}`}
                >
                  {wave}
                </span>
              </TooltipTrigger>
              <TooltipContent>{waveTitle}</TooltipContent>
            </Tooltip>
          )}
          <div className="flex-1 h-1.5 rounded-full bg-muted overflow-hidden">
            <div className={`h-full rounded-full transition-all ${barClass}`} style={{ width: `${pct}%` }} />
          </div>
          <span className="text-xs text-muted-foreground tabular-nums">
            {change.completedTasks}/{change.totalTasks}
          </span>
          {!floating && <LastUpdated at={change.modifiedAt} className="text-xs text-muted-foreground" />}
        </div>
        {/* stopPropagation 掛在按鈕自身而非整列：鈕旁空白仍冒泡開卡片詳情。 */}
        {stage === "ready" && onArchive && (
          <div>
            <Button
              variant="outline"
              size="sm"
              className="h-6 gap-1 px-2 text-xs"
              onClick={(e) => {
                e.stopPropagation();
                onArchive(change.name);
              }}
            >
              <Archive className="h-3 w-3" /> {t("common.archive")}
            </Button>
          </div>
        )}
        {/* 退回提案中（樣式沿討論卡封存鈕）：僅派生進行中呈現；點擊交宿主先確認,
            UI 不預判守門——引擎是唯一裁決點。 */}
        {stage === "in-progress" && onRevert && (
          <div>
            <Button
              variant="outline"
              size="sm"
              className="h-6 gap-1 px-2 text-xs"
              onClick={(e) => {
                e.stopPropagation();
                onRevert(change.name);
              }}
            >
              <Undo2 className="h-3 w-3" /> {t("common.revert")}
            </Button>
          </div>
        )}
        {/* 全文命中 snippet 行（design D6/D7）：哪個 artifact 命中＋前後文＋命中高亮。 */}
        {hit && (
          <div
            data-snippet
            className="flex items-start gap-1 border-t border-border/40 pt-1.5 text-[11px] leading-snug text-muted-foreground"
          >
            <FileText className="mt-0.5 h-3 w-3 shrink-0" />
            <span className="min-w-0">
              <span className="font-mono">{hit.artifact}</span>{" "}
              <HighlightText text={hit.snippet} query={highlight} />
            </span>
          </div>
        )}
        <CardFooterSlot>{footer}</CardFooterSlot>
      </CardContent>
    </Card>
    </TooltipProvider>
  );
}
