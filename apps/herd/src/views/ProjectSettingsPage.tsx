import { useCallback, useEffect, useState } from "react";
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

import type { AgentActions } from "../agents";
import type { AgentId } from "../herdState";
import { readProjectSettings, settingsOf } from "../projectSettings";

export interface ProjectSettingsPageProps {
  /** 專案的路徑。 */
  project: string;
  connected: boolean;
  actions: AgentActions;
  /** 有沒儲存的修改。 */
  unsaved: boolean;
  onUnsaved: (unsaved: boolean) => void;
}

/** 專案設定：左側是六頁的清單，右側一次顯示一頁。換頁時沒儲存的修改都留著。 */
export function ProjectSettingsPage({ project, unsaved, onUnsaved, ...agent }: ProjectSettingsPageProps) {
  const { t } = useI18n();
  const [section, setSection] = useState<ProjectSettingsSection>("context");
  const [broken, setBroken] = useState({ config: false, speclink: false });
  const [settings, setSettings] = useState<ProjectSettingsProvider | null>(null);
  const [skilled, setSkilled] = useState<AgentId[]>([]);
  const [problem, setProblem] = useState<string | null>(null);

  const load = useCallback(
    () =>
      void readProjectSettings(project).then(
        (first) => {
          setProblem(null);
          setSettings(settingsOf(project, first, ({ configAgents }) => setSkilled(configAgents), t));
        },
        (reason) => setProblem(String(reason)),
      ),
    [project, t],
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
        onSelect={setSection}
      />
      <div className="min-w-0 flex-1 overflow-y-auto">
        <ProjectSettingsView
          settings={settings}
          section={section}
          onParseErrors={setBroken}
          onDirtyChange={onUnsaved}
          contextAction={
            <AskAgent project={project} skilled={skilled} unsaved={unsaved} onTools={() => setSection("speclink")} {...agent} />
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
  const { list, starting, start } = actions;
  if (!list) return null;
  const capable = list.agents.filter(({ skills }) => skills);
  const pick = (some: typeof capable) => some.find(({ id }) => id === list.default) ?? some.find(({ installed }) => installed);
  const agent = pick(capable.filter(({ id, installed }) => installed && skilled.includes(id)));
  const lacking = pick(capable) ?? capable[0];
  const why = unsaved
    ? t("projectSettings.saveFirst")
    : !agent && t("projectSettings.noSkill").replace("{name}", t(`agent.${lacking.id}`));
  return (
    <div className="flex flex-wrap items-center justify-end gap-2">
      {why && (
        <span id="ask-agent-why" className="text-xs text-muted-foreground">
          {why}
        </span>
      )}
      {!agent && !unsaved && (
        <Button type="button" variant="outline" size="sm" className="text-sm font-normal" onClick={onTools}>
          {t("projectSettings.installSkill")}
        </Button>
      )}
      <Button
        type="button"
        variant="outline"
        size="sm"
        className="text-sm font-normal"
        disabled={!agent || unsaved || !connected || starting !== null}
        aria-busy={starting === project}
        aria-describedby={why ? "ask-agent-why" : undefined}
        onClick={() =>
          agent && start(project, { agent: agent.id, prompt: `${agent.skills}config ${t("projectSettings.askPrompt")}` })
        }
      >
        {t("projectSettings.ask")}
      </Button>
    </div>
  );
}
