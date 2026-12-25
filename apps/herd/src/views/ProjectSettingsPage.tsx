import { useCallback, useEffect, useId, useRef, useState } from "react";
import { FileWarning } from "lucide-react";
import {
  Button,
  EmptyState,
  ProjectSettingsColumn,
  ProjectSettingsView,
  Tabs,
  useI18n,
  type ProjectSettingsSection,
} from "@speclink/ui";

import { pickAgent, type AgentActions } from "../agents";
import { useBoard } from "../board";
import { ProjectBar, type ProjectBarProps } from "../components/ProjectBar";
import { PageTriggers, type ProjectPage } from "../components/ProjectTabs";
import { missingText } from "../components/SkillsMissing";
import { StepNote } from "../components/StepButton";
import type { AgentId, Project, Row } from "../herdState";
import { withSkills } from "../panelRules";
import { readProjectSettings, settingsOf, type FollowedSettings } from "../projectSettings";
import { AgentsTrigger, OpenAgent } from "./ProjectView";

export interface ProjectSettingsPageProps extends Pick<ProjectBarProps, "onSkills"> {
  project: Pick<Project, "path" | "name">;
  /** 它還在專案清單上。 */
  isListed: boolean;
  /** 設定檔讀不懂，沒有四頁時，是專案頁的「Agent」要顯示的；其他時候沒有。 */
  agents?: { rows: Row[]; reading: boolean };
  /** 離開並打開專案頁；`page` 是四頁中的哪一頁，沒有四頁時不給。 */
  onLeave: (page?: ProjectPage) => void;
  /** 六頁中目前的那一頁。 */
  section: ProjectSettingsSection;
  onSection: (section: ProjectSettingsSection) => void;
  connected: boolean;
  actions: AgentActions;
  /** 有沒儲存的修改。 */
  unsaved: boolean;
  onUnsaved: (unsaved: boolean) => void;
  /** 每次讀到設定檔時呼叫：它可能剛被修好，`agents` 要跟著換。 */
  onRead: (path: string) => void;
}

/** 專案設定：上方仍是專案頁的那一列，左側是六頁的清單，右側一次顯示一頁。換頁時沒儲存的修改都留著。 */
export function ProjectSettingsPage(props: ProjectSettingsPageProps) {
  const { project, isListed, agents, onLeave, onSkills, section, onSection, unsaved, onUnsaved, onRead, ...agent } = props;
  const { t } = useI18n();
  const [broken, setBroken] = useState({ config: false, speclink: false });
  const [settings, setSettings] = useState<FollowedSettings | null>(null);
  const [skilled, setSkilled] = useState<AgentId[]>([]);
  const [problem, setProblem] = useState<string | null>(null);

  const { path } = project;
  // 上方那一列要寫已封存幾個。
  const { data, refresh } = useBoard(path, 0);
  const load = useCallback(
    () =>
      void readProjectSettings(path).then(
        (first) => {
          setProblem(null);
          const show = ({ configAgents }: typeof first) => {
            setSkilled(configAgents);
            onRead(path);
          };
          setSettings(settingsOf(path, first, show, t));
        },
        (reason) => setProblem(String(reason)),
      ),
    [path, onRead, t],
  );
  useEffect(load, [load]);
  const latest = useRef(settings);
  latest.current = settings;
  // 移出清單的期間後端不看它的檔案，放回來之後要重新監看。
  useEffect(() => {
    if (!isListed || !latest.current) return;
    latest.current.followAgain();
    void refresh();
  }, [isListed, refresh]);

  const content = () => {
    if (problem) {
      return (
        <EmptyState
          icon={FileWarning}
          title={t("projectSettings.unreadable")}
          description={t(problem)}
          action={
            <Button type="button" onClick={load}>
              {t("projectSettings.retry")}
            </Button>
          }
          className="h-full"
        />
      );
    }
    if (!settings) return <p className="p-4 text-muted-foreground">{t("column.reading")}</p>;
    return (
      <div className="flex min-h-0 flex-1">
        <div className="shrink-0 overflow-y-auto border-r border-border bg-sidebar">
          <ProjectSettingsColumn
            section={section}
            remote={false}
            configParseError={broken.config}
            speclinkParseError={broken.speclink}
            onSelect={onSection}
          />
        </div>
        <div className="min-w-0 flex-1 overflow-y-auto">
          <ProjectSettingsView
            settings={settings}
            section={section}
            onParseErrors={setBroken}
            onDirtyChange={onUnsaved}
            contextAction={
              <AskAgent project={project} skilled={skilled} unsaved={unsaved} onTools={() => onSection("speclink")} {...agent} />
            }
          />
        </div>
      </div>
    );
  };
  return (
    // 四頁都沒有選取。用鍵盤移到頁籤時不能就離開，要按下去才是。
    <Tabs
      value=""
      activationMode="manual"
      onValueChange={(page) => onLeave(agents ? undefined : (page as ProjectPage))}
      className="flex min-h-0 flex-1 flex-col"
    >
      <ProjectBar
        onSkills={onSkills}
        inSettings
        action={agents && <OpenAgent project={path} actions={agent.actions} size="sm" disabled={!agent.connected} />}
      >
        {agents ? <AgentsTrigger {...agents} /> : <PageTriggers archived={data?.archivedChanges.length} />}
      </ProjectBar>
      {content()}
    </Tabs>
  );
}

interface AskAgentProps extends Pick<ProjectSettingsPageProps, "project" | "connected" | "actions" | "unsaved"> {
  /** 在這個專案裡有「更新設定」技能的 agent。 */
  skilled: AgentId[];
  /** 到可以安裝技能的那一頁。 */
  onTools: () => void;
}

/** 開一個新的 agent 更新專案說明；不能按的時候在旁邊說明原因。 */
function AskAgent({ project, connected, actions, unsaved, skilled, onTools }: AskAgentProps) {
  const { t } = useI18n();
  const id = useId();
  const { list, starting, start } = actions;
  if (!list) return null;
  const usable = withSkills(list);
  const agent = pickAgent(usable.filter((one) => skilled.includes(one.id)), list.default);
  /** 要先替它安裝技能的那一種。 */
  const lacking = agent ? undefined : pickAgent(usable, list.default);
  const reason = () => {
    if (unsaved) return t("projectSettings.saveFirst");
    if (lacking) return missingText(project.name, lacking.id, t);
    return agent ? null : t("projectSettings.noAgent");
  };
  const why = reason();
  return (
    <div className="flex flex-wrap items-center justify-end gap-2 text-xs">
      {why && <StepNote id={id}>{why}</StepNote>}
      {lacking && !unsaved && (
        <Button type="button" variant="outline" size="sm" className="text-sm font-normal" onClick={onTools}>
          {t("skills.toTools")}
        </Button>
      )}
      <Button
        type="button"
        variant="outline"
        size="sm"
        className="text-sm font-normal"
        disabled={!agent || unsaved || !connected || starting !== null}
        aria-busy={starting === project.path}
        aria-describedby={why ? id : undefined}
        onClick={() =>
          agent &&
          start(project.path, { agent: agent.id, prompt: `${agent.skills}config ${t("projectSettings.askPrompt")}` })
        }
      >
        {t("projectSettings.ask")}
      </Button>
    </div>
  );
}
