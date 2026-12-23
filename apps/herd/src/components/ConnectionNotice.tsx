import { useState } from "react";
import { Download, MonitorX, Power, RefreshCw } from "lucide-react";
import { Button, Callout, CommandChip, EmptyState, useI18n } from "@speclink/ui";

import { herd, type Connection } from "../herdState";

/** herdr-core 官方說明的安裝指令。 */
const INSTALL_COMMAND = "curl -fsSL https://releases.herdr.dev/core/install.sh | sh";
const UPDATE_COMMAND = "hc update";

/** 啟動 hc 的按鈕；失敗時在下面說明原因。 */
export function StartButton() {
  const { t } = useI18n();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const start = async () => {
    setBusy(true);
    setError(null);
    try {
      await herd.startCore();
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="flex flex-col items-center gap-4">
      <Button type="button" disabled={busy} onClick={() => void start()}>
        {t("hc.start")}
      </Button>
      {error && (
        <Callout role="alert" tone="caution" title={t("hc.startFailed")} className="my-0 max-w-md text-left text-[13px]">
          {t(error)}
        </Callout>
      )}
    </div>
  );
}

/** 連不上 hc 時的說明：原因與下一步。接上之後由上層換掉。 */
export function ConnectionNotice({ connection }: { connection: Connection }) {
  const { t } = useI18n();
  switch (connection.state) {
    case "connected":
      return null;
    case "notInstalled":
      return (
        <EmptyState
          icon={Download}
          title={t("hc.notInstalled")}
          description={t("hc.notInstalledDesc")}
          action={<CommandChip command={INSTALL_COMMAND} copyLabel={t("hc.copyInstall")} />}
          className="h-full"
        />
      );
    case "notRunning":
      return (
        <EmptyState
          icon={Power}
          title={t("hc.notRunning")}
          description={t("hc.notRunningDesc")}
          action={<StartButton />}
          className="h-full"
        />
      );
    case "incompatible": {
      const version = connection.version && t("hc.installedVersion").replace("{version}", connection.version);
      return (
        <EmptyState
          icon={RefreshCw}
          title={t("hc.incompatible")}
          description={`${version ?? ""}${t("hc.incompatibleDesc")}`}
          action={<CommandChip command={UPDATE_COMMAND} copyLabel={t("hc.copyUpdate")} />}
          className="h-full"
        />
      );
    }
    case "unsupportedPlatform":
      return (
        <EmptyState
          icon={MonitorX}
          title={t("hc.unsupportedPlatform")}
          description={t("hc.unsupportedPlatformDesc")}
          className="h-full"
        />
      );
  }
}
