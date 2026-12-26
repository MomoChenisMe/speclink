import { useEffect, useState } from "react";
import {
  Button,
  cn,
  ConfirmDialog,
  SEMANTIC_TONE,
  SettingsCard,
  SettingsPageHeader,
  SettingsRow,
  Switch,
  useI18n,
} from "@speclink/ui";

import { GuideDiffDialog } from "../../components/GuideDiffDialog";
import { LeadSkillCard } from "../../components/LeadSkillCard";
import { guide, reasonText, type AgentStatus } from "../../guide";
import type { SettingsPageProps } from "../../settingsCatalog";
import { useShowError } from "../../showError";

export function GuidePage({ guide: { status, refresh }, leadSkill }: SettingsPageProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const [busy, setBusy] = useState(false);
  const [comparing, setComparing] = useState<AgentStatus | null>(null);
  const [removing, setRemoving] = useState<AgentStatus | null>(null);
  const { refresh: refreshSkill } = leadSkill;
  // 這段期間可能裝了別的 agent，每次打開這一頁都重新找；技能也可能剛用腳本裝好。
  useEffect(() => void refresh(true).then(refreshSkill), [refresh, refreshSkill]);

  /** 做一個動作，再重讀狀態。寫入失敗的原因記在狀態裡，其他的以提示說明。 */
  const run = async (action: Promise<unknown>) => {
    setBusy(true);
    await action.catch(showError);
    await refresh();
    setBusy(false);
  };

  const turnOff = async (agent: AgentStatus) => {
    // 打開這一頁之後使用者可能又改過檔案，以現在的內容決定要不要先問。
    const now = await refresh();
    if (!now) return;
    if (now.agents.some(({ id, edited }) => id === agent.id && edited)) setRemoving(agent);
    else await run(guide.disable(agent.id));
  };

  return (
    <>
      <SettingsPageHeader title={t("settings.guide")} description={t("guide.desc")} />
      <SettingsCard title={t("guide.agents")}>
        {status?.agents.map((agent) => (
          <SettingsRow
            key={agent.id}
            label={t(`agent.${agent.id}`)}
            description={<span className="break-all">{agent.path}</span>}
            control={
              <Switch
                aria-label={t(`agent.${agent.id}`)}
                checked={agent.enabled === true}
                disabled={busy}
                onCheckedChange={(on) => void (on ? run(guide.apply([agent.id])) : turnOff(agent))}
              />
            }
          >
            <AgentNote agent={agent} version={status.version} busy={busy} onRun={(action) => void run(action)} onCompare={() => setComparing(agent)} />
          </SettingsRow>
        ))}
        {!status?.agents.length && (
          <p className="px-4 py-3 text-muted-foreground">{t(status ? "guide.noAgents" : "column.reading")}</p>
        )}
      </SettingsCard>
      {status && (
        <SettingsCard title={t("guide.content")} aside={t("guide.version").replace("{n}", String(status.version))}>
          <p className="whitespace-pre-wrap px-4 py-3 leading-6">{status.content.trim()}</p>
        </SettingsCard>
      )}
      <LeadSkillCard skill={leadSkill} />
      {comparing && <GuideDiffDialog agent={comparing} onClose={() => setComparing(null)} />}
      <ConfirmDialog
        open={removing !== null}
        onOpenChange={() => setRemoving(null)}
        title={t("guide.removeEdited")}
        description={t("guide.removeEditedDesc")}
        confirmLabel={t("guide.remove")}
        destructive
        onConfirm={() => run(guide.disable(removing!.id))}
      />
    </>
  );
}

interface AgentNoteProps {
  agent: AgentStatus;
  /** app 帶的這一版。 */
  version: number;
  busy: boolean;
  onRun: (action: Promise<unknown>) => void;
  onCompare: () => void;
}

/** 一種 agent 的狀態，與使用者可以做的事。 */
function AgentNote({ agent, version, busy, onRun, onCompare }: AgentNoteProps) {
  const { t } = useI18n();
  const { id, enabled, state, reason, shadowedBy, kept, canRestore } = agent;
  const differs = enabled === true && (state === "edited" || state === "outdated");
  const summary = () => {
    if (reason) return reasonText(reason, t);
    if (!enabled) return t(state === "absent" ? "guide.off" : "guide.offButPresent");
    return t(`guide.${state}${kept ? "Kept" : ""}`).replace("{n}", String(version));
  };
  const fine = !reason && (!enabled || state === "current" || kept);
  const actions = [
    (differs || canRestore) && { label: "guide.compare", act: onCompare },
    differs && !kept && { label: "guide.keepMine", act: () => onRun(guide.keepMine(id)) },
    differs && { label: "guide.replace", act: () => onRun(guide.apply([id], true)) },
    canRestore && { label: "guide.restore", act: () => onRun(guide.restore(id)) },
    enabled && (state === "absent" || state === "broken") && { label: "guide.retry", act: () => onRun(guide.apply([id])) },
  ].filter((action) => !!action);
  return (
    <div className="flex flex-col gap-2 text-xs">
      <p className={cn("break-words", fine ? "text-muted-foreground" : SEMANTIC_TONE.warning)}>{summary()}</p>
      {enabled && shadowedBy && (
        <p className={cn("break-words", SEMANTIC_TONE.warning)}>{t("guide.shadowed").replace("{path}", shadowedBy)}</p>
      )}
      {actions.length > 0 && (
        <div className="flex flex-wrap gap-2">
          {actions.map(({ label, act }) => (
            <Button key={label} type="button" variant="outline" size="sm" disabled={busy} onClick={act}>
              {t(label)}
            </Button>
          ))}
        </div>
      )}
    </div>
  );
}
