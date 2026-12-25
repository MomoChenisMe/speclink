import { useState, type ReactNode } from "react";
import { SortableContext, useSortable, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { Archive, ChevronRight, MessageSquareText } from "lucide-react";

import type { ArchivedItem, ChangeItem, DiscussionItem, SearchHit } from "../adapter";
import { cardDndId, SORTABLE_CARD } from "../boardDnd";
import { useI18n } from "../i18n";
import { cn } from "../lib/utils";
import { changeStage, DISCUSSION_TONE, STAGE_BADGE } from "../stage";
import { SEMANTIC_SURFACE, SEMANTIC_TONE } from "../tone";
import { Button } from "./ui/button";
import { BoardColumn, type ColumnTone } from "./BoardColumn";
import { ColumnLoadFailed, ColumnSkeleton } from "./skeletons";
import { Card, CardContent, CardHeader } from "./ui/card";
import { CardFooterSlot } from "./CardFooterSlot";
import { CardNameRow, type CardNameOptions } from "./CardNameRow";
import { HighlightText } from "./HighlightText";
import { IconStamp } from "./IconStamp";
import { LastUpdated } from "./LastUpdated";
import { ImproveStamp } from "./ImproveStamp";
import { isImproveKind } from "./improveStyle";
import { TooltipProvider } from "./ui/tooltip";
import { CopyButton, REVEAL_ON_HOVER } from "./CopyButton";

/**
 * promoted_to 子變更的階段標示（純前端由清單存在性派生）——active 清單命中
 * 依看板欄位規則；封存清單命中為已封存；兩者皆無為已刪除（討論維持已轉出
 * 不回退，歷史事實不回滾）。回傳 i18n key，呼叫端以 t() 取顯示字串。
 */
export function discussionChipStage(
  name: string,
  changes: ChangeItem[],
  archived: ArchivedItem[],
): string {
  const active = changes.find((c) => c.name === name);
  if (active) return `stage.${changeStage(active)}`;
  if (archived.some((a) => a.name === name)) return "discussion.chipArchived";
  return "discussion.chipDeleted";
}

/**
 * promoted 子變更 chip 的配色（design D2）——與 discussionChipStage 同分類規則：
 * active 命中取看板階段的 STAGE_BADGE 色相、封存命中為中性色、皆無為
 * destructive 加刪除線（已刪除）。與看板欄配色同一來源，不引入新色輪。
 */
export function discussionChipClass(
  name: string,
  changes: ChangeItem[],
  archived: ArchivedItem[],
): string {
  const active = changes.find((c) => c.name === name);
  if (active) return STAGE_BADGE[changeStage(active)];
  if (archived.some((a) => a.name === name)) return "bg-muted text-muted-foreground";
  return "bg-destructive/15 text-destructive line-through";
}

interface DiscussionColumnBaseProps {
  /** 看板上的討論（active 清單；封存討論不進此欄）。 */
  discussions: DiscussionItem[];
  /** active change 清單（chips 階段派生）。 */
  changes: ChangeItem[];
  /** 已封存 change 清單（chips 已封存態派生）。 */
  archived: ArchivedItem[];
  onOpenDiscussion?: (slug: string) => void;
  /** concluded 卡的封存動詞（app 端接確認流程；未提供時不渲染封存鈕）。轉為變更（promote）已自 GUI 撤除。 */
  onArchiveDiscussion?: (slug: string) => void;
  /** 欄標題上、計數右邊的動作。 */
  action?: ReactNode;
  /** 全卡最下面由宿主提供的內容；「已轉出」細列沒有。 */
  renderDiscussionFooter?: (discussion: DiscussionItem) => ReactNode;
  /**
   * 欄內拖排（design D6）：true 時全卡（open／concluded）掛 sortable——
   * 需在宿主的 DndContext 內；promoted 收合列是衍生樹檢視，不參與拖排。
   */
  sortable?: boolean;
  /** 搜尋字串（design D7）：slug 子字串命中時高亮。 */
  highlight?: string;
  /** 全文命中（design D6）：命中的討論卡呈 snippet 行。 */
  fulltextHits?: SearchHit[];
  /** 首訪載入中：以佔位卡呈現，欄名照常、不出空態文案與計數（design D2）。 */
  loading?: boolean;
  /** 首訪載入失敗：卡片區顯示載入失敗提示，取代空態文案（呼叫端已排除 loading）。 */
  loadFailed?: boolean;
}

/**
 * 欄底「已轉出」收合列的展開狀態（design D2）：兩者同進同出——皆提供時受控（展開狀態
 * 由宿主持有，桌面 app 存於 app 本機跨啟動保留）；皆缺席時元件內部狀態、不持久化。
 * 只給其一在型別層就擋下，免得值被忽略或回呼永不觸發。
 */
export type PromotedExpansionProps =
  | { promotedExpanded: boolean; onPromotedExpandedChange: (expanded: boolean) => void }
  | { promotedExpanded?: undefined; onPromotedExpandedChange?: undefined };

export type DiscussionColumnProps = DiscussionColumnBaseProps & PromotedExpansionProps;

/** 討論欄的色相組：桃紫專屬，與系統匣討論分區同一來源（DISCUSSION_TONE）。 */
const DISCUSSION_COLUMN_TONE: ColumnTone = {
  icon: MessageSquareText,
  bar: "bg-stage-discussion",
  iconCls: DISCUSSION_TONE.icon,
  badge: DISCUSSION_TONE.badge,
};

const STATUS_BADGE: Record<string, { labelKey: string; cls: string }> = {
  open: { labelKey: "discussion.statusOpen", cls: "bg-primary/8 text-primary/70" },
  concluded: { labelKey: "discussion.statusConcluded", cls: "bg-primary/12 text-primary" },
  // 上區的 promoted 卡有兩種：尚無結論的，與已有結論但保留在途（hold）的。
  // 兩者同為 warning 語意色（沿 tone.ts 單一來源），標示由 statusBadge 選。
  promoted: {
    labelKey: "discussion.statusPromotedUnconcluded",
    cls: `${SEMANTIC_SURFACE.warning} ${SEMANTIC_TONE.warning}`,
  },
};

/**
 * 全卡的狀態標：尚無結論（concluded 為 false）的 promoted 卡標「已轉出・尚無結論」；
 * 其餘還留在上區的 promoted 卡只可能是被 hold 留下的（判準與收合列同一份），
 * 換標為「已轉出・保留中」、色系不變。非 promoted 態沿狀態表。
 * 收合列的討論在看板上是細列，不走這裡；看板以外的清單用全卡時標「已轉出」。
 */
function statusBadge(d: DiscussionItem): { labelKey: string; cls: string } {
  const base = STATUS_BADGE[d.status] ?? STATUS_BADGE.open;
  if (isCollapsedPromoted(d)) return { ...STATUS_BADGE.concluded, labelKey: "ddrawer.stationPromoted" };
  if (d.status === "promoted" && d.concluded !== false) {
    return { ...base, labelKey: "discussion.statusPromotedHeld" };
  }
  return base;
}

/**
 * 收合列判準：只收「引擎會自動收走的討論」——promoted、已有結論（concluded 非
 * false）且未保留（hold 非 true）。這正是最後一刀封存時引擎會隨行封存的集合；
 * 帶 hold 的討論整個分期系列都留在上區全卡。concluded 或 hold 缺席（舊 server）
 * 一律退回既有分區：缺席不得補成「尚無結論」或「保留中」。KanbanBoard 的拖排
 * 落點清單共用此判準——上區卡集與可拖集必須恆等，否則落點解析吞手勢。
 */
export function isCollapsedPromoted(d: DiscussionItem): boolean {
  return d.status === "promoted" && d.concluded !== false && d.hold !== true;
}

export function DiscussionCard({
  d,
  onOpenDiscussion,
  onArchiveDiscussion,
  highlight,
  hit,
  floating,
  footer,
  nameActions,
  opensFromName,
}: {
  d: DiscussionItem;
  hit?: SearchHit;
  footer?: ReactNode;
  /** 拖曳時浮起的複本：不顯示最後更新。 */
  floating?: boolean;
} & CardNameOptions &
  Pick<DiscussionColumnProps, "onOpenDiscussion" | "onArchiveDiscussion" | "highlight">) {
  const { t, tn } = useI18n();
  const badge = statusBadge(d);
  return (
    <Card
      data-discussion={d.slug}
      size="nested"
      interactive
      className="group cursor-(--cursor-interaction)"
      onClick={() => onOpenDiscussion?.(d.slug)}
    >
      <CardHeader className="p-3 flex-row items-start gap-1.5">
        {/* slug（檔名）為標題——CLI 動詞把手，等寬強調；topic 降為卡身描述（LANGUAGE.md
            受控例外）。名稱列與變更卡共用（骨架統一）。 */}
        <CardNameRow
          text={d.slug}
          copyLabel={t("discussion.copySlug")}
          highlight={highlight}
          nameActions={nameActions}
          opensFromName={opensFromName}
        />
        <span className={`shrink-0 rounded-full px-1.5 py-0.5 text-[10px] font-semibold ${badge.cls}`}>
          {t(badge.labelKey)}
        </span>
        {/* 改進小章（spec「看板討論卡片的改進標示」）：隨 kind 恆定——已轉出與
            已封存側同樣顯示，不隨生命週期狀態變化或消失。 */}
        {isImproveKind(d.kind) && <ImproveStamp />}
        {/* 建立者圓點（anatomy 識別列右端）：全名進 tooltip、卡面不直出——與變更卡同款。 */}
        {d.createdBy && (
          <TooltipProvider>
            <IconStamp
              label={d.createdBy}
              className="inline-flex h-4 w-4 shrink-0 items-center justify-center rounded-full bg-muted text-[9px] font-bold text-muted-foreground"
            >
              {d.createdBy.charAt(0).toUpperCase()}
            </IconStamp>
          </TooltipProvider>
        )}
      </CardHeader>
      <CardContent className="p-3 pt-0 gap-2">
        <span className="text-xs leading-snug text-foreground/80">
          <HighlightText text={d.topic} query={highlight} />
        </span>
        {/* meta 列（anatomy 三列骨架）：輪數與建立時間並排，尾端是最後更新；建立者圓點已上移識別列。 */}
        <div className="flex items-center gap-2 text-xs text-muted-foreground">
          <span className="tabular-nums">{tn("common.rounds", d.rounds)}</span>
          <span className="tabular-nums">{d.created}</span>
          {!floating && (
            <TooltipProvider>
              <LastUpdated at={d.modifiedAt} className="ml-auto" />
            </TooltipProvider>
          )}
        </div>
        {/* stopPropagation 掛在按鈕自身而非整列：鈕旁空白仍冒泡開討論抽屜。 */}
        {d.status === "concluded" && onArchiveDiscussion && (
          <div className="flex gap-1.5">
            <Button
              variant="outline"
              size="sm"
              className="h-6 gap-1 px-2 text-xs"
              onClick={(e) => {
                e.stopPropagation();
                onArchiveDiscussion(d.slug);
              }}
            >
              <Archive className="h-3 w-3" /> {t("common.archive")}
            </Button>
          </div>
        )}
        {/* 全文命中 snippet 行（design D6/D7）：記錄全文命中時呈前後文＋高亮。 */}
        {hit && (
          <div
            data-snippet
            className="flex items-start gap-1 border-t border-border/40 pt-1.5 text-[11px] leading-snug text-muted-foreground"
          >
            <MessageSquareText className="mt-0.5 h-3 w-3 shrink-0" />
            <span className="min-w-0">
              <span className="font-mono">{hit.artifact}</span>{" "}
              <HighlightText text={hit.snippet} query={highlight} />
            </span>
          </div>
        )}
        <CardFooterSlot>{footer}</CardFooterSlot>
      </CardContent>
    </Card>
  );
}

/** 可拖排的全卡包裝：拖曳時原卡留在原位變淡，移動視覺由宿主 DragOverlay 呈現。 */
function SortableDiscussionCard({
  d,
  ...rest
}: { d: DiscussionItem; hit?: SearchHit; footer?: ReactNode } & Pick<
  DiscussionColumnProps,
  "onOpenDiscussion" | "onArchiveDiscussion" | "highlight"
>) {
  const { t } = useI18n();
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id: cardDndId("discussion", d.slug),
    attributes: SORTABLE_CARD,
  });
  return (
    <div
      ref={setNodeRef}
      style={{
        transform: CSS.Transform.toString(transform),
        transition,
        ...(isDragging ? { opacity: 0.35 } : undefined),
      }}
      {...attributes}
      {...listeners}
      aria-label={t("kanban.dragCard").replace("{name}", d.topic)}
    >
      <DiscussionCard d={d} {...rest} />
    </div>
  );
}

function PromotedRow({
  d,
  changes,
  archived,
  onOpenDiscussion,
}: { d: DiscussionItem } & Pick<DiscussionColumnProps, "changes" | "archived" | "onOpenDiscussion">) {
  const { t } = useI18n();
  // 衍生樹細列：slug（檔名）為首行錨點——CLI 動詞把手，帶複製鈕（LANGUAGE.md
  // 受控例外，desktop-ux-polish 擴充）；topic 降為次行描述；子變更以樹狀前綴
  // 逐列列出——父子（討論→衍生變更）關係一眼可讀。
  return (
    <div
      role="button"
      tabIndex={0}
      data-discussion={d.slug}
      className="group cursor-(--cursor-interaction) rounded-lg border border-border bg-card px-2.5 py-2 text-left transition-colors hover:border-foreground/20"
      onClick={() => onOpenDiscussion?.(d.slug)}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") onOpenDiscussion?.(d.slug);
      }}
    >
      {/* 複製鈕行內尾隨（design D4 複製鈕位置規則）：break-all 多行 slug 的按鈕
          直接跟在最後一個字元後流動，不以 flex 推至列右緣。 */}
      <span className="min-w-0 break-all font-mono text-xs font-semibold leading-tight">
        {d.slug}
        {/* 小章隨 kind 恆定（design「標示不隨生命週期變化」）——promoted 收合列同樣要帶。 */}
        {isImproveKind(d.kind) && (
          <span className="ml-1 inline-flex align-text-bottom">
            <ImproveStamp />
          </span>
        )}
        <CopyButton
          value={d.slug}
          label={t("discussion.copySlug")}
          className={cn("ml-1 align-text-bottom", REVEAL_ON_HOVER)}
        />
      </span>
      <span className="mt-0.5 block truncate text-[11px] text-muted-foreground">{d.topic}</span>
      <span className="mt-1 flex flex-col gap-0.5">
        {d.promotedTo.map((name, i) => (
          <span key={name} className="flex items-center gap-1 text-[11px] leading-tight">
            <span className="shrink-0 font-mono text-muted-foreground">
              {i === d.promotedTo.length - 1 ? "└" : "├"}
            </span>
            <span className="min-w-0 truncate font-medium">{name}</span>
            <span
              className={`shrink-0 rounded-full px-1.5 py-0.5 text-[10px] ${discussionChipClass(name, changes, archived)}`}
            >
              {t(discussionChipStage(name, changes, archived))}
            </span>
          </span>
        ))}
      </span>
    </div>
  );
}

/**
 * 看板第 0 欄「討論」（兩級呈現，上下兩區同屏、不互斥切換；design D3）：
 * - 上區：open／concluded 全尺寸卡（open 唯讀、concluded 帶「封存」動詞——
 *   轉為變更已自 GUI 撤除）。
 * - 欄底：「已轉出 N ›」常駐收合列（有 promoted 時呈現、預設收合），點按就地在
 *   收合列正上方展開 promoted 衍生樹細列（slug 首行＋topic＋衍生變更樹＋階段 chip）；
 *   展開狀態可由宿主受控（桌面 app 跨啟動保留），缺席時元件內部狀態、不持久化。
 */
export function DiscussionColumn({
  discussions,
  changes,
  archived,
  onOpenDiscussion,
  onArchiveDiscussion,
  action,
  renderDiscussionFooter,
  sortable,
  highlight,
  fulltextHits,
  loading,
  loadFailed,
  promotedExpanded,
  onPromotedExpandedChange,
}: DiscussionColumnProps) {
  const { t } = useI18n();
  const full = discussions.filter((d) => !isCollapsedPromoted(d));
  const promoted = discussions.filter(isCollapsedPromoted);
  // 收合列展開狀態（design D2）：兩個 props 皆提供時受控，否則內部狀態、預設收合。
  const controlled = promotedExpanded !== undefined && onPromotedExpandedChange !== undefined;
  const [localOpen, setLocalOpen] = useState(false);
  const promotedOpen = controlled ? promotedExpanded : localOpen;
  const togglePromoted = () => {
    if (controlled) onPromotedExpandedChange(!promotedOpen);
    else setLocalOpen((v) => !v);
  };
  const hitBySlug = new Map(
    (fulltextHits ?? []).filter((h) => h.kind === "discussion").map((h) => [h.id, h]),
  );
  const fullCards = full.map((d) =>
    sortable ? (
      <SortableDiscussionCard
        key={d.slug}
        d={d}
        highlight={highlight}
        hit={hitBySlug.get(d.slug)}
        onOpenDiscussion={onOpenDiscussion}
        onArchiveDiscussion={onArchiveDiscussion}
        footer={renderDiscussionFooter?.(d)}
      />
    ) : (
      <DiscussionCard
        key={d.slug}
        d={d}
        highlight={highlight}
        hit={hitBySlug.get(d.slug)}
        onOpenDiscussion={onOpenDiscussion}
        onArchiveDiscussion={onArchiveDiscussion}
        footer={renderDiscussionFooter?.(d)}
      />
    ),
  );
  // 欄殼與三個階段欄共用（BoardColumn，design D1）。
  return (
    <BoardColumn
      id="discussions"
      title={t("discussion.heading")}
      tone={DISCUSSION_COLUMN_TONE}
      count={loading || loadFailed ? null : full.length}
      trailing={action}
      empty={
        !loading && !loadFailed && full.length === 0 && promoted.length === 0
          ? t("discussion.none")
          : null
      }
      footer={
        !loading &&
        promoted.length > 0 && (
          <>
            {/* 展開的 promoted 細列落在收合列正上方的有界區塊（淡灰底上、自捲）：欄內全卡
                再多也看得到，不會被擠到卡片捲動區的最底部。不加 shrink-0——視窗很矮時區塊
                可被壓縮，收合列不會被欄外框的 overflow-hidden 切掉。relative 同卡片區：細列
                內的 absolute 元素受本區裁切。 */}
            {promotedOpen && (
              <div className="relative flex max-h-64 flex-col gap-1.5 overflow-y-auto px-2 pb-2">
                {promoted.map((d) => (
                  <PromotedRow
                    key={d.slug}
                    d={d}
                    changes={changes}
                    archived={archived}
                    onOpenDiscussion={onOpenDiscussion}
                  />
                ))}
              </div>
            )}
            <button
              type="button"
              aria-expanded={promotedOpen}
              onClick={togglePromoted}
              className="flex w-full shrink-0 items-center gap-2 border-t border-border/70 bg-card px-3 py-2 text-xs font-medium text-muted-foreground transition-colors hover:text-foreground"
            >
              <span className="flex-1 text-left tabular-nums">
                {t("discussion.promotedBar").replace("{n}", String(promoted.length))}
              </span>
              {/* 收合 ›、展開時指向展開出來的內容：細列展開在收合列上方，故朝上。 */}
              <ChevronRight
                className={`h-3.5 w-3.5 shrink-0 transition-transform ${promotedOpen ? "-rotate-90" : ""}`}
              />
            </button>
          </>
        )
      }
    >
      {loading ? (
        <ColumnSkeleton />
      ) : loadFailed ? (
        <ColumnLoadFailed />
      ) : sortable ? (
        <SortableContext
          items={full.map((d) => cardDndId("discussion", d.slug))}
          strategy={verticalListSortingStrategy}
        >
          {fullCards}
        </SortableContext>
      ) : (
        fullCards
      )}
    </BoardColumn>
  );
}
