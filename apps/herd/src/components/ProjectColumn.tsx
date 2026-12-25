import { Plus, Search, Settings } from "lucide-react";
import { cn, detectPlatform, MenuShortcut, NavItem, ProjectTile, SectionHeader, useI18n } from "@speclink/ui";

import logo from "../../src-tauri/icons/source.svg";
import type { AgentActions } from "../agents";
import type { CoreUpdateHandle } from "../coreUpdate";
import { DROP_OUTLINE, dropZone } from "../dropZone";
import type { Branch, Project, Row } from "../herdState";
import type { useSettingsProjects } from "../projectSettings";
import { useRemoveProject } from "../removeProject";
import { shortcutText } from "../shortcuts";
import { CoreUpdateNotice } from "./CoreUpdateNotice";
import { NewAgentButton } from "./NewAgentButton";
import { ProjectMenu } from "./ProjectMenu";
import { TerminalRow } from "./TerminalRow";

export interface ProjectColumnProps {
  projects: Project[];
  connected: boolean;
  /** 還沒讀完各專案的檔案，不知道裡面有沒有 agent。 */
  reading: boolean;
  /** 主區正在看的終端機編號。 */
  selected: string | null;
  /** 主區正在顯示哪個專案的專案頁。 */
  page: string | null;
  /** 主區正在顯示設定頁。 */
  inSettings: boolean;
  /** 正拖著東西經過左欄。 */
  dropping: boolean;
  coreUpdate: CoreUpdateHandle;
  onSelect: (project: Project, row: Row) => void;
  onOpenProject: (project: Project) => void;
  /** 哪些專案可以打開專案設定。 */
  settingsProjects: ReturnType<typeof useSettingsProjects>;
  onProjectSettings: (project: Project) => void;
  onAdd: () => void;
  onSettings: () => void;
  onSearch: () => void;
  actions: AgentActions;
}

/** 主資料夾目前的分支，與還沒推送的提交數。 */
function BranchLabel({ branch: { name, ahead } }: { branch: Branch }) {
  const { t } = useI18n();
  const unpushed = t("column.unpushed").replace("{n}", String(ahead));
  return (
    <span className="mr-1 flex items-center gap-1 font-normal">
      <span title={name} className="max-w-28 truncate">
        {name}
      </span>{" "}
      {!!ahead && (
        <span role="img" aria-label={unpushed} title={unpushed} className="shrink-0">
          ↑{ahead}
        </span>
      )}
    </span>
  );
}

/** 左欄：依專案列出 agent 與終端機。 */
export function ProjectColumn(props: ProjectColumnProps) {
  const { projects, connected, reading, selected, page, inSettings, dropping, coreUpdate } = props;
  const { onSelect, onOpenProject, settingsProjects, onProjectSettings, onAdd, onSettings, onSearch, actions } = props;
  const { t } = useI18n();
  const isMac = detectPlatform() === "macos";
  const remove = useRemoveProject();
  return (
    <aside
      {...dropZone("projects")}
      aria-label={t("column.label")}
      className={cn("relative flex w-[280px] shrink-0 flex-col border-r border-border bg-sidebar", dropping && DROP_OUTLINE)}
    >
      {/* macOS 的視窗按鈕疊在這一條的左端；整條可以拖曳視窗。 */}
      <div
        data-tauri-drag-region="deep"
        className={cn("flex h-12 shrink-0 select-none items-center gap-2 pr-3", isMac ? "pl-[86px]" : "pl-4")}
      >
        <img src={logo} alt="" className="h-5 w-5" />
        <span className="text-sm font-medium">Speclink Herd</span>
      </div>
      {/* 用滑鼠按時不拿走焦點：關閉搜尋之後，還給原本在打字的地方。 */}
      <div className="px-2 pt-2" onMouseDown={(event) => event.preventDefault()}>
        <NavItem
          icon={<Search />}
          label={t("search.title")}
          badge={shortcutText("search") && <MenuShortcut aria-hidden="true">{shortcutText("search")}</MenuShortcut>}
          onClick={onSearch}
        />
      </div>
      <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-2">
        {projects.map((project) => (
          <section key={project.path} aria-label={project.name} className="flex flex-col gap-0.5">
            <SectionHeader
              icon={<ProjectTile name={project.name} />}
              label={project.name}
              title={project.path}
              onClick={() => onOpenProject(project)}
              active={project.path === page}
              note={
                project.missing && (
                  <span className="shrink-0 font-normal text-destructive">{t("column.missing")}</span>
                )
              }
              action={
                <>
                  {project.branch && <BranchLabel branch={project.branch} />}
                  <NewAgentButton project={project} connected={connected} actions={actions} />
                  <ProjectMenu
                    project={project}
                    connected={connected}
                    actions={actions}
                    onOpen={() => settingsProjects.check(project.path)}
                    onSettings={settingsProjects.has(project.path) ? () => onProjectSettings(project) : undefined}
                    onRemove={() => remove(project)}
                  />
                </>
              }
              className="h-7 gap-2 pl-2.5 pr-1"
            />
            {project.rows.map((row) => (
              <TerminalRow
                key={row.address}
                row={row}
                selected={selected}
                onSelect={() => onSelect(project, row)}
                onClosed={(reopens) => actions.closed(project.path, [row], reopens)}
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
        <CoreUpdateNotice update={coreUpdate} />
      </div>
    </aside>
  );
}
