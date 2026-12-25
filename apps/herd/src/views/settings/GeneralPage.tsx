import { useState } from "react";
import {
  applyThemePreference,
  detectPlatform,
  Kbd,
  readThemePreference,
  SettingsCard,
  SettingsChoice,
  SettingsPageHeader,
  SettingsRow,
  Switch,
  type ThemePreference,
  useI18n,
  writeThemePreference,
} from "@speclink/ui";

import { useNotifySettings, type NotifyKind } from "../../appSettings";
import { useBackendState } from "../../herdState";
import { hasShortcuts, SHORTCUT_NAMES, shortcutText } from "../../shortcuts";

const APPEARANCES = ["system", "light", "dark"];
const NOTIFY_KINDS: NotifyKind[] = ["waiting", "done"];

export function GeneralPage() {
  const { t } = useI18n();
  const [theme, setTheme] = useState(() => readThemePreference());
  const label = t("general.appearance");
  const choose = (value: string) => {
    const next = value === "system" ? null : (value as ThemePreference);
    setTheme(next);
    applyThemePreference(next);
    writeThemePreference(next);
  };
  return (
    <>
      <SettingsPageHeader title={t("settings.general")} description={t("general.desc")} />
      <SettingsCard title={t("general.interface")}>
        <SettingsRow
          label={label}
          description={t("general.appearanceDesc")}
          control={
            <SettingsChoice
              ariaLabel={label}
              value={theme ?? "system"}
              options={APPEARANCES.map((value) => ({ value, label: t(`general.appearance.${value}`) }))}
              onChange={choose}
            />
          }
        />
      </SettingsCard>
      {detectPlatform() === "macos" && <NotifyCard />}
      {hasShortcuts() && (
        <SettingsCard title={t("shortcut.title")}>
          {SHORTCUT_NAMES.map((name) => (
            <SettingsRow key={name} label={t(`shortcut.${name}`)} control={<Kbd variant="keycap">{shortcutText(name)}</Kbd>} />
          ))}
        </SettingsCard>
      )}
    </>
  );
}

function NotifyCard() {
  const { t } = useI18n();
  const { notify, busy, set } = useNotifySettings();
  /** flockbell 正在執行，由它通知。 */
  const flockbell = useBackendState<boolean>("flockbell-running", "flockbell_running");
  if (!notify || flockbell === null) return null;
  return (
    <SettingsCard title={t("general.notify")}>
      {NOTIFY_KINDS.map((kind) => (
        <SettingsRow
          key={kind}
          label={t(`general.notify.${kind}`)}
          description={t(`general.notify.${kind}Desc`)}
          control={
            <Switch
              aria-label={t(`general.notify.${kind}`)}
              checked={notify[kind]}
              disabled={busy}
              onCheckedChange={(on) => void set(kind, on)}
            />
          }
        />
      ))}
      <p role="status" className="px-4 py-3 text-xs text-muted-foreground">
        {t(flockbell ? "general.notify.flockbell" : "general.notify.system")}
      </p>
    </SettingsCard>
  );
}
