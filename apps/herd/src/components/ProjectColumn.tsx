import { useEffect, useRef, type Ref } from "react";
import { FolderPlus, Settings } from "lucide-react";
import { cn, MenuShortcut, NavItem, ProjectTile, useI18n } from "@speclink/ui";

import type { AgentActions } from "../agents";
import type { Board } from "../board";
import type { CoreUpdateHandle } from "../coreUpdate";
import { DROP_OUTLINE, dropZone } from "../dropZone";
import type { Branch, Project, Row } from "../herdState";
import type { useSettingsProjects } from "../projectSettings";
import { useRemoveProject } from "../removeProject";
import { useIgnoreSecondPress } from "../secondPress";
import { shortcutText } from "../shortcuts";
import { treeOf } from "../terminalTree";
import { ColumnFrame } from "./ColumnFrame";
import { CoreUpdateNotice } from "./CoreUpdateNotice";
import { NewAgentButton } from "./NewAgentButton";
import { ProjectMenu } from "./ProjectMenu";
import { CollapsedRow, rowId, TerminalRow } from "./TerminalRow";

export interface ProjectColumnProps {
  /** 設定打開時藏起來；留著它，捲動的位置與移出清單後的「放回來」才會在。 */
  hidden: boolean;
  projects: Project[];
  /** 各專案最近讀到的看板，以路徑為鍵；沒有 agent 標記變更或討論的專案不會讀。 */
  boards: Record<string, Board | undefined>;
  connected: boolean;
  /** 還沒讀完各專案的檔案，不知道裡面有沒有 agent。 */
  reading: boolean;
  /** 主區正在看的終端機編號。 */
  selected: string | null;
  /** 把底下收起來的終端機編號。 */
  collapsed: ReadonlySet<string>;
  /** 收起或展開這個終端機開的那些。 */
  onToggle: (address: string) => void;
  /** 主區正在顯示哪個專案的專案頁。 */
  page: string | null;
  /** 主區正在看的東西屬於哪個專案。 */
  viewing: string | null;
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
  settingsRef: Ref<HTMLButtonElement>;
  onSearch: () => void;
  actions: AgentActions;
}

/** 主資料夾目前的分支，與還沒推送的提交數。 */
function BranchLabel({ branch: { name, ahead } }: { branch: Branch }) {
  const { t } = useI18n();
  const unpushed = t("column.unpushed").replace("{n}", String(ahead));
  return (
    <span className="ml-auto flex min-w-0 items-center gap-1 text-[11px] font-normal text-muted-foreground">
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

/**
 * 選到的終端機自己換了專案時，捲到看得見它；已經看得見時不動。使用者選了別的不捲：那一列就在他們眼前。
 * 左欄暫時沒有選取時（設定頁開著、它的專案不在清單上）先記著，再選回同一個時才比。
 */
function useFollowSelected(projects: Project[], selected: string | null) {
  const home = projects.find(({ rows }) => rows.some(({ address }) => address === selected))?.path;
  const last = useRef({ selected, home });
  useEffect(() => {
    if (!selected) return;
    const before = last.current;
    last.current = { selected, home };
    if (before.selected !== selected || before.home === home) return;
    document.getElementById(rowId(selected))?.scrollIntoView({ block: "nearest" });
  }, [selected, home]);
}

/** 左欄：依專案列出 agent 與終端機。 */
export function ProjectColumn(props: ProjectColumnProps) {
  const { hidden, projects, boards, connected, reading, selected, page, viewing, dropping, coreUpdate, settingsRef } = props;
  const { collapsed, onToggle, onSelect, onOpenProject, settingsProjects, onProjectSettings, onAdd, onSettings, onSearch, actions } = props;
  const { t } = useI18n();
  const remove = useRemoveProject();
  useFollowSelected(projects, selected);
  // 在設定的返回連按兩下時，第二下會落在第一個專案上。
  const ignoreSecondPress = useIgnoreSecondPress(hidden);
  return (
    <ColumnFrame
      {...dropZone("projects")}
      hidden={hidden}
      inert={hidden}
      aria-label={t("column.label")}
      onSearch={onSearch}
      className={cn(dropping && DROP_OUTLINE)}
    >
      <div {...ignoreSecondPress} className="flex min-h-0 flex-1 flex-col gap-[13px] overflow-y-auto px-2 pb-2.5 pt-0.5">
        {projects.map((project) => (
          <section key={project.path} aria-label={project.name} className="flex flex-col gap-px">
            <NavItem
              variant="group"
              icon={<ProjectTile name={project.name} active={project.path === viewing} />}
              label={project.name}
              title={project.path}
              badge={
                (project.missing || project.branch) && (
                  <>
                    {" "}
                    {project.missing && (
                      <span className="shrink-0 text-xs font-normal text-destructive">{t("column.missing")}</span>
                    )}
                    {project.branch && <BranchLabel branch={project.branch} />}
                  </>
                )
              }
              active={project.path === page}
              onClick={() => onOpenProject(project)}
              action={
                <>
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
            />
            {treeOf(project.rows, collapsed).map((item) =>
              item.kind === "collapsed" ? (
                <CollapsedRow key={`${item.opener} collapsed`} item={item} onExpand={() => onToggle(item.opener)} />
              ) : (
                <TerminalRow
                  key={item.row.address}
                  item={item}
                  board={boards[project.path]}
                  selected={selected}
                  onSelect={() => onSelect(project, item.row)}
                  onToggle={() => onToggle(item.row.address)}
                  onClosed={(reopens) => actions.closed(project.path, [item.row], reopens)}
                />
              ),
            )}
            {connected && project.rows.length === 0 && (
              <p className="pl-10 text-xs leading-7 text-muted-foreground">{t(reading ? "column.reading" : "column.noAgents")}</p>
            )}
          </section>
        ))}
      </div>
      <div className="flex flex-col gap-0.5 border-t border-border p-2">
        <NavItem icon={<FolderPlus />} label={t("add.title")} onClick={onAdd} />
        <NavItem
          icon={<Settings />}
          label={t("settings.title")}
          badge={
            shortcutText("settings") && (
              <MenuShortcut plain aria-hidden="true">
                {shortcutText("settings")}
              </MenuShortcut>
            )
          }
          asChild
        >
          <button ref={settingsRef} type="button" onClick={onSettings} />
        </NavItem>
        <CoreUpdateNotice update={coreUpdate} />
      </div>
    </ColumnFrame>
  );
}
