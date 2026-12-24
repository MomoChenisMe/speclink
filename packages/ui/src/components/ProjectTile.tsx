/** 專案方塊裡的字：去頭尾空白後的第一個字（以 code point 計，不切斷代理對）轉大寫。 */
export function projectInitial(name: string): string {
  return Array.from(name.trim())[0]?.toUpperCase() ?? "";
}

/** 專案名稱前的字母方塊。只給眼睛看，旁邊要有專案名稱。 */
export function ProjectTile({ name }: { name: string }) {
  return (
    <span
      aria-hidden="true"
      className="flex h-5 w-5 shrink-0 items-center justify-center rounded-md bg-muted text-[11px] font-medium text-muted-foreground"
    >
      {projectInitial(name)}
    </span>
  );
}
