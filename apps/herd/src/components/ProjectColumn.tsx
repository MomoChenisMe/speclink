import { Folder, FolderOpen, MoreHorizontal, Plus, Settings, X } from "lucide-react";
import {
  Button,
  cn,
  detectPlatform,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
  NavItem,
  REVEAL_ON_GROUP_HOVER,
  SectionHeader,
  useI18n,
} from "@speclink/ui";

import logo from "../../src-tauri/icons/source.svg";
import { herd, type Project, type Row } from "../herdState";
import { TerminalRow } from "./TerminalRow";

export interface ProjectColumnProps {
  projects: Project[];
  connected: boolean;
  /** 還沒讀完各專案的檔案，不知道裡面有沒有 agent。 */
  reading: boolean;
  /** 選到的終端機編號。 */
  selected: string | null;
  /** 主區正在顯示設定頁。 */
  inSettings: boolean;
  onSelect: (project: Project, row: Row) => void;
  onAdd: () => void;
  onSettings: () => void;
  /** 打開資料夾或移出清單，失敗時由上層說明原因。 */
  onAction: (action: Promise<void>) => void;
}

/** 打開資料夾的動作，照作業系統的說法。 */
export function openFolderLabel(t: (key: string) => string): string {
  return t(detectPlatform() === "macos" ? "column.revealInFinder" : "column.openFolder");
}

/** 左欄：依專案列出 agent 與終端機。 */
export function ProjectColumn(props: ProjectColumnProps) {
  const { projects, connected, reading, selected, inSettings, onSelect, onAdd, onSettings, onAction } = props;
  const { t } = useI18n();
  const isMac = detectPlatform() === "macos";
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
            <SectionHeader
              icon={<Folder aria-hidden="true" className="h-3.5 w-3.5 shrink-0" />}
              label={project.name}
              title={project.path}
              note={
                project.missing && (
                  <span className="shrink-0 font-normal text-destructive">{t("column.missing")}</span>
                )
              }
              action={
                <DropdownMenu>
                  <DropdownMenuTrigger asChild>
                    <Button
                      type="button"
                      variant="subtle"
                      size="icon-xs"
                      aria-label={t("column.menu").replace("{name}", project.name)}
                      className={cn("data-[state=open]:opacity-100", REVEAL_ON_GROUP_HOVER)}
                    >
                      <MoreHorizontal className="h-4 w-4" />
                    </Button>
                  </DropdownMenuTrigger>
                  <DropdownMenuContent align="end">
                    <DropdownMenuItem
                      disabled={project.missing}
                      onSelect={() => onAction(herd.openFolder(project.path))}
                    >
                      <FolderOpen />
                      <span>{openFolderLabel(t)}</span>
                    </DropdownMenuItem>
                    <DropdownMenuItem
                      variant="destructive"
                      onSelect={() => onAction(herd.removeProject(project.path))}
                    >
                      <X />
                      <span>{t("column.remove")}</span>
                    </DropdownMenuItem>
                  </DropdownMenuContent>
                </DropdownMenu>
              }
              className="h-7 gap-2 pl-2.5 pr-1"
            />
            {project.rows.map((row) => (
              <TerminalRow
                key={row.address}
                row={row}
                active={row.address === selected}
                onSelect={() => onSelect(project, row)}
              />
            ))}
            {connected && project.rows.length === 0 && (
              <p className="pl-[34px] text-xs leading-7 text-muted-foreground">{t(reading ? "column.reading" : "column.noAgents")}</p>
            )}
          </section>
        ))}
      </div>
      <div className="p-2 pb-3">
        <NavItem icon={<Plus />} label={t("add.title")} onClick={onAdd} />
        <NavItem icon={<Settings />} label={t("settings.title")} active={inSettings} onClick={onSettings} />
      </div>
    </aside>
  );
}
