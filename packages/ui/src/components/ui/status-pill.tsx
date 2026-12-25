import * as React from "react";

import { cn } from "../../lib/utils";
import { SEMANTIC_TONE } from "../../tone";

/** 狀態籤的語意色鍵：每個 tone 對應一個 theme token，neutral 走中性灰。 */
export type StatusPillTone =
  | "neutral"
  | "primary"
  | "progress"
  | "success"
  | "warning"
  | "destructive"
  | "stamp"
  | "improve"
  | "manual";

/** 以 i18n 鍵描述的狀態：狀態對照函式回傳它，呈現端以 t(key) 填進 StatusPill，或 StatusDot 與 StatusText。 */
export interface StatusPillLabel {
  key: string;
  tone: StatusPillTone;
  /** 還在進行：`StatusDot` 畫成轉圈圈。 */
  busy?: boolean;
}

/* tone → token class：狀態籤是 12% 淡底＋本色字，圓點是本色。色值只在 theme.css，這裡只對照 token。 */
const TONE_CLASS: Record<StatusPillTone, { tint: string; text: string; dot: string }> = {
  neutral: { tint: "bg-muted", text: "text-muted-foreground", dot: "bg-muted-foreground" },
  primary: { tint: "bg-primary/12", text: "text-primary", dot: "bg-primary" },
  progress: { tint: "bg-status-progress/12", text: SEMANTIC_TONE.inProgress, dot: "bg-status-progress" },
  success: { tint: "bg-status-success/12", text: SEMANTIC_TONE.success, dot: "bg-status-success" },
  warning: { tint: "bg-status-warning/12", text: SEMANTIC_TONE.warning, dot: "bg-status-warning" },
  destructive: { tint: "bg-destructive/12", text: SEMANTIC_TONE.danger, dot: "bg-destructive" },
  stamp: { tint: "bg-stamp/12", text: "text-stamp", dot: "bg-stamp" },
  improve: { tint: "bg-improve/12", text: "text-improve", dot: "bg-improve" },
  manual: { tint: "bg-status-manual/12", text: SEMANTIC_TONE.manual, dot: "bg-status-manual" },
};

export interface StatusPillProps extends React.HTMLAttributes<HTMLSpanElement> {
  tone: StatusPillTone;
  icon?: React.ReactNode;
}

/** 狀態籤（design D5）：圓角全圓、語意色淡底深字；詳情頁的章籤、討論狀態籤與
   衍生變更階段籤共用。`icon` 置於文字之前。轉發 ref 與其餘屬性，可直接當提示的
   trigger（asChild）。 */
export const StatusPill = React.forwardRef<HTMLSpanElement, StatusPillProps>(
  ({ tone, icon, children, className, ...props }, ref) => (
    <span
      ref={ref}
      className={cn(
        "inline-flex h-5 shrink-0 items-center gap-1 rounded-full px-2 text-[11px] font-medium whitespace-nowrap",
        TONE_CLASS[tone].tint,
        TONE_CLASS[tone].text,
        className,
      )}
      {...props}
    >
      {icon}
      {children}
    </span>
  ),
);
StatusPill.displayName = "StatusPill";

/** 狀態圓點：只給眼睛看，旁邊要有 `StatusText`，狀態不能只靠顏色表示。 */
export function StatusDot({
  tone,
  busy,
}: {
  tone: StatusPillTone;
  /** 還在進行：畫成同色的轉圈圈，占的位置和圓點相同。 */
  busy?: boolean;
}) {
  return (
    <span
      aria-hidden="true"
      className={
        busy
          ? cn(
              // 12px 的圓環，四邊各縮回 2px，旁邊的東西才不會移動。
              "-m-0.5 h-3 w-3 shrink-0 rounded-full border-2 border-current/25 border-t-current",
              "animate-spin motion-reduce:animate-none",
              TONE_CLASS[tone].text,
            )
          : cn("h-2 w-2 shrink-0 rounded-full", TONE_CLASS[tone].dot)
      }
    />
  );
}

export interface StatusTextProps extends React.HTMLAttributes<HTMLSpanElement> {
  tone: StatusPillTone;
  /** 只放版面，例如讓裡面的一段可以截短。 */
  className?: string;
}

/** 狀態文字：沒有底色，字級跟著所在的那一行；沒有另外給版面時不截短。 */
export function StatusText({ tone, className, ...props }: StatusTextProps) {
  return <span className={cn("shrink-0 whitespace-nowrap", TONE_CLASS[tone].text, className)} {...props} />;
}
