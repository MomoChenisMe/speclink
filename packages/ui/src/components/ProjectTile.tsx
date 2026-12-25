import { cn } from "../lib/utils";

/** 專案方塊裡的字：去頭尾空白後的第一個字（以 code point 計，不切斷代理對）轉大寫。 */
export function projectInitial(name: string): string {
  return Array.from(name.trim())[0]?.toUpperCase() ?? "";
}

export interface ProjectTileProps {
  name: string;
  /** 正在看的專案。 */
  active?: boolean;
}

/** 專案名稱前的字母方塊。只給眼睛看，旁邊要有專案名稱。 */
export function ProjectTile({ name, active }: ProjectTileProps) {
  return (
    <span
      aria-hidden="true"
      className={cn(
        "flex h-[22px] w-[22px] shrink-0 items-center justify-center rounded-md border text-[11px] font-semibold",
        active ? "border-primary bg-primary text-primary-foreground" : "border-border bg-background text-foreground",
      )}
    >
      {projectInitial(name)}
    </span>
  );
}
