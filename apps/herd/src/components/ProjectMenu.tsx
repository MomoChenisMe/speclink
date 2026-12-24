import { useRef, useState } from "react";
import { ChevronDown, FolderOpen, RotateCcw, SlidersHorizontal, Trash2, X } from "lucide-react";
import {
  Button,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
  MenuShortcut,
  useI18n,
} from "@speclink/ui";
import { toast } from "sonner";

import { AgentIcon } from "../agentIcons";
import { agents, offered, TERMINAL } from "../agents";
import { herd, type Agent, type Row } from "../herdState";
import { isDefaultChoice, modelLabel } from "../models";
import { openFolderLabel } from "../openFolder";
import { useShowError } from "../showError";
import { shortcutText, type ShortcutName } from "../shortcuts";
import { CloseDoneDialog } from "./CloseDoneDialog";
import { ChoiceLabel, ModelNameDialog, ModelPicker, MODEL_MENU, TALL_MENU } from "./ModelPicker";
import type { NewAgentButtonProps } from "./NewAgentButton";

/** 「放回來」留多久。 */
const RESTORE_MS = 10_000;

interface ProjectMenuProps extends NewAgentButtonProps {
  onOpen: () => void;
  /** 沒有本機 Speclink 的專案沒有。 */
  onSettings?: () => void;
}

/** 專案標題列最右邊的小箭頭；它的選單有和這個專案有關的所有動作。 */
export function ProjectMenu({ project, connected, actions, onOpen, onSettings }: ProjectMenuProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const { path, name, missing, reopens, rows } = project;
  const { list, starting } = actions;
  /** 使用者正在確認要不要關閉的，是打開對話框那時的樣子。 */
  const [closing, setClosing] = useState<Row[] | null>(null);
  /** 正在自己填哪一種 agent 的模型。 */
  const [typing, setTyping] = useState<string | null>(null);
  const arrow = useRef<HTMLButtonElement>(null);
  /** 剛才從選單開了 agent：焦點要留給它的終端機，不還給小箭頭。 */
  const opened = useRef(false);

  const busy = starting !== null;
  const choices = list ? offered(list, t) : [];
  const knownAgent = (id: string | null) => list?.agents.find((agent) => agent.id === id);
  const typed = knownAgent(typing);
  const done = rows.filter(({ state, children }) => state === "done" && children === 0);

  /** 說明移出了什麼，並提供「放回來」。沒有放回來時換成原因，按鈕留著。 */
  const offerRestore = (index: number, failed?: unknown) => {
    const id = `removed ${path}`;
    const restored = () => void toast.dismiss(id);
    const [show, title] = failed ? [toast.error, "column.notRestored"] : [toast, "column.removed"];
    show(t(title).replace("{name}", name), {
      id,
      duration: RESTORE_MS,
      description: failed ? t(String(failed)) : t("column.removedDesc"),
      action: {
        label: t("column.restore"),
        onClick: (event) => {
          event.preventDefault();
          herd.restoreProject(path, index).then(restored, (reason) => offerRestore(index, reason));
        },
      },
    });
  };
  const remove = () => herd.removeProject(path).then(({ index }) => offerRestore(index), showError);
  const open = (work: () => void) => {
    opened.current = true;
    work();
  };
  const startItem = (id: string, label: string, kind: Agent, shortcut: ShortcutName | null) => (
    <DropdownMenuItem
      key={id}
      disabled={!connected || missing || busy}
      className="flex-1"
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
      <DropdownMenu
        onOpenChange={(shown) => {
          if (!shown) return;
          actions.refresh(false);
          onOpen();
        }}
      >
        <DropdownMenuTrigger asChild>
          <Button
            ref={arrow}
            type="button"
            variant="subtle"
            size="icon-xs"
            aria-label={t("column.menu").replace("{name}", name)}
          >
            <ChevronDown aria-hidden="true" className="h-4 w-4" />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align="end"
          className={TALL_MENU}
          onCloseAutoFocus={(event) => {
            if (opened.current) event.preventDefault();
            opened.current = false;
          }}
        >
          {choices.map((one) => {
            const item = startItem(one.id, one.name, one.kind, one.id === list?.default ? "newAgent" : null);
            const known = knownAgent(one.id);
            if (!known) return item;
            return (
              <div key={one.id} className="flex">
                {item}
                <DropdownMenuSub>
                  <DropdownMenuSubTrigger aria-label={modelLabel(known, t)}>
                    {!isDefaultChoice(known) && (
                      <span className="max-w-40 text-xs text-muted-foreground">
                        <ChoiceLabel choice={known} />
                      </span>
                    )}
                  </DropdownMenuSubTrigger>
                  <DropdownMenuSubContent className={MODEL_MENU}>
                    <ModelPicker agent={known} actions={actions} onType={() => setTyping(known.id)} />
                  </DropdownMenuSubContent>
                </DropdownMenuSub>
              </div>
            );
          })}
          {startItem(TERMINAL, t("agent.terminal"), "terminal", "newTerminal")}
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
          <DropdownMenuItem disabled={missing} onSelect={() => void herd.openFolder(path).catch(showError)}>
            <FolderOpen />
            <span>{openFolderLabel(t)}</span>
          </DropdownMenuItem>
          {onSettings && (
            <DropdownMenuItem onSelect={onSettings}>
              <SlidersHorizontal />
              <span>{t("projectSettings.title")}</span>
            </DropdownMenuItem>
          )}
          <DropdownMenuItem variant="destructive" onSelect={() => void remove()}>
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
      {typed && <ModelNameDialog agent={typed} actions={actions} opener={arrow} onClose={() => setTyping(null)} />}
    </>
  );
}
