import { useEffect, useRef, type KeyboardEvent, type ReactNode } from "react";
import { cn } from "@speclink/ui";

import { isComposing } from "../terminal/keys";
import { OptionGroup, OptionName, OptionRow, useActiveOption } from "./OptionList";

export interface SkillItem {
  id: string;
  name: string;
  /** 說明；停在上面時顯示，用聽的時候接在名稱後面。 */
  about: string;
  /** 名稱右邊的，例如能搭配幾個。 */
  end?: ReactNode;
}

export interface SkillGroup {
  label: string;
  /** 標題前的色點。 */
  tone?: string;
  /** 沒有選到這一組時只列這一行；選到時展開。 */
  collapsed?: string;
  items: SkillItem[];
}

interface SkillListProps {
  label: string;
  groups: SkillGroup[];
  /** 選中的那一項的 `id`。 */
  value: string | null;
  onPick: (id: string) => void;
  /** 一出現就取得焦點。 */
  autoFocus?: boolean;
  /** 清單上方的搜尋；在裡面也能用上下鍵移動。 */
  children?: ReactNode;
}

const ROW = "flex h-[27px] items-center py-0 text-[12.5px]";

/** 分組的技能清單，一行一項。方向鍵移動就是選中，Enter 由跳窗處理。 */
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

  return (
    <div className="flex min-h-0 flex-1 flex-col" onKeyDown={onKeyDown}>
      {children && <div className="flex flex-col gap-2 px-2 pt-2">{children}</div>}
      {items.length > 0 && (
        <div
          ref={box}
          role="listbox"
          aria-label={label}
          aria-activedescendant={activeId}
          tabIndex={0}
          className={cn(
            "group/list min-h-0 flex-1 overflow-y-auto px-2 pb-2.5 pt-1 focus-visible:outline-none",
            // 焦點標在選到的那一項上；還沒有選時標在整個清單。
            at < 0 && "focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring/30",
          )}
        >
          {groups.map((group) => (
            <OptionGroup key={group.label} label={group.label} tone={group.tone}>
              {group.collapsed && !group.items.some(({ id }) => id === value) ? (
                <OptionRow isActive={false} onClick={() => onPick(group.items[0].id)} className={cn(ROW, "text-muted-foreground")}>
                  {group.collapsed}
                </OptionRow>
              ) : (
                group.items.map((item) => {
                  const isActive = item.id === value;
                  return (
                    <OptionRow
                      key={item.id}
                      id={optionId(items.indexOf(item))}
                      aria-label={item.name}
                      title={item.about}
                      isActive={isActive}
                      onClick={() => onPick(item.id)}
                      className={cn(ROW, "justify-between gap-2", isActive && "ring-inset ring-primary/40 group-focus-visible/list:ring-1")}
                    >
                      <OptionName isActive={isActive} className="font-mono">
                        {item.name}
                      </OptionName>
                      {item.end}
                    </OptionRow>
                  );
                })
              )}
            </OptionGroup>
          ))}
        </div>
      )}
    </div>
  );
}
