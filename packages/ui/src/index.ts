// @speclink/ui — 跨桌面/web 共用的呈現元件庫。
//
// 元件為純呈現、資料由 props 注入；資料源經 SpeclinkDataSource 介面解耦（見 adapter.ts）。

export const UI_PACKAGE = "@speclink/ui";

// UI 介面 i18n（zh-TW／en；與 config locale 無關）
export {
  I18nProvider,
  useI18n,
  MESSAGES,
  translatorFor,
  dictionaryProblems,
  type Translator,
  type UiLocale,
  type I18nProviderProps,
} from "./i18n";
export {
  detectSystemLocale,
  readLocalePreference,
  writeLocalePreference,
  resolveUiLocale,
  type LocalePreference,
} from "./locale";
export {
  readThemePreference,
  writeThemePreference,
  THEME_STORAGE_KEY,
  applyThemePreference,
  type ThemePreference,
} from "./theme";

export { detectPlatform, modKey, type Platform } from "./platform";

// shadcn/ui 設計系統原語（跨桌面/web 共用）
export { cn } from "./lib/utils";
export { Toaster } from "./components/ui/sonner";
export { Button, buttonVariants, type ButtonProps } from "./components/ui/button";
export {
  Card,
  CardHeader,
  CardTitle,
  CardContent,
  CardFooter,
  NESTED_CARD_BUTTON,
} from "./components/ui/card";
export { Badge, badgeVariants, type BadgeProps } from "./components/ui/badge";
export { StatusDot, StatusPill, StatusText, type StatusPillLabel, type StatusPillTone } from "./components/ui/status-pill";
export { Callout, type CalloutProps, type CalloutTone } from "./components/ui/callout";
export {
  Table,
  TableHeader,
  TableBody,
  TableRow,
  TableHead,
  TableCell,
  TableCaption,
} from "./components/ui/table";
export {
  AlertDialog,
  AlertDialogContent,
  AlertDialogHeader,
  AlertDialogFooter,
  AlertDialogTitle,
  AlertDialogDescription,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogLook,
} from "./components/ui/alert-dialog";
export { ConfirmDialog, type ConfirmDialogProps } from "./components/ui/confirm-dialog";
export { Label } from "./components/ui/label";
export {
  Sheet,
  SheetContent,
  SheetTrigger,
  SheetClose,
  SheetHeader,
  SheetTitle,
  SheetDescription,
} from "./components/ui/sheet";

export type {
  SpeclinkDataSource,
  CardKind,
  ListView,
  ChangeItem,
  ChangeListPayload,
  UnpromotedCutItem,
  ChangeOverlap,
  ChangeRequirementOverlap,
  DeltaOperation,
  SpecItem,
  ArchivedItem,
  DiscussionItem,
  DiscussionLists,
  DiscussionCut,
  DiscussionDocument,
  ManualIndex,
  ManualPageItem,
  SearchHit,
  Verb,
  AnalyzeFinding,
  AnalyzeDimension,
  AnalyzeReport,
  VerbDrawerResult,
  RevertBlockedEvidence,
  TicketStation,
  TicketFinding,
  TicketRound,
  StationTicket,
  ReviewBaseline,
  ReviewList,
  ReviewRules,
} from "./adapter";
export { RevertBlockedError, toRevertError, emptyManualIndex, REVIEW_LISTS, DEFAULT_SPEC_DIR } from "./adapter";
export {
  RevertBlockedDialog,
  type RevertBlockedInfo,
  type RevertBlockedDialogProps,
} from "./components/RevertBlockedDialog";
export { cardDndId, parseCardDndId, resolveCardDrop, type ColumnCards } from "./boardDnd";
export { DocumentTree } from "./components/DocumentTree";
export type { DocumentTreeProps, TreeSelection } from "./components/DocumentTree";
export { DocumentViewer } from "./components/DocumentViewer";
export type { DocumentViewerProps } from "./components/DocumentViewer";
export { TicketView, type TicketViewProps } from "./components/TicketView";
export { QualityDoc, hasQuality, type QualityDocProps } from "./components/QualityDoc";
export { SeverityTag } from "./components/SeverityTag";
export { BaselineSmellList } from "./components/BaselineSmellList";

// 列滑過才出現的控制項（複製鈕、撤銷鈕）共用的顯隱 class
export { REVEAL_ON_GROUP_HOVER } from "./reveal";

// 狀態語意色（單一來源；三紅分工見 tone.ts 表頭）
export { SEMANTIC_TONE, SEMANTIC_SURFACE, type SemanticTone } from "./tone";

// 看板
export {
  awaitingManualCount,
  changeStage,
  DISCUSSION_TONE,
  planArchiveAfter,
  planBlockedBy,
  planBlockedLabel,
  planRequirementOverlap,
  planWave,
  planWaveLabel,
  STAGE_BADGE,
  STAGE_BAR,
  STAGE_GLYPH,
  STAGE_ICON,
  STAGES,
  type Stage,
} from "./stage";
export { siblingChangesOf } from "./siblings";
export { archivedName, latestArchived } from "./archived";
export { promotedLinks } from "./components/PromotedDoc";
export { parseTasks, type TaskLine } from "./tasks";
export type { ArtifactStatus, StatusReport } from "./adapter";
export { ChangeCard, type ChangeCardProps } from "./components/ChangeCard";
export { HighlightText } from "./components/HighlightText";
export { KanbanBoard, PlanCycleNote, type KanbanBoardProps } from "./components/KanbanBoard";
export { RoadmapView, BoardViewSwitch, type BoardMode, type RoadmapViewProps } from "./components/RoadmapView";
export {
  DiscussionCard,
  DiscussionColumn,
  isCollapsedPromoted,
  type DiscussionColumnProps,
} from "./components/DiscussionColumn";
export {
  DiscussionDetailPage,
  discussionStatusPill,
  type DiscussionDetailPageProps,
} from "./components/DiscussionDetailPage";

// 清單 + 分頁 + 富文本
export { Markdown, type MarkdownProps } from "./components/Markdown";
export { STRIP_TRIGGER, Tabs, TabsList, TabsTrigger, TabsContent } from "./components/ui/tabs";
export { Input } from "./components/ui/input";
export { Tooltip, TooltipTrigger, TooltipContent, TooltipProvider } from "./components/ui/tooltip";
export {
  SELECT_ALL,
  Select,
  SelectGroup,
  SelectValue,
  SelectTrigger,
  SelectContent,
  SelectLabel,
  SelectItem,
  SelectSeparator,
} from "./components/ui/select";
export { Checkbox, type CheckboxProps } from "./components/ui/checkbox";
export { Switch, type SwitchProps } from "./components/ui/switch";
export {
  SettingsPageHeader,
  SettingsCard,
  SettingsRow,
  SettingsLinkRow,
  SettingsChoice,
  SettingsGroupHeader,
  type SettingsChoiceOption,
  type SettingsChoiceGroup,
  isSettingsChoiceGroup,
} from "./components/ui/settings";
export {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  DropdownMenuSubContent,
} from "./components/ui/dropdown-menu";
export {
  ContextMenu,
  ContextMenuTrigger,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuLabel,
  ContextMenuSeparator,
} from "./components/ui/context-menu";
export { Kbd, MenuNote, MenuShortcut } from "./components/ui/kbd";
export { PageHeader } from "./components/ui/page-header";
export { Breadcrumbs, type Crumb } from "./components/Breadcrumbs";
export { DetailNav } from "./components/DetailNav";
export { StepProgress } from "./components/StepProgress";
export { Textarea, type TextareaProps } from "./components/ui/textarea";
export { Skeleton } from "./components/ui/skeleton";
export {
  CardSkeleton,
  ColumnSkeleton,
  ColumnLoadFailed,
  RowSkeleton,
  DocSkeleton,
} from "./components/skeletons";

// 富詳情
export type { ChangeMetaInfo } from "./adapter";
export { specDeltaCounts, specPath, splitDeltaSections, sumDeltaCounts, formatDeltaCounts, type DeltaCounts } from "./delta";
export { ChangeDetailPage, changeArtifactAt, type ChangeDetailPageProps } from "./components/ChangeDetailPage";
export {
  IdentityName,
  STAGE_PILL_TONE,
  displayName,
  type DocumentLocation,
  type DocumentRef,
  type DocumentTarget,
} from "./components/DetailHeader";
export { DocumentActionsMenu } from "./components/DocumentActionsMenu";
export {
  DetailShell,
  DOC_HEADINGS,
  DetailIdentity,
  DetailTreeLabel,
  DetailStatus,
  DocHeader,
  DocTiles,
  DocBody,
  DetailActions,
  DetailActionsSlot,
  DetailActionsSlotProvider,
  type DetailLayout,
  type DetailShellProps,
  type DetailIdentityProps,
  type DetailRelation,
  type DocHeaderProps,
} from "./components/DetailShell";

// 互動任務、彩色 delta、封存頁
export { parseTaskDoc, type TaskDocItem } from "./tasks";
export { TaskList, type TaskListProps } from "./components/TaskList";
export { DeltaBadges, CapabilityHeader, DeltaCapSection } from "./components/DeltaBadges";
// 變更文件渲染器（desktop-change-doc-views）：提案、設計、需求段、排程與閱讀卡標題區的推導。
export { ProposalDoc, type ProposalDocProps } from "./components/ProposalDoc";
export { DesignDoc, type DesignDocProps, type DecisionJump } from "./components/DesignDoc";
export { PlanDoc } from "./components/PlanDoc";
export { RequirementBlock, type RequirementBlockProps, type RequirementDelta } from "./components/RequirementBlock";
export { changeDocSummary, type ChangeDocData } from "./components/changeDocSummary";
export {
  splitH2Sections,
  parseListItems,
  listItemsOf,
  splitAlternative,
  parseImpact,
  parseCapabilities,
  parseGoalsNonGoals,
  parseDecisions,
  parseContractRows,
  splitRisk,
  splitTaskText,
  newCapabilities,
  removedScenarios,
  splitScenarioSteps,
  findingAxis,
  proposalShape,
  type H2Section,
  type SplitDoc,
  type ListItem,
  type ListBlock,
  type ImpactData,
  type CapabilityRow,
  type DecisionData,
  type TaskTextParts,
} from "./docModel";
// 討論文件渲染器（desktop-discussion-doc-views）：結論、討論過程、背景、衍生變更與閱讀卡標題區的推導。
export { ConclusionDoc, type ConclusionDocProps, type CutStage } from "./components/ConclusionDoc";
export { RoundsDoc } from "./components/RoundsDoc";
export { ContextDoc, type ContextDocProps } from "./components/ContextDoc";
export { PromotedDoc, promotedRows, type PromotedRow } from "./components/PromotedDoc";
export {
  discussionDocSummary,
  discussionDocProvenance,
  discussionDocData,
  type DiscussionDocData,
} from "./components/discussionDocSummary";
// 記錄解析器留在套件內部；只延續原本就公開的區段切分。
export { splitDiscussionSections, type DiscussionSections } from "./discussionModel";
export { CopyButton, type CopyButtonProps } from "./components/CopyButton";
export { EmptyState, type EmptyStateProps } from "./components/EmptyState";
export { SectionHeader, type SectionHeaderProps } from "./components/SectionHeader";
export { CommandChip, ExpandToggle, InlineMarks, MoreToggle } from "./components/DocParts";
export { BrandMark, Wordmark } from "./components/Brand";
export { NavItem, type NavItemProps } from "./components/NavItem";
export { ProjectTile, projectInitial } from "./components/ProjectTile";
export { ListRow, type ListRowProps } from "./components/ListRow";
export { ListCard, type ListCardProps } from "./components/ListCard";
export {
  ListPager,
  usePaging,
  PAGE_SIZE,
  PAGE_SIZE_OPTIONS,
  type ListPagerProps,
} from "./components/ListPager";
export { SearchField, type SearchFieldProps } from "./components/SearchField";
export { matchesQuery } from "./search";
export { ArchivedList, type ArchivedListProps } from "./components/ArchivedList";
export { ArchivedDetailPage, type ArchivedDetailPageProps, type ArchivedTarget } from "./components/ArchivedDetailPage";
export { ReviewArchiveDialog, type ReviewArchiveDialogProps } from "./components/ReviewArchiveDialog";
export {
  REVIEW_ICON,
  REVIEW_LABEL_KEY,
  REVIEW_PILL_TONE,
  REVIEW_TONE,
  type ReviewBadgeStatus,
} from "./components/reviewStyle";
export {
  VERIFY_ICON,
  VERIFY_LABEL_KEY,
  VERIFY_PILL_TONE,
  VERIFY_TONE,
  type VerifyBadgeStatus,
} from "./components/verifyStyle";

// 規格頁
export { SpecList, sortSpecs, specPurpose, type SpecListProps } from "./components/SpecList";
export { SpecDetailPage, type SpecDetailPageProps } from "./components/SpecDetailPage";
export {
  fenceFlags,
  parseSpecSections,
  type SpecRequirement,
  type SpecScenario,
  type SpecSections,
} from "./specSections";

// 手冊頁（desktop-manual-page）
export { ManualPage, type ManualPageProps } from "./components/ManualPage";

// 專案設定：六頁、分類欄與文字編輯器。讀寫由各個 app 以 ProjectSettingsProvider 提供。
export { ProjectSettingsView, type ProjectSettingsViewProps } from "./project-settings/ProjectSettingsView";
export { ProjectSettingsColumn } from "./project-settings/ProjectSettingsColumn";
export {
  PROJECT_SETTINGS_CATEGORIES,
  projectSettingsTrail,
  type ProjectSettingsCategory,
  type ProjectSettingsSection,
} from "./project-settings/categories";
export { CodeEditor, type CodeEditorProps } from "./project-settings/CodeEditor";
export { BUILTIN_TOOLS, type BuiltinTool } from "./project-settings/builtinTools";
export type {
  ProjectSettingsProvider,
  SchemaEntry,
  SettingsSnapshot,
  SubagentModelConfig,
  WorkflowFields,
} from "./project-settings/types";
