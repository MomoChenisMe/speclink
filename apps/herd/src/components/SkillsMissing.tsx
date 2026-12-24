import { useCallback } from "react";
import { CommandChip, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import type { AgentId } from "../herdState";

/** 說明專案裡沒有這種 agent 的 Speclink 技能，以及怎麼裝。`project` 是專案的名稱。 */
export function useShowSkillsMissing() {
  const { t } = useI18n();
  return useCallback(
    (project: string, agent: AgentId) =>
      void toast.error(t("skills.missing").replace("{project}", project).replace("{agent}", t(`agent.${agent}`)), {
        id: "skills-missing",
        // 使用者要照著改檔案、複製指令，所以不會自己消失；對話框開著時先藏起來，免得蓋住對話框的按鈕。
        duration: Infinity,
        className: "[body:has([role=alertdialog])_&]:invisible",
        description: (
          <span className="flex flex-col items-start gap-1.5">
            <span>{t("skills.install").replace("{agent}", agent)}</span>
            <CommandChip command="speclink update" />
          </span>
        ),
      }),
    [t],
  );
}
