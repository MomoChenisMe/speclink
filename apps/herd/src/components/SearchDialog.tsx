import { memo, useEffect, useId, useMemo, useRef, useState, type KeyboardEvent, type MouseEvent } from "react";
import { Archive, BookOpen, FileText, GitBranch, MessagesSquare, Search, SearchX, X } from "lucide-react";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogTitle,
  cn,
  EmptyState,
  Input,
  SectionHeader,
  SEMANTIC_TONE,
  useI18n,
} from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Project } from "../herdState";
import { entriesOf, lineOf, match, type Entry, type Kind, type Listings } from "../search";
import { isComposing } from "../terminal/keys";
import { RowState } from "./TerminalRow";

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
  const id = useId();
  const input = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  /** 使用者展開的那幾組。 */
  const [expanded, setExpanded] = useState<Kind[]>([]);
  const [active, setActive] = useState<string | null>(null);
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
  const at = options.findIndex(({ key }) => key === active);
  if (at < 0 && options.length > 0) setActive(options[0].key);
  const optionId = (index: number) => `${id}-${index}`;
  const activeId = at < 0 ? undefined : optionId(at);
  useEffect(() => {
    if (activeId) document.getElementById(activeId)?.scrollIntoView?.({ block: "nearest" });
  }, [activeId, query]);

  const onKeyDown = (event: KeyboardEvent) => {
    if (isComposing(event.nativeEvent) || options.length === 0) return;
    if (event.key === "Enter") {
      event.preventDefault();
      // 按「搜尋」的那一下可能還按著。
      if (!event.repeat) options[at].choose();
      return;
    }
    const next = { ArrowDown: at + 1, ArrowUp: at - 1 }[event.key as "ArrowDown"];
    if (next === undefined) return;
    event.preventDefault();
    if (options[next]) setActive(options[next].key);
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
    <AlertDialog open onOpenChange={onClose}>
      <AlertDialogContent
        data-shortcut="search"
        className="top-[10vh] max-h-[80vh] w-[640px] translate-y-0 gap-0 p-0 text-[13px]"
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
        <div className="flex shrink-0 items-center gap-2 border-b border-border p-3">
          <Search aria-hidden="true" className="h-4 w-4 shrink-0 text-muted-foreground" />
          <Input
            ref={input}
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
          <AlertDialogCancel aria-label={t("search.close")} className="h-7 w-7 shrink-0 p-0">
            <X aria-hidden="true" className="h-4 w-4" />
          </AlertDialogCancel>
        </div>
        {options.length > 0 && (
          <div
            id={id}
            role="listbox"
            aria-label={t("search.title")}
            className="min-h-0 flex-1 overflow-y-auto p-2"
            // 焦點留在輸入框。
            onMouseDown={(event) => event.preventDefault()}
            onClick={onClick}
          >
            {groups.map(({ kind, shown, more }) => (
              <div key={kind} role="group" aria-label={t(`search.${kind}`)} className="pb-2 last:pb-0">
                <div aria-hidden="true">
                  <SectionHeader label={t(`search.${kind}`)} className="px-2 py-1" />
                </div>
                {shown.map((entry) => {
                  const key = keyOf(entry);
                  return <Option key={key} id={optionId(index++)} entry={entry} query={query} isActive={key === active} />;
                })}
                {more > 0 && (
                  <div
                    id={optionId(index++)}
                    role="option"
                    aria-selected={active === moreOf(kind)}
                    className={cn("rounded-lg px-2 py-1 pl-8 text-xs text-muted-foreground", tint(active === moreOf(kind)))}
                  >
                    {t("search.more").replace("{n}", String(more))}
                  </div>
                )}
              </div>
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
      </AlertDialogContent>
    </AlertDialog>
  );
}

const tint = (isActive: boolean) => (isActive ? "bg-primary/12" : "hover:bg-foreground/5");

/** 一項結果。展開一組可能有上千項，只重畫變了的。 */
const Option = memo(function Option({ id, entry, query, isActive }: { id: string; entry: Entry; query: string; isActive: boolean }) {
  const { kind, project, title, row } = entry;
  const line = lineOf(entry, query);
  const Icon = kind === "agent" ? null : ICONS[kind];
  // 代號用等寬字型；agent 自己取的名稱與手冊的標題不是代號。
  const isCode = row ? row.name.kind === "speclink" : kind !== "manual";
  return (
    <div id={id} role="option" aria-selected={isActive} className={cn("flex gap-2 rounded-lg px-2 py-1", tint(isActive))}>
      <span className="mt-0.5 shrink-0 text-muted-foreground">
        {Icon ? <Icon aria-hidden="true" className="h-4 w-4" /> : <AgentIcon agent={row!.agent} />}
      </span>
      <span className="flex min-w-0 flex-1 flex-col">
        <span className="flex items-center gap-1.5">
          <span data-title title={title} className={cn("truncate", isCode && "font-mono", isActive && "font-medium text-primary")}>
            {title}
          </span>{" "}
          {row && <span className="shrink-0 text-xs text-muted-foreground">{row.address}</span>}{" "}
          {row && <RowState row={row} />}{" "}
          <span title={project.path} className="ml-auto max-w-40 shrink-0 truncate pl-2 text-xs text-muted-foreground">
            {project.name}
          </span>
        </span>{" "}
        {line && (
          <span title={line} className="truncate text-xs text-muted-foreground">
            {line}
          </span>
        )}
      </span>
    </div>
  );
});
