import { useCallback, useEffect, useId, useState } from "react";
import { FileWarning } from "lucide-react";
import {
  Button,
  EmptyState,
  ProjectSettingsColumn,
  ProjectSettingsView,
  useI18n,
  type ProjectSettingsProvider,
  type ProjectSettingsSection,
} from "@speclink/ui";

import { pickAgent, type AgentActions } from "../agents";
import { StepNote } from "../components/StepButton";
import type { AgentId, Project } from "../herdState";
import { readProjectSettings, settingsOf } from "../projectSettings";

export interface ProjectSettingsPageProps {
  project: Pick<Project, "path" | "name">;
  /** 六頁中目前的那一頁。 */
  section: ProjectSettingsSection;
  onSection: (section: ProjectSettingsSection) => void;
  connected: boolean;
  actions: AgentActions;
  /** 有沒儲存的修改。 */
  unsaved: boolean;
  onUnsaved: (unsaved: boolean) => void;
}

/** 專案設定：左側是六頁的清單，右側一次顯示一頁。換頁時沒儲存的修改都留著。 */
export function ProjectSettingsPage({ project, section, onSection, unsaved, onUnsaved, ...agent }: ProjectSettingsPageProps) {
  const { t } = useI18n();
  const [broken, setBroken] = useState({ config: false, speclink: false });
  const [settings, setSettings] = useState<ProjectSettingsProvider | null>(null);
  const [skilled, setSkilled] = useState<AgentId[]>([]);
  const [problem, setProblem] = useState<string | null>(null);

  const { path } = project;
  const load = useCallback(
    () =>
      void readProjectSettings(path).then(
        (first) => {
          setProblem(null);
          setSettings(settingsOf(path, first, ({ configAgents }) => setSkilled(configAgents), t));
        },
        (reason) => setProblem(String(reason)),
      ),
    [path, t],
  );
  useEffect(load, [load]);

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
  if (!settings) return <p className="px-4 text-muted-foreground">{t("column.reading")}</p>;
  return (
    <div className="flex min-h-0 flex-1">
      <ProjectSettingsColumn
        section={section}
        remote={false}
        configParseError={broken.config}
        speclinkParseError={broken.speclink}
        onSelect={onSection}
      />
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
  const usable = list.agents.filter(({ installed, hidden, skills }) => installed && !hidden && skills);
  const agent = pickAgent(usable.filter((one) => skilled.includes(one.id)), list.default);
  /** 要先替它安裝技能的那一種。 */
  const lacking = agent ? undefined : pickAgent(usable, list.default);
  const reason = () => {
    if (unsaved) return t("projectSettings.saveFirst");
    if (lacking) return t("skills.missing").replace("{project}", project.name).replace("{agent}", t(`agent.${lacking.id}`));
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
