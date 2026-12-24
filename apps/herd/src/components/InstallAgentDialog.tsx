import { ExternalLink } from "lucide-react";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  useI18n,
} from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { KnownAgent } from "../agents";
import { herd } from "../herdState";
import { useShowError } from "../showError";

interface InstallAgentDialogProps {
  agents: KnownAgent[];
  onTerminal: () => void;
  onClose: () => void;
}

/** 要開的 agent 沒有安裝：列出支援的幾種與安裝說明。裝好後再按一次「＋」就會找到。 */
export function InstallAgentDialog({ agents, onTerminal, onClose }: InstallAgentDialogProps) {
  const { t } = useI18n();
  const showError = useShowError();
  return (
    <AlertDialog open onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("install.title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("install.desc")}</AlertDialogDescription>
        </AlertDialogHeader>
        <ul className="flex flex-col">
          {agents.map(({ id, name, install }) => (
            <li key={id} className="flex items-center gap-2.5 py-1 text-[13px]">
              <span aria-hidden="true">
                <AgentIcon agent={id} />
              </span>
              {name}
              <Button
                type="button"
                variant="outline"
                size="sm"
                className="ml-auto"
                aria-label={t("install.guideOf").replace("{name}", name)}
                onClick={() => void herd.openUrl(install).catch(showError)}
              >
                {t("install.guide")}
                <ExternalLink aria-hidden="true" className="h-3.5 w-3.5" />
              </Button>
            </li>
          ))}
        </ul>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <Button type="button" onClick={onTerminal}>
            {t("install.terminal")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
