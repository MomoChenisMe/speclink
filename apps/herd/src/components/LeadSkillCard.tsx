import { useState } from "react";
import { ConfirmDialog, SettingsCard, SettingsRow, useI18n } from "@speclink/ui";

import { reasonText } from "../guide";
import { LEAD_SKILL } from "../lead";
import { leadSkill, type LeadSkillHandle, type LeadSkillStatus } from "../leadSkill";
import { ItemStatus, useItemAction } from "./ItemStatus";
import { LeadSkillDialog } from "./LeadSkillDialog";
import { LeadSkillDiffDialog } from "./LeadSkillDiffDialog";

type Action = "add" | "compare" | "restore" | "replace" | "remove";

const LABEL: Record<Action, string> = {
  add: "leadSkill.add",
  compare: "guide.compare",
  restore: "guide.restore",
  replace: "guide.replace",
  remove: "guide.remove",
};

/** 每一種狀態可以做的；規格 herd-lead-agent「在設定管理統籌用的技能」的表。 */
function actionsOf({ state, canRestore }: LeadSkillStatus): Action[] {
  switch (state) {
    case "absent":
      return ["add"];
    case "current":
      return canRestore ? ["compare", "restore", "remove"] : ["remove"];
    case "outdated":
    case "changed":
      return ["compare", "replace", "remove"];
    case "newer":
      return ["remove"];
    case "unmanaged":
      return [];
  }
}

/** 正在確認的動作，與內容是不是 app 加入的。 */
interface Asking {
  action: "replace" | "remove";
  isOurs: boolean;
}

/** 設定裡「統籌用的技能」：位置、狀態與可以做的事。 */
export function LeadSkillCard({ skill: { status, refresh } }: { skill: LeadSkillHandle }) {
  const { t } = useI18n();
  const { busy, run } = useItemAction(refresh);
  const [open, setOpen] = useState<"add" | "compare" | null>(null);
  const [asking, setAsking] = useState<Asking | null>(null);

  const change = (action: Asking["action"], isChanged: boolean) =>
    run(action === "remove" ? leadSkill.remove(isChanged) : leadSkill.put(isChanged));
  const act = async (action: Action) => {
    if (action === "add" || action === "compare") return setOpen(action);
    if (action === "restore") return run(leadSkill.restore());
    // 打開這一頁之後使用者可能又改過檔案，以現在的內容決定能不能做、要不要先問。
    const now = await refresh();
    if (!now || !actionsOf(now).includes(action)) return;
    if (now.state === "changed" || !now.isOurs) setAsking({ action, isOurs: now.isOurs });
    else await change(action, false);
  };

  const text = asking && `leadSkill.${asking.action}${asking.isOurs ? "Mine" : "Other"}`;
  return (
    <SettingsCard title={t("leadSkill.title")}>
      {status ? (
        <SettingsRow
          label={<span className="font-mono">{LEAD_SKILL}</span>}
          description={<span className="break-all">{status.path}</span>}
          control={null}
        >
          <ItemStatus
            text={summaryOf(status, t)}
            isFine={status.state === "absent" || status.state === "current"}
            busy={busy}
            actions={actionsOf(status).map((action) => ({ label: LABEL[action], act: () => void act(action) }))}
          />
        </SettingsRow>
      ) : (
        <p className="px-4 py-3 text-muted-foreground">{t(status === null ? "leadSkill.notInstalled" : "column.reading")}</p>
      )}
      {open === "add" && status && (
        <LeadSkillDialog
          skill={status}
          onAdded={() => {
            setOpen(null);
            void refresh();
          }}
          onClose={() => setOpen(null)}
        />
      )}
      {open === "compare" && status && <LeadSkillDiffDialog path={status.path} onClose={() => setOpen(null)} />}
      <ConfirmDialog
        open={asking !== null}
        onOpenChange={() => setAsking(null)}
        title={text ? t(text) : ""}
        description={text ? t(`${text}Desc`) : ""}
        confirmLabel={asking ? t(LABEL[asking.action]) : ""}
        destructive
        onConfirm={() => change(asking!.action, true)}
      />
    </SettingsCard>
  );
}

function summaryOf({ state, isOurs, reason, version }: LeadSkillStatus, t: (key: string) => string): string {
  if (reason) return reasonText(reason, t);
  const isOther = !isOurs && (state === "current" || state === "changed");
  return t(`leadSkill.${state}${isOther ? "Other" : ""}`).replace("{n}", String(version));
}
