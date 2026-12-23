import { useState } from "react";
import { Download, MonitorX, Power, RefreshCw } from "lucide-react";
import { Button, Callout, CopyButton, EmptyState, useI18n } from "@speclink/ui";

import { herd, type Connection } from "../herdState";

/** herdr-core 官方說明的安裝指令。 */
const INSTALL_COMMAND = "curl -fsSL https://releases.herdr.dev/core/install.sh | sh";
const UPDATE_COMMAND = "hc update";

function Command({ command, copyLabel }: { command: string; copyLabel: string }) {
  return (
    <div className="flex items-center gap-3 rounded-lg border border-border bg-muted py-2 pl-3 pr-2">
      <code className="font-mono text-xs">{command}</code>
      <CopyButton size="sm" value={command} label={copyLabel} />
    </div>
  );
}

function StartButton() {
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
          action={<Command command={INSTALL_COMMAND} copyLabel={t("hc.copyInstall")} />}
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
          action={<Command command={UPDATE_COMMAND} copyLabel={t("hc.copyUpdate")} />}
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
