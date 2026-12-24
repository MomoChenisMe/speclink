import type { ReactNode } from "react";
import { ProjectTile } from "@speclink/ui";

import type { Project } from "../herdState";

/** 主區上方的專案名稱與路徑；`children` 排在最右邊。 */
export function ProjectHeader({ project: { name, path }, children }: { project: Pick<Project, "name" | "path">; children?: ReactNode }) {
  return (
    <>
      <ProjectTile name={name} />
      <h2 className="shrink-0 font-medium">{name}</h2>
      <span title={path} className="truncate text-xs text-muted-foreground">
        {path}
      </span>
      {children && <span className="ml-auto flex shrink-0 items-center gap-2">{children}</span>}
    </>
  );
}
