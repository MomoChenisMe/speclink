import { useEffect, useRef, type KeyboardEvent, type ReactNode } from "react";

import { isComposing } from "../terminal/keys";
import { OptionGroup, OptionName, OptionRow, useActiveOption } from "./OptionList";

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
  const box = useRef<HTMLDivElement>(null);
  const items = groups.flatMap((group) => group.items);
  const at = items.findIndex((item) => item.id === value);
  const { optionId, activeId } = useActiveOption(at);

  useEffect(() => {
    if (autoFocus) box.current?.focus();
    // 只有剛出現的時候。
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const onKeyDown = (event: KeyboardEvent) => {
    if (isComposing(event.nativeEvent) || items.length === 0) return;
    const inList = event.target === box.current;
    if (event.key === "Enter" && inList) {
      event.preventDefault();
      // 打開跳窗的那一下可能還按著。
      if (!event.repeat) box.current!.closest("form")?.requestSubmit();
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
          aria-activedescendant={activeId}
          tabIndex={0}
          className="min-h-0 flex-1 overflow-y-auto rounded-lg focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/30"
        >
          {groups.map((group) => (
            <OptionGroup key={group.label} label={group.label}>
              {group.items.map((item) => {
                const isActive = item.id === value;
                return (
                  <OptionRow key={item.id} id={optionId(index++)} isActive={isActive} onClick={() => onPick(item.id)} className="flex flex-col">
                    <span className="flex items-center gap-1.5">
                      <OptionName isActive={isActive}>{item.name}</OptionName> {item.badge}
                    </span>
                    <span title={item.about} className="truncate text-xs text-muted-foreground">
                      {item.about}
                    </span>
                  </OptionRow>
                );
              })}
            </OptionGroup>
          ))}
        </div>
      )}
    </div>
  );
}
