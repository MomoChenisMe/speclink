import { ProjectTile } from "@speclink/ui";

import type { Project } from "../herdState";

/** 專案設定上方的專案名稱與路徑。 */
export function ProjectHeader({ project: { name, path } }: { project: Pick<Project, "name" | "path"> }) {
  return (
    <>
      <ProjectTile name={name} />
      <h2 className="shrink-0 font-medium">{name}</h2>
      <span title={path} className="truncate text-xs text-muted-foreground">
        {path}
      </span>
    </>
  );
}
