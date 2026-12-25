import { useState, type ReactNode } from "react";
import { Archive, BookOpen, FileText, GitBranch } from "lucide-react";
import { Tabs, TabsContent, TabsList, TabsTrigger, useI18n } from "@speclink/ui";

import type { ViewMode } from "../board";

/** 名稱、順序與圖示和 Speclink Desktop 的左欄相同。 */
const PAGES = [
  { id: "changes", icon: GitBranch },
  { id: "archived", icon: Archive },
  { id: "specs", icon: FileText },
  { id: "manual", icon: BookOpen },
] as const;

export type ProjectPage = (typeof PAGES)[number]["id"];

/** 整頁詳情會回到哪裡；接在介面字典的 `detail.backTo` 與 `detail.to` 後面。 */
export const homeOf = (page: ProjectPage, mode: ViewMode) =>
  page === "changes"
    ? { cards: "Board", roadmap: "Roadmap", checks: "Checks" }[mode]
    : { archived: "Archived", specs: "Specs", manual: "Manual" }[page];

export interface ProjectTabsProps {
  page: ProjectPage;
  onPage: (page: ProjectPage) => void;
  /** 上面蓋著整頁詳情。 */
  covered: boolean;
  /** 每一頁的內容。 */
  children: Record<ProjectPage, ReactNode>;
}

/** 專案主區的四頁。打開過的只藏起來，搜尋與捲動位置才會留著；沒打開過的不畫，也就不讀檔案。 */
export function ProjectTabs({ page, onPage, covered, children }: ProjectTabsProps) {
  const { t } = useI18n();
  const [opened, setOpened] = useState([page]);
  if (!opened.includes(page)) setOpened([...opened, page]);
  return (
    <Tabs
      value={page}
      onValueChange={(next) => onPage(next as ProjectPage)}
      hidden={covered}
      inert={covered}
      className="flex min-h-0 flex-1 flex-col"
    >
      <TabsList variant="strip" aria-label={t("page.label")} className="mb-3 shrink-0 pt-0">
        {PAGES.map(({ id, icon: Icon }) => (
          <TabsTrigger key={id} value={id}>
            <Icon aria-hidden="true" className="h-4 w-4" />
            {t(`page.${id}`)}
          </TabsTrigger>
        ))}
      </TabsList>
      {opened.map((id) => (
        <TabsContent key={id} value={id} forceMount hidden={id !== page} inert={id !== page} className="flex min-h-0 flex-1 flex-col">
          {children[id]}
        </TabsContent>
      ))}
    </Tabs>
  );
}
