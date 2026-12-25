// 分組清單共用的樣子：分組的標題、選到的那一項怎麼標，以及把它捲進畫面。按鍵做什麼由各清單自己決定。
import { useEffect, useId, type ComponentProps, type ReactNode } from "react";
import { cn, SectionHeader } from "@speclink/ui";

/**
 * 清單的 `id`、每一項的 `id`，與選到的那一項的 `id`；`at` 是第幾項，沒有選時是 -1。
 * 選到的會捲進畫面；`content` 變了時，選到的還是同一項也再捲一次。
 */
export function useActiveOption(at: number, content?: string) {
  const id = useId();
  const optionId = (index: number) => `${id}-${index}`;
  const activeId = at < 0 ? undefined : optionId(at);
  useEffect(() => {
    if (activeId) document.getElementById(activeId)?.scrollIntoView?.({ block: "nearest" });
  }, [activeId, content]);
  return { id, optionId, activeId };
}

export function OptionGroup({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div role="group" aria-label={label} className="pb-2">
      <div aria-hidden="true">
        <SectionHeader label={label} className="px-2 py-1" />
      </div>
      {children}
    </div>
  );
}

export function OptionRow({ isActive, className, ...props }: ComponentProps<"div"> & { isActive: boolean }) {
  const tone = isActive ? "bg-primary/12" : "hover:bg-foreground/5";
  return <div role="option" aria-selected={isActive} className={cn("rounded-lg px-2 py-1", tone, className)} {...props} />;
}

export function OptionName({ isActive, className, ...props }: ComponentProps<"span"> & { isActive: boolean }) {
  return <span className={cn("truncate", isActive && "font-medium text-primary", className)} {...props} />;
}
