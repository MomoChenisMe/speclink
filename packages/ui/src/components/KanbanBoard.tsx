import { useEffect, useState, type ReactNode } from "react";
import {
  DndContext,
  DragOverlay,
  PointerSensor,
  useSensor,
  useSensors,
  useDroppable,
  type DragEndEvent,
  type DragStartEvent,
} from "@dnd-kit/core";
import { SortableContext, useSortable, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { Archive } from "lucide-react";

import type { ArchivedItem, CardKind, ChangeItem, DiscussionItem, DiscussionLists, SearchHit } from "../adapter";
import {
  archiveZoneVisible,
  cardDndId,
  parseCardDndId,
  invalidDropTargets,
  resolveCardDrop,
  SORTABLE_CARD,
  type ColumnCards,
} from "../boardDnd";
import { useI18n } from "../i18n";
import { SEMANTIC_SURFACE, SEMANTIC_TONE } from "../tone";
import {
  EMPTY_FILTERS,
  creatorOwnership,
  matchesFilters,
  sameCreator,
  matchesFuzzy,
  matchesQuery,
  type BoardFilters,
} from "../search";
import { changeStage, STAGE_BADGE, STAGE_BAR, STAGE_GLYPH, STAGE_ICON, STAGES, type Stage } from "../stage";
import { BoardColumn, type ColumnTone } from "./BoardColumn";
import { BoardSearchBar } from "./BoardSearchBar";
import { PageHeader } from "./ui/page-header";
import { ChangeCard } from "./ChangeCard";
import { ColumnLoadFailed, ColumnSkeleton } from "./skeletons";
import {
  DiscussionCard,
  DiscussionColumn,
  isCollapsedPromoted,
  type PromotedExpansionProps,
} from "./DiscussionColumn";
import { Button } from "./ui/button";
import { SELECT_ALL, Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./ui/select";

/** 移動 8px 才視為拖曳——否則 dnd-kit 會吃掉單純點擊，導致卡片無法開啟詳情。 */
export const DRAG_ACTIVATION_DISTANCE = 8;

/** 各階段的視覺主題——每階一色相，全部取 stage.ts 的 stage-* token 對照；
 *  欄頂色相條與卡片進度條同用 bar（純 bg-stage-*）。 */
const STAGE_STYLE: Record<Stage, ColumnTone> = {
  proposed: {
    icon: STAGE_GLYPH.proposed,
    badge: STAGE_BADGE.proposed,
    bar: STAGE_BAR.proposed,
    iconCls: STAGE_ICON.proposed,
  },
  "in-progress": {
    icon: STAGE_GLYPH["in-progress"],
    badge: STAGE_BADGE["in-progress"],
    bar: STAGE_BAR["in-progress"],
    iconCls: STAGE_ICON["in-progress"],
  },
  ready: {
    icon: STAGE_GLYPH.ready,
    badge: STAGE_BADGE.ready,
    bar: STAGE_BAR.ready,
    iconCls: STAGE_ICON.ready,
  },
};

interface KanbanBoardBaseProps {
  changes: ChangeItem[];
  onOpenChange?: (name: string) => void;
  /** 封存請求：ready 卡的封存鈕與拖曳落點皆經此觸發（app 端接確認流程）；未提供時兩者都不出現。 */
  onArchive?: (name: string) => void;
  /** 退回提案中請求：派生進行中卡的退回鈕經此觸發（app 端接確認流程）。 */
  onRevert?: (name: string) => void;
  /** 討論清單；提供時看板擴為四欄，active 進第 0 欄（封存討論不上板）。 */
  discussions?: DiscussionLists;
  /** 已封存 change 清單（衍生樹細列的已封存態派生）。 */
  archivedChanges?: ArchivedItem[];
  onOpenDiscussion?: (slug: string) => void;
  /** concluded 討論卡的歸檔動詞（app 端接確認流程）；未提供時沒有封存鈕。轉為變更已自 GUI 撤除。 */
  onArchiveDiscussion?: (slug: string) => void;
  /** 變更卡與討論卡最下面由宿主提供的內容；在裡面按下與點擊不會拖曳或打開卡片。 */
  renderChangeFooter?: (change: ChangeItem) => ReactNode;
  renderDiscussionFooter?: (discussion: DiscussionItem) => ReactNode;
  /** 各欄標題上的動作：階段欄在計數左邊，討論欄在計數右邊；沒有給的欄不變。 */
  columnActions?: Partial<Record<Stage | "discussions", ReactNode>>;
  /** 看板搜尋字串（選配，與 onQuery 成對提供時渲染搜尋輸入並過濾卡片）。 */
  query?: string;
  onQuery?: (q: string) => void;
  /** 全文搜尋不可用的說明（remote capability 缺口）：提供時搜尋輸入 disabled
   * 並以其文字為 tooltip（title）；缺席＝照常（本地不受影響）。 */
  searchUnavailableReason?: string;
  /** 卡片檢視被藏起來（看板頁正顯示路線圖）時由宿主提供：搜尋快捷鍵與「搜尋看板」改呼叫它，
   * 由宿主切回卡片再聚焦，不去聚焦藏起來的輸入。 */
  onRevealSearch?: () => void;
  /** workspace 全文查詢命中（design D6）：命中卡片併入可見集合並呈 snippet 行。 */
  fulltextHits?: SearchHit[];
  /**
   * 欄內拖排寫回（design D5/D6）：同欄放開時以 arrayMove 後的前後鄰居回報
   * （null＝欄頂／欄底）；未提供時卡片不掛 sortable（封存拖放照舊）。
   */
  onReorder?: (kind: CardKind, id: string, prevId: string | null, nextId: string | null) => void;
  /** 拖排不可用時的使用者可見說明；文字由宿主依 capability 與語系提供。 */
  reorderUnavailableReason?: string;
  /** 清單 payload 的頂層 planError（spec「依賴成環時看板提示」）：非 null 時欄位
   * 上方一行「依賴成環：」＋原文；卡片因欄位缺席自然無波次章，拖排照常。 */
  planError?: string | null;
  /** 拖曳手勢期間（按住～放開）回報 true——宿主據此讓外部刷新讓路（任務列同款）。 */
  onDragActiveChange?: (active: boolean) => void;
  /** 首訪 workspace 的整批載入未完成：各欄以佔位卡呈現，欄名照常、不出空態文案。
   * 已有舊快取時為 false——舊資料照常顯示、刷新完成靜默換新（design D2）。 */
  loading?: boolean;
  /** 首訪整批載入以失敗收場：各欄卡片區顯示載入失敗提示，取代空態文案。
   * 讀不到 ≠ 確認是空的；loading 為真時不生效（重試在途，先畫骨架）。 */
  loadFailed?: boolean;
  /** 頁標題（design D6）：提供時以頁標題區包住搜尋列（搜尋與篩選在標題同一列右端）；
   * 缺席＝搜尋列照舊單獨一列。 */
  title?: string;
  description?: string;
  /** 緊接在頁標題後面的內容，要有 title 才有位置（Speclink Herd 的看法切換）。有它時依賴成環的說明排在標題列
   * 下面，切換看法時標題才不會移動。 */
  titleExtra?: ReactNode;
  /** 頁首的「看板｜路線圖」切換（宿主給 BoardViewSwitch）：放在頁首最右端、搜尋列之後——
   * 路線圖的頁首只有這個切換，兩種檢視的切換才停在同一個位置。 */
  viewSwitch?: ReactNode;
  /** 頁首右側、搜尋列左邊的動作（名稱與 RoadmapView 相同）；沒有給時頁首不變。 */
  headerAction?: ReactNode;
  /** 看板目前呈現順序（含搜尋與篩選；design D2）——詳情頁 ‹ n／m › 與 ⌥↑／⌥↓ 的序列。
   * 變更依欄序（提案中 → 進行中 → 已就緒）再依欄內順序；討論為上區全卡依序、其後接
   * 欄底「已轉出」細列（不論收合）。順序改變時才回報。 */
  onVisibleOrderChange?: (order: { changes: string[]; discussions: string[] }) => void;
}

/** 另含討論欄底「已轉出」收合列的展開狀態（design D2）：同名透傳 DiscussionColumn——
 * 兩者同進同出時受控（桌面 app 跨啟動保留），皆缺席時欄內部狀態、不持久化。 */
export type KanbanBoardProps = KanbanBoardBaseProps & PromotedExpansionProps;

/**
 * 拖曳變更卡時才浮現的封存落點（design D8）：絕對定位浮層疊於看板右緣上方、
 * 不參與欄列佈局——浮現與消失時欄寬零變動。外觀只取 theme token（主色虛線框
 * ＋主色淡底，isOver 時底色加深；desktop-board-reskin D3）。
 */
function ArchiveDropZone() {
  const { t } = useI18n();
  const { setNodeRef, isOver } = useDroppable({ id: "archived" });
  return (
    <div
      ref={setNodeRef}
      data-column="archived"
      className={`absolute inset-y-2 right-2 z-10 flex w-[120px] flex-col items-center justify-center gap-2 rounded-2xl border-2 border-dashed border-primary/60 text-primary transition-colors ${
        isOver ? "bg-primary/20" : "bg-primary/10"
      }`}
    >
      <Archive className="h-5 w-5" />
      <span className="text-xs font-medium">{t("kanban.dropToArchive")}</span>
    </div>
  );
}

function SortableCard({
  change,
  barClass,
  highlight,
  hit,
  invalidTarget,
  ...rest
}: {
  change: ChangeItem;
  barClass: string;
  highlight?: string;
  hit?: SearchHit;
  /** 拖動中此卡為不合法落點（會跨越宣告依賴）：降透明度並標 data-drop-invalid。 */
  invalidTarget?: boolean;
  footer?: ReactNode;
} & Pick<KanbanBoardProps, "onOpenChange" | "onArchive" | "onRevert">) {
  const { t } = useI18n();
  // 拖曳時原卡片留在原位變淡；移動的視覺由 DragOverlay 呈現（不受欄位 overflow 裁切）。
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id: cardDndId("change", change.name),
    attributes: SORTABLE_CARD,
  });
  return (
    <div
      ref={setNodeRef}
      style={{
        transform: CSS.Transform.toString(transform),
        transition,
        ...(isDragging ? { opacity: 0.35 } : invalidTarget ? { opacity: 0.4 } : undefined),
      }}
      {...attributes}
      {...listeners}
      aria-label={t("kanban.dragCard").replace("{name}", change.name)}
      data-drop-invalid={invalidTarget ? "true" : undefined}
    >
      <ChangeCard
        change={change}
        barClass={barClass}
        highlight={highlight}
        hit={hit}
        onOpen={rest.onOpenChange}
        onArchive={rest.onArchive}
        onRevert={rest.onRevert}
        footer={rest.footer}
      />
    </div>
  );
}

/** 依賴成環的提示：看板的卡片檢視與路線圖共用同一個（含引擎的成環訊息）。 */
export function PlanCycleNote({ planError }: { planError: string }) {
  const { t } = useI18n();
  return (
    <div role="note" className={`rounded-md border px-3 py-2 text-xs ${SEMANTIC_SURFACE.warning} ${SEMANTIC_TONE.warning}`}>
      {t("board.planCycle")}
      {planError}
    </div>
  );
}

/**
 * 生命週期看板：討論（第 0 欄，傳入 discussions 時）＋提案中／進行中／已就緒
 * 三欄（彩色主題）；欄內拖排（onReorder 提供時）、拖曳時浮現封存落點。
 */
export function KanbanBoard({
  changes,
  onOpenChange,
  onArchive,
  onRevert,
  discussions,
  archivedChanges,
  onOpenDiscussion,
  onArchiveDiscussion,
  renderChangeFooter,
  renderDiscussionFooter,
  columnActions,
  query,
  onQuery,
  fulltextHits,
  searchUnavailableReason,
  onRevealSearch,
  onReorder,
  reorderUnavailableReason,
  planError,
  onDragActiveChange,
  loading,
  loadFailed,
  title,
  description,
  titleExtra,
  viewSwitch,
  headerAction,
  onVisibleOrderChange,
  ...promotedExpansion
}: KanbanBoardProps) {
  const [activeId, setActiveId] = useState<string | null>(null);
  const { t } = useI18n();
  // 載入中優先於失敗提示：重試在途時先畫骨架，不留上一輪的失敗殘影。
  const failed = !loading && !!loadFailed;
  // 搜尋過濾（spec「看板搜尋過濾卡片」）：變更卡以名稱與摘要、討論卡以主題與
  // slug 比對；比對規則共用 matchesQuery（與已封存頁一致）。空（或僅空白）即全量。
  // 篩選 chips（design D5）：元件 local、不持久化；與搜尋字串 AND 交集。
  const showSearch = query !== undefined && onQuery !== undefined;
  const [filters, setFilters] = useState<BoardFilters>(EMPTY_FILTERS);
  // 篩選 chips 的展開狀態（design D5）：預設收合、不持久化；啟用中維度數供開關鈕徽章。
  const [filtersOpen, setFiltersOpen] = useState(false);
  // chip 選項自現有清單派生：建立者以人為單位（design D2）、來源討論取 promoted_to 非空者。
  const creators = creatorOwnership([...changes, ...(discussions?.active ?? [])]);
  // 重載後歸屬可能改變（沒有識別的名稱併進新出現的識別）：選定的人跟著走，
  // 不在看板上了就清掉這個維度。render 中依前一份 state 調整自己的 state 是 React 允許的寫法。
  const creator = filters.creator && creators.resolve(filters.creator);
  if (!sameCreator(creator, filters.creator)) setFilters({ ...filters, creator });
  const creatorIndex = creators.options.findIndex((o) => sameCreator(o.key, creator));
  const activeFilterCount = [filters.creator, filters.createdWithin, filters.fromDiscussion].filter(
    (v) => v !== null,
  ).length;
  const today = new Date().toISOString().slice(0, 10);
  // 三層比對任一命中即顯示（spec）：欄位子字串、名稱層 fuzzy（僅名稱／slug，
  // design D7）、全文命中集合（design D6）——再與篩選 chips 取 AND。
  const q = query ?? "";
  const hitByCard = new Map((fulltextHits ?? []).map((h) => [`${h.kind}:${h.id}`, h]));
  const visibleChanges = changes.filter(
    (c) =>
      (matchesQuery(q, c.name, c.summary) ||
        matchesFuzzy(q, c.name) ||
        hitByCard.has(`change:${c.name}`)) &&
      matchesFilters(filters, { ...c, creator: creators.keyOf(c) }, today),
  );
  const visibleDiscussions = discussions?.active.filter(
    (d) =>
      (matchesQuery(q, d.topic, d.slug) ||
        matchesFuzzy(q, d.slug) ||
        hitByCard.has(`discussion:${d.slug}`)) &&
      matchesFilters(filters, { ...d, creator: creators.keyOf(d) }, today),
  );
  const sourceDiscussions = (discussions?.active ?? []).filter((d) => d.promotedTo.length > 0);
  const byStage: Record<Stage, ChangeItem[]> = { proposed: [], "in-progress": [], ready: [] };
  for (const c of visibleChanges) byStage[changeStage(c)].push(c);
  // 就緒名單自全清單派生（不經搜尋過濾）：落點浮現與 dragEnd 的 archived 分支
  // 共用同一判定（archive-readiness-gating D3）。
  const readyIds: ReadonlySet<string> = new Set(
    changes.filter((c) => changeStage(c) === "ready").map((c) => c.name),
  );
  const dragging = activeId !== null;
  const activeCard = activeId ? parseCardDndId(activeId) : null;
  const activeChange =
    activeCard?.kind === "change" ? changes.find((c) => c.name === activeCard.id) ?? null : null;
  const activeDiscussion =
    activeCard?.kind === "discussion"
      ? discussions?.active.find((d) => d.slug === activeCard.id) ?? null
      : null;

  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: DRAG_ACTIVATION_DISTANCE } }),
  );

  // 呈現順序回報（design D2）：以序列內容為依賴，順序真的變了才通知宿主。
  const changeOrder = STAGES.flatMap((stage) => byStage[stage].map((c) => c.name));
  const discussionOrder = visibleDiscussions
    ? [
        ...visibleDiscussions.filter((d) => !isCollapsedPromoted(d)),
        ...visibleDiscussions.filter(isCollapsedPromoted),
      ].map((d) => d.slug)
    : [];
  const orderKey = JSON.stringify([changeOrder, discussionOrder]);
  useEffect(() => {
    onVisibleOrderChange?.({ changes: changeOrder, discussions: discussionOrder });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [orderKey]);

  // 落點解析輸入：每欄「可見」卡的識別碼（視覺序）——搜尋過濾中拖排沿同一語意
  //（spec：新鍵介於可見前後鄰居之間）。討論欄只有全卡參與（promoted 收合列不拖）。
  const columns: ColumnCards[] = [
    ...(visibleDiscussions
      ? [
          {
            kind: "discussion" as const,
            ids: visibleDiscussions.filter((d) => !isCollapsedPromoted(d)).map((d) => d.slug),
          },
        ]
      : []),
    ...STAGES.map((stage) => ({ kind: "change" as const, ids: byStage[stage].map((c) => c.name) })),
  ];

  // 不合法落點（spec「拖排時不合法落點灰化」；design D3 前端層）：只用宣告依賴
  // ——payload 缺 dependsOn（remote、plan 成環）時集合為空，判定歸 boardDnd 純函式。
  // 同欄全序自全清單派生（不經搜尋過濾，與 readyIds 同款）：被過濾隱藏的前置仍決定
  // 其上方位置不合法，集合只多含隱藏卡、不影響可見卡的標記。
  const invalidTargets: ReadonlySet<string> = (() => {
    // 成環時沒有可信的順序可守（spec：planError 非 null 時無不合法落點）。
    if (!activeChange || planError) return new Set<string>();
    const stage = changeStage(activeChange);
    const column: ColumnCards = {
      kind: "change",
      ids: changes.filter((c) => changeStage(c) === stage).map((c) => c.name),
    };
    const deps = new Map(changes.map((c) => [c.name, c.dependsOn ?? []]));
    return invalidDropTargets(column, deps, activeChange.name);
  })();

  const handleDragStart = (e: DragStartEvent) => {
    setActiveId(String(e.active.id));
    onDragActiveChange?.(true);
  };

  const handleDragEnd = (e: DragEndEvent) => {
    setActiveId(null);
    // 放開即結束手勢；同一事件內 onReorder 使宿主寫回＋refresh，讓路無縫接手。
    onDragActiveChange?.(false);
    if (!e.over) return;
    const over = String(e.over.id);
    const active = String(e.active.id);
    if (over === "archived") {
      // 落點不可見時理論上不會 over，就緒判定守住快速手勢與測試路徑（D3）。
      const card = parseCardDndId(active);
      if (card?.kind === "change" && readyIds.has(card.id)) onArchive?.(card.id);
      return;
    }
    // 同欄放開才寫回；跨欄、欄容器、原位一律 null → 彈回、零寫入。
    const drop = resolveCardDrop(columns, active, over);
    if (!drop) return;
    // 放開於不合法落點：卡片回到原位、零寫回（引擎另守一次）。
    if (drop.kind === "change" && invalidTargets.has(parseCardDndId(over)?.id ?? "")) return;
    onReorder?.(drop.kind, drop.id, drop.prevId, drop.nextId);
  };

  const searchBar = showSearch && (
    <BoardSearchBar
      query={query}
      onQuery={onQuery}
      disabledReason={searchUnavailableReason}
      onReveal={onRevealSearch}
      hitCount={visibleChanges.length + (visibleDiscussions?.length ?? 0)}
      filtersOpen={filtersOpen}
      onToggleFilters={() => setFiltersOpen((v) => !v)}
      onCloseFilters={() => setFiltersOpen(false)}
      activeFilterCount={activeFilterCount}
    >
      {/* 篩選面板內容（design D5）：三維度選單直欄堆疊，選回「全部」即單獨清除。 */}
      <div className="flex flex-col gap-1">
        <span className="text-xs font-medium text-muted-foreground">{t("filter.createdBy")}</span>
        <Select
          value={creatorIndex < 0 ? SELECT_ALL : String(creatorIndex)}
          onValueChange={(v) =>
            setFilters({ ...filters, creator: v === SELECT_ALL ? null : creators.options[Number(v)].key })
          }
        >
          <SelectTrigger aria-label={t("filter.createdBy")}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={SELECT_ALL}>{t("filter.all")}</SelectItem>
            {/* 選項的值是在選單裡的位置：歸屬是物件，Select 的值只能是字串。 */}
            {creators.options.map((c, i) => (
              <SelectItem key={i} value={String(i)}>
                {c.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
      <div className="flex flex-col gap-1">
        <span className="text-xs font-medium text-muted-foreground">{t("filter.createdWithin")}</span>
        <Select
          value={filters.createdWithin ?? SELECT_ALL}
          onValueChange={(v) =>
            setFilters({
              ...filters,
              createdWithin: (v === SELECT_ALL
                ? null
                : v) as BoardFilters["createdWithin"],
            })
          }
        >
          <SelectTrigger aria-label={t("filter.createdWithin")}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={SELECT_ALL}>{t("filter.all")}</SelectItem>
            <SelectItem value="7d">{t("filter.range7d")}</SelectItem>
            <SelectItem value="30d">{t("filter.range30d")}</SelectItem>
            <SelectItem value="earlier">{t("filter.rangeEarlier")}</SelectItem>
          </SelectContent>
        </Select>
      </div>
      <div className="flex flex-col gap-1">
        <span className="text-xs font-medium text-muted-foreground">{t("filter.fromDiscussion")}</span>
        <Select
          value={filters.fromDiscussion ?? SELECT_ALL}
          onValueChange={(v) =>
            setFilters({ ...filters, fromDiscussion: v === SELECT_ALL ? null : v })
          }
        >
          <SelectTrigger aria-label={t("filter.fromDiscussion")}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={SELECT_ALL}>{t("filter.all")}</SelectItem>
            {sourceDiscussions.map((d) => (
              <SelectItem key={d.slug} value={d.slug}>
                {d.slug}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
      {activeFilterCount > 0 && (
        <Button
          type="button"
          variant="ghost"
          size="sm"
          className="h-7 justify-center text-xs text-muted-foreground hover:text-foreground"
          onClick={() => setFilters(EMPTY_FILTERS)}
        >
          {t("filter.clearAll")}
        </Button>
      )}
    </BoardSearchBar>
  );

  const cycleNote = planError && <PlanCycleNote planError={planError} />;
  const headerActions =
    headerAction || viewSwitch || searchBar ? (
      <>
        {headerAction}
        {searchBar}
        {viewSwitch}
      </>
    ) : undefined;

  return (
    <DndContext
      sensors={sensors}
      onDragStart={handleDragStart}
      onDragEnd={handleDragEnd}
      onDragCancel={() => {
        setActiveId(null);
        onDragActiveChange?.(false);
      }}
    >
      <div className="flex h-full min-h-0 flex-col gap-3">
      {reorderUnavailableReason && (
        <div
          role="note"
          className="rounded-md border border-border bg-muted/40 px-3 py-2 text-xs text-muted-foreground"
        >
          {reorderUnavailableReason}
        </div>
      )}
      {!titleExtra && cycleNote}
      {title ? (
        <PageHeader title={title} description={description} extra={titleExtra} actions={headerActions} />
      ) : (
        headerActions
      )}
      {titleExtra && cycleNote}
      {/* relative wrapper 供封存落點浮層錨定於「可視」右緣（design D8）——浮層
          在捲動容器之外、不進 flex 流，欄寬零變動且不隨水平捲動漂移。 */}
      <div className="relative flex-1 min-h-0">
      {/* 等寬 grid 填滿主區（design D1）：欄最小 220px，再窄才水平捲動；討論欄缺席時三欄。
          relative：欄內 absolute 元素至少被 grid 裁切，不落到外層 wrapper 撐高主區。 */}
      <div
        className={`relative grid h-full min-h-0 gap-3 overflow-x-auto ${
          discussions
            ? "grid-cols-[repeat(4,minmax(220px,1fr))]"
            : "grid-cols-[repeat(3,minmax(220px,1fr))]"
        }`}
      >
        {discussions && (
          <DiscussionColumn
            discussions={visibleDiscussions ?? []}
            changes={changes}
            archived={archivedChanges ?? []}
            onOpenDiscussion={onOpenDiscussion}
            onArchiveDiscussion={onArchiveDiscussion}
            action={columnActions?.discussions}
            renderDiscussionFooter={renderDiscussionFooter}
            sortable={!!onReorder}
            highlight={q}
            fulltextHits={fulltextHits}
            loading={loading}
            loadFailed={failed}
            {...promotedExpansion}
          />
        )}
        {STAGES.map((stage) => (
          <BoardColumn
            key={stage}
            id={stage}
            title={t(`stage.${stage}`)}
            tone={STAGE_STYLE[stage]}
            count={loading || failed ? null : byStage[stage].length}
            action={columnActions?.[stage]}
            // 空欄（過濾後零卡且非載入中／失敗）：置中灰字；搜尋無命中時同樣顯示。
            empty={
              !loading && !failed && byStage[stage].length === 0
                ? t(`board.emptyColumn.${stage}`)
                : null
            }
          >
            {loading ? (
              <ColumnSkeleton />
            ) : failed ? (
              <ColumnLoadFailed />
            ) : onReorder ? (
              <SortableContext
                items={byStage[stage].map((c) => cardDndId("change", c.name))}
                strategy={verticalListSortingStrategy}
              >
                {byStage[stage].map((c) => (
                  <SortableCard
                    key={c.name}
                    change={c}
                    barClass={STAGE_STYLE[stage].bar}
                    highlight={q}
                    hit={hitByCard.get(`change:${c.name}`)}
                    invalidTarget={invalidTargets.has(c.name)}
                    onOpenChange={onOpenChange}
                    onArchive={onArchive}
                    onRevert={onRevert}
                    footer={renderChangeFooter?.(c)}
                  />
                ))}
              </SortableContext>
            ) : (
              byStage[stage].map((c) => (
                <ChangeCard
                  key={c.name}
                  change={c}
                  barClass={STAGE_STYLE[stage].bar}
                  highlight={q}
                  hit={hitByCard.get(`change:${c.name}`)}
                  onOpen={onOpenChange}
                  onArchive={onArchive}
                  onRevert={onRevert}
                  footer={renderChangeFooter?.(c)}
                />
              ))
            )}
          </BoardColumn>
        ))}
      </div>
      {/* 僅能封存、且拖曳已就緒變更卡時浮現（archiveZoneVisible）：非就緒卡＝純排序、
          討論卡不可封存，皆不得造成佈局變動。 */}
      {onArchive && dragging && archiveZoneVisible(activeId, readyIds) && <ArchiveDropZone />}
      </div>
      </div>
      {/* 拖曳浮動複本：渲染在最上層，不受欄位 overflow 裁切。封存鈕和原卡一樣有或沒有，高度才不會變。 */}
      <DragOverlay dropAnimation={null}>
        {activeChange ? (
          <div className="rounded-xl shadow-lg rotate-2 cursor-grabbing">
            <ChangeCard
              change={activeChange}
              barClass={STAGE_STYLE[changeStage(activeChange)].bar}
              onArchive={onArchive}
              floating
            />
          </div>
        ) : activeDiscussion ? (
          <div className="rounded-xl shadow-lg rotate-2 cursor-grabbing">
            <DiscussionCard d={activeDiscussion} onArchiveDiscussion={onArchiveDiscussion} floating />
          </div>
        ) : null}
      </DragOverlay>
    </DndContext>
  );
}
