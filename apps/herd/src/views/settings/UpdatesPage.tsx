import { useState } from "react";
import { Button, cn, SEMANTIC_TONE, SettingsCard, SettingsPageHeader, SettingsRow, useI18n } from "@speclink/ui";

import { CoreUpdateAdvice, CoreUpdateNotes, newVersionText } from "../../components/CoreUpdateNotice";
import type { SettingsPageProps } from "../../settingsCatalog";

export function UpdatesPage({ coreUpdate: { state, busy, check, skip, update } }: SettingsPageProps) {
  const { t, locale } = useI18n();
  const [checking, setChecking] = useState(false);
  const checkNow = async () => {
    setChecking(true);
    await check();
    setChecking(false);
  };
  const isNew = state?.kind === "available" || state?.kind === "managed" || state?.kind === "needsNewerHerd";
  return (
    <>
      <SettingsPageHeader title={t("settings.updates")} description={t("update.desc")} />
      {state && (
        <SettingsCard title="herdr-core">
          <SettingsRow
            label={t("update.running")}
            description={!isNew && t(`update.kind.${state.kind}`)}
            control={state.current ?? t("about.notConnected")}
          />
          <SettingsRow label={t("update.latest")} control={state.latest ?? t("update.neverChecked")} />
          <SettingsRow
            label={t("update.checkedAt")}
            description={state.checkedAt ? new Date(state.checkedAt).toLocaleString(locale) : t("update.noCheckYet")}
            control={
              <Button type="button" variant="outline" size="sm" disabled={checking} onClick={() => void checkNow()}>
                {t(checking ? "update.checking" : "update.check")}
              </Button>
            }
          >
            {state.lastError && (
              <p className={cn("break-words text-xs", SEMANTIC_TONE.warning)}>
                {t("update.checkFailed").replace("{reason}", t(state.lastError))}
              </p>
            )}
          </SettingsRow>
        </SettingsCard>
      )}
      {state && isNew && (
        <SettingsCard title={newVersionText(state, t)} aside={state.skipped && t("update.skipped")}>
          <div className="flex flex-col items-start gap-3 px-4 py-3 text-[13px]">
            <CoreUpdateAdvice state={state} />
            <CoreUpdateNotes notes={state.notes} />
            <div className="flex gap-2 self-end">
              {!state.skipped && (
                <Button type="button" variant="ghost" size="sm" onClick={() => void skip()}>
                  {t("update.skip")}
                </Button>
              )}
              {state.kind === "available" && (
                <Button type="button" size="sm" disabled={busy} onClick={() => void update()}>
                  {t("update.start")}
                </Button>
              )}
            </div>
          </div>
        </SettingsCard>
      )}
    </>
  );
}
