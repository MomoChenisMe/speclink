import { useRef, useState } from "react";
import { ChevronDown, FolderOpen, Loader2, Plus, RotateCcw, Trash2, X } from "lucide-react";
import {
  Button,
  ConfirmDialog,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
  MenuShortcut,
  useI18n,
} from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import { agents, offered, TERMINAL, type AgentActions } from "../agents";
import { herd, type Agent, type Project, type Row } from "../herdState";
import { useShowError } from "../showError";
import { shortcutText, type ShortcutName } from "../shortcuts";
import { openFolderLabel } from "./ProjectColumn";
import { nameText } from "./TerminalRow";

interface NewAgentButtonProps {
  project: Project;
  connected: boolean;
  actions: AgentActions;
}

/** 專案標題列右邊的「＋」與小箭頭。小箭頭的選單有和這個專案有關的所有動作。 */
export function NewAgentButton({ project, connected, actions }: NewAgentButtonProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const { path, name, missing, reopens, rows } = project;
  const { list, starting } = actions;
  /** 使用者正在確認要不要關閉的，是打開對話框那時的樣子。 */
  const [closing, setClosing] = useState<Row[] | null>(null);
  /** 剛才從選單開了 agent：焦點要留給它的終端機，不還給小箭頭。 */
  const opened = useRef(false);

  const busy = starting !== null;
  const choices = list ? offered(list) : [];
  const done = rows.filter(({ state, children }) => state === "done" && children === 0);
  const act = (action: Promise<void>) => void action.catch(showError);
  const open = (work: () => void) => {
    opened.current = true;
    work();
  };
  const launcher = (id: string, label: string, kind: Agent, shortcut: ShortcutName | null) => (
    <DropdownMenuItem
      key={id}
      disabled={!connected || missing || busy}
      onSelect={() => open(() => actions.start(path, { agent: id }))}
    >
      <span aria-hidden="true">
        <AgentIcon agent={kind} />
      </span>
      <span>{label}</span>
      {shortcut && shortcutText(shortcut) && <MenuShortcut aria-hidden="true">{shortcutText(shortcut)}</MenuShortcut>}
    </DropdownMenuItem>
  );

  return (
    <>
      <Button
        type="button"
        variant="subtle"
        size="icon-xs"
        // 資料夾不見了也能按，按了才說得出原因。
        disabled={!connected || busy}
        aria-busy={starting === path}
        aria-label={t("new.agent").replace("{name}", name)}
        title={[t("new.agent").replace("{name}", name), shortcutText("newAgent")].filter(Boolean).join(" ")}
        onClick={() => actions.start(path)}
      >
        {starting === path ? (
          <Loader2 aria-hidden="true" className="h-4 w-4 animate-spin motion-reduce:animate-none" />
        ) : (
          <Plus aria-hidden="true" className="h-4 w-4" />
        )}
      </Button>
      <DropdownMenu onOpenChange={(shown) => shown && actions.refresh(false)}>
        <DropdownMenuTrigger asChild>
          <Button type="button" variant="subtle" size="icon-xs" aria-label={t("column.menu").replace("{name}", name)}>
            <ChevronDown aria-hidden="true" className="h-4 w-4" />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align="end"
          className="max-h-(--radix-dropdown-menu-content-available-height) overflow-y-auto"
          onCloseAutoFocus={(event) => {
            if (opened.current) event.preventDefault();
            opened.current = false;
          }}
        >
          {choices.map((one) => launcher(one.id, one.name, one.kind, one.id === list?.default ? "newAgent" : null))}
          {launcher(TERMINAL, t("agent.terminal"), "terminal", "newTerminal")}
          {(done.length > 0 || reopens) && <DropdownMenuSeparator />}
          {done.length > 0 && (
            <DropdownMenuItem disabled={!connected} onSelect={() => setClosing(done)}>
              <X />
              <span>{t("close.done")}</span>
              <span className="ml-auto text-xs tabular-nums text-muted-foreground">{done.length}</span>
            </DropdownMenuItem>
          )}
          {reopens && (
            <DropdownMenuItem disabled={!connected || busy} onSelect={() => open(() => actions.reopen(path))}>
              <RotateCcw />
              <span>{t("close.reopenLast")}</span>
            </DropdownMenuItem>
          )}
          <DropdownMenuSeparator />
          <DropdownMenuItem disabled={missing} onSelect={() => act(herd.openFolder(path))}>
            <FolderOpen />
            <span>{openFolderLabel(t)}</span>
          </DropdownMenuItem>
          <DropdownMenuItem variant="destructive" onSelect={() => act(herd.removeProject(path))}>
            <Trash2 />
            <span>{t("column.remove")}</span>
          </DropdownMenuItem>
          {choices.length > 0 && (
            <>
              <DropdownMenuSeparator />
              <DropdownMenuRadioGroup
                aria-label={t("agents.default")}
                value={list?.default ?? ""}
                onValueChange={(id) => void actions.change(agents.setDefault(id))}
              >
                <DropdownMenuLabel aria-hidden="true">{t("agents.default")}</DropdownMenuLabel>
                {choices.map((one) => (
                  <DropdownMenuRadioItem key={one.id} value={one.id}>
                    {one.name}
                  </DropdownMenuRadioItem>
                ))}
              </DropdownMenuRadioGroup>
            </>
          )}
        </DropdownMenuContent>
      </DropdownMenu>
      {closing && (
        <CloseDoneDialog
          rows={closing}
          onClosed={(...result) => actions.closed(path, ...result)}
          onClose={() => setClosing(null)}
        />
      )}
    </>
  );
}

interface CloseDoneDialogProps {
  rows: Row[];
  onClosed: (rows: Row[], reopens: boolean, note?: string) => void;
  onClose: () => void;
}

/** 列出會關閉哪幾個，確認後才關閉。這段時間又開始工作的會留著。 */
function CloseDoneDialog({ rows, onClosed, onClose }: CloseDoneDialogProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const close = async () => {
    try {
      const results = await agents.close(rows, false);
      const left = results.filter(({ outcome }) => outcome === "changed" || outcome === "needsConfirm").length;
      const notes = [
        left > 0 && t("close.restarted").replace("{n}", String(left)),
        ...results.map((one) => one.outcome === "failed" && `${one.address}：${t(one.reason)}`),
      ].filter((note) => note !== false);
      const closed = results.filter((one) => one.outcome === "closed");
      const gone = rows.filter(({ address }) => closed.some((one) => one.address === address));
      onClosed(gone, closed.some(({ reopens }) => reopens), notes.join(" ") || undefined);
    } catch (reason) {
      showError(reason);
    }
  };
  return (
    <ConfirmDialog
      open
      onOpenChange={(open) => !open && onClose()}
      title={t("close.doneTitle")}
      description={t("close.doneDesc")}
      confirmLabel={t("close.doneConfirm").replace("{n}", String(rows.length))}
      onConfirm={close}
    >
      <ul className="flex max-h-72 flex-col overflow-y-auto text-[13px]">
        {rows.map((row) => (
          <li key={row.address} className="flex items-baseline gap-2 py-1">
            <span title={nameText(row, t)} className="truncate">
              {nameText(row, t)}
            </span>{" "}
            <span className="shrink-0 text-xs text-muted-foreground">{row.address}</span>
          </li>
        ))}
      </ul>
    </ConfirmDialog>
  );
}
