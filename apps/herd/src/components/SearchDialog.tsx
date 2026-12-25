import { memo, useMemo, useRef, useState, type KeyboardEvent, type MouseEvent } from "react";
import { Archive, BookOpen, FileText, GitBranch, MessagesSquare, Search, SearchX } from "lucide-react";
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogTitle,
  cn,
  EmptyState,
  HighlightText,
  Input,
  Kbd,
  SEMANTIC_TONE,
  useI18n,
} from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Project } from "../herdState";
import { entriesOf, lineOf, match, wordsOf, type Entry, type Kind, type Listings } from "../search";
import { ENTER, ESCAPE } from "../shortcuts";
import { isComposing } from "../terminal/keys";
import { OptionGroup, OptionRow, useActiveOption } from "./OptionList";
import { isCodeName, RowState } from "./TerminalRow";

/** 每組先列幾項。 */
const FIRST = 5;

const ICONS = { change: GitBranch, discussion: MessagesSquare, spec: FileText, manual: BookOpen, archived: Archive };

/** 名單更新之後，用它認出同一項。 */
const keyOf = ({ kind, project, name }: Entry) => JSON.stringify([kind, project.path, name]);
const moreOf = (kind: Kind) => JSON.stringify(["more", kind]);

export interface SearchDialogProps {
  projects: Project[];
  listings: Listings;
  /** 整個讀不起來的原因。 */
  problem: string | null;
  /** 目前的專案，它的結果排在前面。 */
  current: string | undefined;
  onOpen: (entry: Entry) => void;
  onClose: () => void;
  /** 沒有打開任何一項就關閉時，把焦點還給原本的地方。 */
  onReturn: () => void;
}

/** 跨專案的搜尋。焦點一直在輸入框，方向鍵選、Enter 打開；每次打開都是新的一份。 */
export function SearchDialog({ projects, listings, problem, current, onOpen, onClose, onReturn }: SearchDialogProps) {
  const { t } = useI18n();
  const input = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  /** 使用者展開的那幾組。 */
  const [expanded, setExpanded] = useState<Kind[]>([]);
  /** 選到的那一項；是 null 時選第一項。 */
  const [active, setActive] = useState<string | null>(null);
  /** 選到的那一項最後在第幾項。 */
  const last = useRef(0);
  const isOpening = useRef(false);

  const isBlank = query.trim() === "";
  const entries = useMemo(() => entriesOf(projects, listings, t), [projects, listings, t]);
  const found = useMemo(() => match(entries, query, current), [entries, query, current]);
  const groups = found.map(({ kind, entries }) => {
    const isWhole = isBlank || expanded.includes(kind);
    // 選到的那一項被新讀到的擠到後面時也留著。
    const shown = isWhole ? entries : entries.filter((entry, at) => at < FIRST || keyOf(entry) === active);
    return { kind, entries, shown, more: entries.length - shown.length };
  });

  const open = (entry: Entry) => {
    isOpening.current = true;
    onOpen(entry);
  };
  const options = groups.flatMap(({ kind, entries, shown, more }) => {
    const rows = shown.map((entry) => ({ key: keyOf(entry), choose: () => open(entry) }));
    const expand = () => {
      setExpanded([...expanded, kind]);
      setActive(keyOf(entries.find((entry) => !shown.includes(entry))!));
    };
    return more > 0 ? [...rows, { key: moreOf(kind), choose: expand }] : rows;
  });
  // 選到的那一項不見了時不改選別的：正要按下的 Enter 會打開沒有選的東西。
  const at = options.findIndex(({ key }) => key === active);
  if (at >= 0) last.current = at;
  if (active === null && options.length > 0) setActive(options[0].key);
  const { id, optionId, activeId } = useActiveOption(at, query);

  const onKeyDown = (event: KeyboardEvent) => {
    if (isComposing(event.nativeEvent) || options.length === 0) return;
    if (event.key === "Enter") {
      event.preventDefault();
      // 按「搜尋」的那一下可能還按著。
      if (!event.repeat) options[at]?.choose();
      return;
    }
    // 不見了的話，往下是補上它位置的那一項。
    const next = { ArrowDown: at < 0 ? last.current : at + 1, ArrowUp: last.current - 1 }[event.key as "ArrowDown"];
    if (next === undefined) return;
    event.preventDefault();
    setActive(options[Math.max(0, Math.min(next, options.length - 1))].key);
  };
  const onClick = (event: MouseEvent) => {
    const chosen = (event.target as Element).closest("[role=option]")?.id;
    options.find((_, index) => optionId(index) === chosen)?.choose();
  };

  const unread = projects.filter(({ path }) => !listings[path]).map(({ name }) => name).join("、");
  const failed = projects.flatMap(({ path, name }) => {
    const reason = listings[path]?.failed;
    return reason ? [{ names: name, reason }] : [];
  });
  if (problem && unread) failed.push({ names: unread, reason: problem });
  const isReading = unread !== "" && !problem;
  let index = 0;

  return (
    // 按到輸入框以外的地方時，焦點留在輸入框；按到對話框外面的暗處就關閉。對話框與暗處畫在 body 底下，事件仍會傳到這裡。
    <div
      className="contents"
      onMouseDown={(event) => event.target !== input.current && event.preventDefault()}
      onClick={(event) => !(event.target as Element).closest("[role=alertdialog]") && onClose()}
    >
      <AlertDialog open onOpenChange={onClose}>
        <AlertDialogContent
          data-shortcut="search"
          className="top-[70px] max-h-[min(560px,calc(100vh-100px))] w-[620px] translate-y-0 gap-0 overflow-hidden p-0 text-[13px]"
          onOpenAutoFocus={(event) => {
            event.preventDefault();
            input.current!.focus();
          }}
          onEscapeKeyDown={(event) => isComposing(event) && event.preventDefault()}
          onCloseAutoFocus={(event) => {
            event.preventDefault();
            if (!isOpening.current) onReturn();
          }}
        >
          <AlertDialogTitle className="sr-only">{t("search.title")}</AlertDialogTitle>
          <div className="relative shrink-0 border-b border-border">
            <Search aria-hidden="true" className="pointer-events-none absolute left-4 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
            <Input
              ref={input}
              shape="bare"
              className="h-[50px] pl-[42px] pr-4 text-[15px]"
              role="combobox"
              aria-label={t("search.title")}
              aria-autocomplete="list"
              aria-expanded={options.length > 0}
              aria-controls={options.length > 0 ? id : undefined}
              aria-activedescendant={activeId}
              placeholder={t("search.placeholder")}
              autoComplete="off"
              spellCheck={false}
              value={query}
              onChange={(event) => {
                setQuery(event.target.value);
                setExpanded([]);
                setActive(null);
              }}
              onKeyDown={onKeyDown}
            />
          </div>
          {options.length > 0 && (
            <div id={id} role="listbox" aria-label={t("search.title")} className="min-h-0 flex-1 overflow-y-auto p-2" onClick={onClick}>
              {groups.map(({ kind, shown, more }) => (
                <OptionGroup key={kind} label={t(`search.${kind}`)}>
                  {shown.map((entry) => {
                    const key = keyOf(entry);
                    return <Found key={key} id={optionId(index++)} entry={entry} query={query} isActive={key === active} />;
                  })}
                  {more > 0 && (
                    <OptionRow id={optionId(index++)} isActive={active === moreOf(kind)} className="py-[7px] pl-[37px] text-xs text-muted-foreground">
                      {t("search.more").replace("{n}", String(more))}
                    </OptionRow>
                  )}
                </OptionGroup>
              ))}
            </div>
          )}
          <AlertDialogDescription className={options.length === 0 && isBlank ? "p-4" : "sr-only"}>{t("search.hint")}</AlertDialogDescription>
          {options.length === 0 && !isBlank && !isReading && (
            <EmptyState icon={SearchX} title={t("search.none").replace("{query}", () => query.trim())} description={t("search.noneDesc")} />
          )}
          <div role="status" className={cn("flex shrink-0 flex-col gap-0.5 text-xs", (isReading || failed.length > 0) && "border-t border-border px-4 py-2")}>
            {isReading && <p className="text-muted-foreground">{t("search.reading").replace("{names}", () => unread)}</p>}
            {failed.map(({ names, reason }) => (
              <p key={names} className={SEMANTIC_TONE.warning}>
                {t("search.failed").replace("{names}", () => names).replace("{reason}", () => t(reason))}
              </p>
            ))}
          </div>
          <div className="flex shrink-0 gap-4 border-t border-border px-4 py-2 text-xs text-muted-foreground">
            <span>
              <Kbd variant="keycap">↑</Kbd> <Kbd variant="keycap">↓</Kbd> {t("search.choose")}
            </span>
            <span>
              <Kbd variant="keycap">{ENTER}</Kbd> {t("search.go")}
            </span>
            <span>
              <Kbd variant="keycap">{ESCAPE}</Kbd> {t("search.close")}
            </span>
          </div>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}

/** 一項結果。展開一組可能有上千項，只重畫變了的。 */
const Found = memo(function Found({ id, entry, query, isActive }: { id: string; entry: Entry; query: string; isActive: boolean }) {
  const { kind, project, title } = entry;
  const row = entry.kind === "agent" ? entry.row : null;
  const line = lineOf(entry, query);
  const words = wordsOf(query);
  const Icon = kind === "agent" ? null : ICONS[kind];
  // 代號用等寬字型；手冊的標題與 agent 做的事不是代號。
  const isCode = row ? isCodeName(row) : kind !== "manual";
  return (
    <OptionRow id={id} isActive={isActive} className="flex items-center gap-[11px] px-2.5 py-[7px]">
      <span className="shrink-0 text-muted-foreground">
        {Icon && <Icon aria-hidden="true" className="h-4 w-4" />}
        {row && <AgentIcon agent={row.agent} />}
      </span>
      <span className="flex min-w-0 flex-1 flex-col">
        <span className="flex items-center gap-1.5">
          <span data-title title={title} className={cn("truncate text-[13.5px] font-medium", isCode && "font-mono")}>
            <HighlightText text={title} query={words} />
          </span>{" "}
          {row && <span className="shrink-0 text-xs text-muted-foreground">{row.address}</span>} {row && <RowState row={row} />}
        </span>{" "}
        {line && (
          <span title={line} className="truncate text-xs text-muted-foreground">
            <HighlightText text={line} query={words} />
          </span>
        )}
      </span>{" "}
      <span title={project.path} className="max-w-40 shrink-0 truncate text-xs text-muted-foreground">
        {project.name}
      </span>
    </OptionRow>
  );
});
