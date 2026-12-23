import { Folder, MoreHorizontal, Plus } from "lucide-react";
import {
  Button,
  cn,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
  NavItem,
  REVEAL_ON_GROUP_HOVER,
  useI18n,
} from "@speclink/ui";

import logo from "../../src-tauri/icons/source.svg";
import { herd, type Project } from "../herdState";
import { TerminalRow } from "./TerminalRow";

export interface ProjectColumnProps {
  projects: Project[];
  connected: boolean;
  /** 選到的終端機編號。 */
  selected: string | null;
  onSelect: (project: Project, address: string) => void;
  onAdd: () => void;
  /** 打開資料夾或移出清單，失敗時由上層說明原因。 */
  onAction: (action: Promise<void>) => void;
}

/** 左欄：依專案列出 agent 與終端機。 */
export function ProjectColumn({ projects, connected, selected, onSelect, onAdd, onAction }: ProjectColumnProps) {
  const { t } = useI18n();
  const isMac = /Mac/.test(navigator.userAgent);
  return (
    <aside aria-label={t("column.label")} className="flex w-[280px] shrink-0 flex-col border-r border-border bg-sidebar">
      {/* macOS 的視窗按鈕疊在這一條的左端；整條可以拖曳視窗。 */}
      <div
        data-tauri-drag-region="deep"
        className={cn("flex h-12 shrink-0 select-none items-center gap-2 pr-3", isMac ? "pl-[86px]" : "pl-4")}
      >
        <img src={logo} alt="" className="h-5 w-5" />
        <span className="text-sm font-medium">Speclink Herd</span>
      </div>
      <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-2">
        {projects.map((project) => (
          <section key={project.path} aria-label={project.name} className="group flex flex-col gap-0.5">
            <div className="flex h-7 items-center gap-2 pl-2.5 pr-1 text-xs text-muted-foreground">
              <Folder aria-hidden="true" className="h-3.5 w-3.5 shrink-0" />
              <span title={project.path} className="truncate font-semibold">
                {project.name}
              </span>
              {project.missing && <span className="shrink-0 text-destructive">{t("column.missing")}</span>}
              <DropdownMenu>
                <DropdownMenuTrigger asChild>
                  <Button
                    type="button"
                    variant="subtle"
                    size="icon-xs"
                    aria-label={t("column.menu").replace("{name}", project.name)}
                    className={cn("ml-auto shrink-0 data-[state=open]:opacity-100", REVEAL_ON_GROUP_HOVER)}
                  >
                    <MoreHorizontal className="h-4 w-4" />
                  </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end">
                  <DropdownMenuItem disabled={project.missing} onSelect={() => onAction(herd.openFolder(project.path))}>
                    {t(isMac ? "column.revealInFinder" : "column.openFolder")}
                  </DropdownMenuItem>
                  <DropdownMenuItem onSelect={() => onAction(herd.removeProject(project.path))}>
                    {t("column.remove")}
                  </DropdownMenuItem>
                </DropdownMenuContent>
              </DropdownMenu>
            </div>
            {project.rows.map((row) => (
              <TerminalRow
                key={row.address}
                row={row}
                active={row.address === selected}
                onSelect={() => onSelect(project, row.address)}
              />
            ))}
            {connected && project.rows.length === 0 && (
              <p className="pl-[34px] text-xs leading-7 text-muted-foreground">{t("column.noAgents")}</p>
            )}
          </section>
        ))}
      </div>
      <div className="p-2 pb-3">
        <NavItem icon={<Plus />} label={t("add.title")} onClick={onAdd} />
      </div>
    </aside>
  );
}
