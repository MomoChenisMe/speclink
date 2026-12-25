import type { ReactNode } from "react";
import { GitBranch, MessageSquareText } from "lucide-react";
import {
  cn,
  DISCUSSION_TONE,
  REVIEW_ICON,
  REVIEW_LABEL_KEY,
  REVIEW_TONE,
  SEMANTIC_TONE,
  STAGE_GLYPH,
  STAGE_ICON,
  useI18n,
  VERIFY_ICON,
  VERIFY_LABEL_KEY,
  VERIFY_TONE,
  type Stage,
} from "@speclink/ui";

import type { RowProgress as Progress } from "../rowProgress";

/** 一個圖示：給螢幕閱讀器的名稱、圖形與它自己的顏色。 */
type Mark = [label: string, icon: ReactNode, tone: string];

/** 這份進度要畫的圖示，由左到右，與接在後面的數字和它的顏色。 */
function parts(progress: Progress, t: (key: string) => string): { marks: Mark[]; count: string | null; tone: string } {
  const stageMark = (stage: Stage): Mark => {
    const Glyph = STAGE_GLYPH[stage];
    return [t(`stage.${stage}`), <Glyph />, STAGE_ICON[stage]];
  };
  if (progress.kind === "proposing") return { marks: [stageMark("proposed")], count: null, tone: STAGE_ICON.proposed };
  if (progress.kind === "discussion") {
    const { rounds } = progress;
    const count = rounds > 0 ? t("common.rounds").replace("{n}", String(rounds)) : null;
    return { marks: [[t("discussion.heading"), <MessageSquareText />, DISCUSSION_TONE.icon]], count, tone: DISCUSSION_TONE.icon };
  }
  const { stage, change } = progress;
  const { reviewStatus: review = "none", verifyStatus: verify = "none", worktree, completedTasks, totalTasks } = change;
  const marks: Mark[] = [];
  // 提案中的燈泡不換：以前蓋過章、又重新寫提案的，章說的不是現在。
  if (stage !== "proposed") {
    if (review !== "none") marks.push([t(REVIEW_LABEL_KEY[review]), REVIEW_ICON[review], REVIEW_TONE[review]]);
    if (verify !== "none") marks.push([t(VERIFY_LABEL_KEY[verify]), VERIFY_ICON[verify], VERIFY_TONE[verify]]);
  }
  if (marks.length === 0) marks.push(stageMark(stage));
  if (worktree) marks.push([t("card.worktree"), <GitBranch />, SEMANTIC_TONE.inProgress]);
  return { marks, count: totalTasks > 0 ? `${completedTasks}/${totalTasks}` : null, tone: STAGE_ICON[stage] };
}

export interface RowProgressProps {
  progress: Progress;
  /** 不用各自的顏色，跟著所在的那一行。 */
  inherit: boolean;
}

/** 左欄第二行的圖示與進度。太窄時先截短數字，只有圖示時也占一行字的高度；滑鼠提示由所在的那一行負責。 */
export function RowProgress({ progress, inherit }: RowProgressProps) {
  const { t } = useI18n();
  const { marks, count, tone } = parts(progress, t);
  return (
    // 寫成 `span>svg`，才蓋得過 `NavItem` 給裡面每個圖示的大小。
    <span className="flex min-h-[1lh] min-w-0 items-center gap-1 overflow-hidden [&>span>svg]:h-3.5 [&>span>svg]:w-3.5">
      {marks.map(([label, icon, color]) => (
        <span key={label} role="img" aria-label={label} className={cn("shrink-0", !inherit && color)}>
          {icon}
        </span>
      ))}{" "}
      {count && <span className={cn("truncate tabular-nums", !inherit && tone)}>{count}</span>}
    </span>
  );
}
