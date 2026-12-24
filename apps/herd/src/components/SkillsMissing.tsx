import { useCallback } from "react";
import { Button, CommandChip, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import type { AgentId } from "../herdState";
import { UNTIL_CLOSED } from "../showError";

const ID = "skills-missing";

/** `project` 是專案的名稱。 */
export const missingText = (project: string, agent: AgentId, t: (key: string) => string) =>
  t("skills.missing").replace("{project}", project).replace("{agent}", t(`agent.${agent}`));

/** 怎麼安裝這種 agent 的 Speclink 技能。`onTools` 打開專案的「AI 工具」。 */
export function InstallSkills({ agent, onTools }: { agent: AgentId; onTools: () => void }) {
  const { t } = useI18n();
  return (
    <span className="flex flex-col items-start gap-1.5">
      <Button type="button" variant="outline" size="sm" onClick={onTools}>
        {t("skills.toTools")}
      </Button>
      <span>{t("skills.install").replace("{agent}", agent)}</span>
      <CommandChip command="speclink update" />
    </span>
  );
}

/** 說明專案裡沒有這種 agent 的 Speclink 技能，以及怎麼裝。`project` 是專案的名稱，`onTools` 打開它的「AI 工具」。 */
export function useShowSkillsMissing() {
  const { t } = useI18n();
  return useCallback(
    (project: string, agent: AgentId, onTools: () => void) =>
      void toast.error(missingText(project, agent, t), {
        id: ID,
        // 使用者要照著改檔案、複製指令。
        ...UNTIL_CLOSED,
        description: (
          <InstallSkills
            agent={agent}
            onTools={() => {
              toast.dismiss(ID);
              onTools();
            }}
          />
        ),
      }),
    [t],
  );
}
