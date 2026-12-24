import { useEffect, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import { CopyButton, SettingsCard, SettingsLinkRow, SettingsPageHeader, SettingsRow, useI18n } from "@speclink/ui";

import type { SettingsPageProps } from "../../settingsCatalog";
import { useShowError } from "../../showError";

/** 能打開的網址由 src-tauri/capabilities/default.json 限制在這個開頭。 */
const REPO_URL = "https://github.com/MomoChenisMe/speclink";

export function AboutPage({ connection }: SettingsPageProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const [version, setVersion] = useState("");
  useEffect(() => void getVersion().then(setVersion), []);

  const core = connection.version ?? t("about.notConnected");
  const versions = `Speclink Herd ${version}\nherdr-core ${core}`;
  const open = (url: string) => void openUrl(url).catch(showError);
  return (
    <>
      <SettingsPageHeader title={t("settings.about")} />
      <SettingsCard
        title={t("about.versions")}
        aside={<CopyButton size="sm" value={versions} label={t("about.copyVersions")} />}
      >
        <SettingsRow label="Speclink Herd" control={version} />
        <SettingsRow label="herdr-core" control={core} />
        <SettingsRow label={t("about.license")} control="MIT License" />
      </SettingsCard>
      <SettingsCard title={t("about.links")}>
        <SettingsLinkRow
          label={t("about.source")}
          description={REPO_URL.replace("https://", "")}
          onClick={() => open(REPO_URL)}
        />
        <SettingsLinkRow
          label={t("about.report")}
          description={t("about.reportDesc")}
          onClick={() => open(`${REPO_URL}/issues/new?body=${encodeURIComponent(versions)}`)}
        />
      </SettingsCard>
    </>
  );
}
