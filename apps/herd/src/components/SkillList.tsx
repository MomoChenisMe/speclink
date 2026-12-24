import { useEffect, useId, useRef, type KeyboardEvent, type ReactNode } from "react";
import { cn } from "@speclink/ui";

/** 輸入法正在選字。Safari 在選完字之後才送出那個按鍵，那時只剩 229 認得出來。 */
export const isComposing = ({ isComposing, keyCode }: globalThis.KeyboardEvent) => isComposing || keyCode === 229;

export interface SkillItem {
  id: string;
  name: string;
  about: string;
  badge?: ReactNode;
}

interface SkillListProps {
  label: string;
  groups: { label: string; items: SkillItem[] }[];
  /** 選中的那一項的 `id`。 */
  value: string | null;
  onPick: (id: string) => void;
  /** 一出現就取得焦點。 */
  autoFocus?: boolean;
  /** 清單上方的搜尋；在裡面也能用上下鍵移動。 */
  children?: ReactNode;
}

/** 分組的技能清單。方向鍵移動就是選中，Enter 送出所在的表單。 */
export function SkillList({ label, groups, value, onPick, autoFocus, children }: SkillListProps) {
  const id = useId();
  const box = useRef<HTMLDivElement>(null);
  const items = groups.flatMap((group) => group.items);
  const at = items.findIndex((item) => item.id === value);
  const optionId = (index: number) => `${id}-${index}`;

  useEffect(() => {
    if (autoFocus) box.current?.focus();
    // 只有剛出現的時候。
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const active = at < 0 ? undefined : optionId(at);
  useEffect(() => {
    if (active) document.getElementById(active)?.scrollIntoView?.({ block: "nearest" });
  }, [active]);

  const onKeyDown = (event: KeyboardEvent) => {
    if (isComposing(event.nativeEvent) || items.length === 0) return;
    const inList = event.target === box.current;
    if (event.key === "Enter" && inList) {
      event.preventDefault();
      box.current!.closest("form")?.requestSubmit();
      return;
    }
    const last = items.length - 1;
    const next = {
      ArrowDown: Math.min(at + 1, last),
      ArrowUp: Math.max(at - 1, 0),
      ...(inList && { Home: 0, End: last }),
    }[event.key as "ArrowDown"];
    if (next === undefined) return;
    event.preventDefault();
    onPick(items[next].id);
  };

  let index = 0;
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-2" onKeyDown={onKeyDown}>
      {children}
      {items.length > 0 && (
        <div
          ref={box}
          role="listbox"
          aria-label={label}
          aria-activedescendant={active}
          tabIndex={0}
          className="min-h-0 flex-1 overflow-y-auto rounded-lg focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/30"
        >
          {groups.map((group) => (
            <div key={group.label} role="group" aria-label={group.label} className="pb-2">
              <div aria-hidden="true" className="px-2 py-1 text-xs font-semibold text-muted-foreground">
                {group.label}
              </div>
              {group.items.map((item) => {
                const isActive = item.id === value;
                return (
                  <div
                    key={item.id}
                    id={optionId(index++)}
                    role="option"
                    aria-selected={isActive}
                    onClick={() => onPick(item.id)}
                    className={cn("flex flex-col rounded-lg px-2 py-1", isActive ? "bg-primary/12" : "hover:bg-foreground/5")}
                  >
                    <span className="flex items-center gap-1.5">
                      <span className={cn("min-w-0 truncate", isActive && "font-medium text-primary")}>{item.name}</span>{" "}
                      {item.badge}
                    </span>
                    <span title={item.about} className="truncate text-xs text-muted-foreground">
                      {item.about}
                    </span>
                  </div>
                );
              })}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
