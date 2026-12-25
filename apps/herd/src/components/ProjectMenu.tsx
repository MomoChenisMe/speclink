import { useId, useRef, useState, type ComponentPropsWithoutRef, type ReactNode } from "react";
import { ChevronDown, FolderMinus, FolderOpen, RotateCcw, SlidersHorizontal, X } from "lucide-react";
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
  useI18n,
} from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import { agents, offered, TERMINAL } from "../agents";
import { herd, type Agent, type Row } from "../herdState";
import { choiceParts, effortText } from "../models";
import { openFolderLabel } from "../openFolder";
import { useShowError } from "../showError";
import { shortcutText, type ShortcutName } from "../shortcuts";
import { CloseDoneDialog } from "./CloseDoneDialog";
import { EffortOptions, ModelNameDialog, ModelOptions, MODEL_MENU, TALL_MENU } from "./ModelPicker";
import type { NewAgentButtonProps } from "./NewAgentButton";

interface ProjectMenuProps extends NewAgentButtonProps {
  onOpen: () => void;
  /** 沒有本機 Speclink 的專案沒有。 */
  onSettings?: () => void;
  onRemove: () => void;
}

interface NotedItemProps extends ComponentPropsWithoutRef<typeof DropdownMenuItem> {
  icon: ReactNode;
  label: string;
  /** 右邊的說明。 */
  note?: ReactNode;
}

/** 選單的一項。說明不算在名稱裡，螢幕閱讀器念完名稱才念。 */
function NotedItem({ icon, label, note, ...props }: NotedItemProps) {
  const id = useId();
  return (
    <DropdownMenuItem aria-describedby={note ? id : undefined} {...props}>
      {icon}
      <span title={label} className="truncate">
        {label}
      </span>
      {note && (
        <>
          {" "}
          <span id={id} aria-hidden="true" className="ml-auto flex shrink-0 gap-1 pl-2 text-xs text-muted-foreground">
            {note}
          </span>
        </>
      )}
    </DropdownMenuItem>
  );
}

interface ChoiceLineProps {
  label: string;
  /** 目前的選擇。 */
  value: string;
  className?: string;
  children: ReactNode;
}

/** 選單最下面的一列：寫著目前的選擇，選項在它的子選單裡。 */
function ChoiceLine({ label, value, className, children }: ChoiceLineProps) {
  return (
    <DropdownMenuSub>
      <DropdownMenuSubTrigger>
        <span className="shrink-0">{label}</span>{" "}
        <span title={value} className="min-w-0 flex-1 truncate text-right text-xs text-muted-foreground">
          {value}
        </span>
      </DropdownMenuSubTrigger>
      <DropdownMenuSubContent className={className}>{children}</DropdownMenuSubContent>
    </DropdownMenuSub>
  );
}

/** 專案標題列最右邊的小箭頭；它的選單有和這個專案有關的所有動作。 */
export function ProjectMenu({ project, connected, actions, onOpen, onSettings, onRemove }: ProjectMenuProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const { path, shortPath, name, missing, reopens, rows } = project;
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
  /** 預設的那一種；是使用者自己加的時沒有，不能替它選模型。 */
  const usual = knownAgent(list?.default ?? null);
  const done = rows.filter(({ state, children }) => state === "done" && children === 0);

  const open = (work: () => void) => {
    opened.current = true;
    work();
  };
  const startItem = (id: string, label: string, kind: Agent, shortcut: ShortcutName | null, note?: string) => (
    <NotedItem
      key={id}
      icon={
        <span aria-hidden="true" className="[&>svg]:text-foreground">
          <AgentIcon agent={kind} />
        </span>
      }
      label={label}
      note={[note, shortcut && shortcutText(shortcut)].filter(Boolean).join(" ")}
      disabled={!connected || missing || busy}
      onSelect={() => open(() => actions.start(path, { agent: id }))}
    />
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
            className="w-4 data-[state=open]:bg-foreground/5 data-[state=open]:text-foreground"
          >
            <ChevronDown aria-hidden="true" className="h-3 w-3" />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align="start"
          className={`w-[316px] ${TALL_MENU}`}
          onCloseAutoFocus={(event) => {
            if (opened.current) event.preventDefault();
            opened.current = false;
          }}
        >
          <DropdownMenuLabel className="font-semibold">{t("new.in").replace("{name}", name)}</DropdownMenuLabel>
          {choices.map(({ id, name, kind }) =>
            id === list?.default
              ? startItem(id, name, kind, "newAgent", t("new.usual"))
              : startItem(id, name, kind, null),
          )}
          {choices.length > 0 && <DropdownMenuSeparator />}
          {startItem(TERMINAL, t("agent.terminal"), "terminal", "newTerminal")}
          {(done.length > 0 || reopens) && <DropdownMenuSeparator />}
          {done.length > 0 && (
            <NotedItem
              icon={<X />}
              label={t("close.done")}
              note={t("close.count").replace("{n}", String(done.length))}
              disabled={!connected}
              onSelect={() => setClosing(done)}
            />
          )}
          {reopens && (
            <NotedItem
              icon={<RotateCcw />}
              label={t("close.reopenLast")}
              disabled={!connected || busy}
              onSelect={() => open(() => actions.reopen(path))}
            />
          )}
          <DropdownMenuSeparator />
          <NotedItem
            icon={<FolderOpen />}
            label={openFolderLabel(t)}
            note={
              <span title={path} className="max-w-40 truncate">
                {shortPath}
              </span>
            }
            disabled={missing}
            onSelect={() => void herd.openFolder(path).catch(showError)}
          />
          {onSettings && <NotedItem icon={<SlidersHorizontal />} label={t("projectSettings.open")} onSelect={onSettings} />}
          <NotedItem icon={<FolderMinus />} label={t("column.remove")} note={t("column.removeNote")} onSelect={onRemove} />
          {choices.length > 0 && (
            <>
              <DropdownMenuSeparator />
              <ChoiceLine
                label={t("new.default")}
                value={choices.find(({ id }) => id === list?.default)?.name ?? ""}
                className={TALL_MENU}
              >
                <DropdownMenuRadioGroup
                  aria-label={t("new.default")}
                  value={list?.default ?? ""}
                  onValueChange={(id) => void actions.change(agents.setDefault(id))}
                >
                  {choices.map(({ id, name }) => (
                    // 選了之後選單不關，可以接著替它選模型。
                    <DropdownMenuRadioItem key={id} value={id} onSelect={(event) => event.preventDefault()}>
                      {name}
                    </DropdownMenuRadioItem>
                  ))}
                </DropdownMenuRadioGroup>
              </ChoiceLine>
            </>
          )}
          {usual && (
            <>
              <ChoiceLine label={t("models.model")} value={choiceParts(usual, t).name} className={MODEL_MENU}>
                <ModelOptions agent={usual} actions={actions} onType={() => setTyping(usual.id)} />
              </ChoiceLine>
              <ChoiceLine
                label={t("models.effort")}
                value={usual.effort ? effortText(usual.effort, t) : t("models.default")}
                className={MODEL_MENU}
              >
                <EffortOptions agent={usual} actions={actions} />
              </ChoiceLine>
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
