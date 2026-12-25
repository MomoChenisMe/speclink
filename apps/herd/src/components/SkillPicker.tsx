import { useEffect, useId, useMemo, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogTitle,
  Button,
  buttonVariants,
  Callout,
  changeStage,
  cn,
  detectPlatform,
  discussionStatusPill,
  Input,
  Kbd,
  modKey,
  SectionHeader,
  STRIP_TRIGGER,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  useI18n,
} from "@speclink/ui";
import { X } from "lucide-react";

import { pickAgent, type AgentList } from "../agents";
import { AgentIcon } from "../agentIcons";
import { useBoard } from "../board";
import type { AgentId, Project } from "../herdState";
import {
  cannotGive,
  fitsAgent,
  mySkillGroups,
  mySkills,
  mySkillText,
  pairOf,
  SKILL_GROUPS,
  usesSkills,
  waysOf,
  workRules,
  type About,
  type Order,
  type Reason,
  type Target,
} from "../panelRules";
import {
  hasSpeclinkSkill,
  inTurns,
  outgoingOf,
  useDeliver,
  useSkillScan,
  type Launcher,
  type Outgoing,
  type PickerRequest,
  type Refusal,
} from "../skillPicker";
import { speclink, type SpeclinkStatus } from "../speclink";
import { isComposing } from "../terminal/keys";
import type { WorkHandle } from "../work";
import { CheckRow } from "./CheckRow";
import { MySkills } from "./MySkills";
import type { GiveText } from "./SendSelection";
import { SkillList } from "./SkillList";
import { InstallSkills, missingText } from "./SkillsMissing";
import { reasonText } from "./StepButton";

/** 跳窗關閉後焦點到哪裡：打開它的地方、新開的 agent、目前的終端機。 */
type FocusTo = "opener" | "opened" | "terminal";

interface SkillPickerProps {
  project: Project;
  request: PickerRequest;
  list: AgentList | null;
  work: WorkHandle;
  launcher: Launcher;
  /** 關掉跳窗，打開這個專案的「AI 工具」，在那裡安裝技能。 */
  onTools: () => void;
  /** 把文字放進主區的 agent 的輸入區。 */
  onGive: GiveText;
  onClose: (focusTo: FocusTo) => void;
}

/** 後面的 U+FE0E 是要文字的樣子；沒有它，內文字型會換成彩色的表情符號。 */
const ENTER = "↩\uFE0E";

/** 勾選的變更或討論。 */
type Ticked = Pick<Target, "kind" | "name">;

const ticksOf = (all: About[]): Ticked[] =>
  all.flatMap(({ change, discussion }) => [
    ...(change ? [{ kind: "change" as const, name: change }] : []),
    ...(discussion ? [{ kind: "discussion" as const, name: discussion }] : []),
  ]);
const isSame = (one: Ticked) => (other: Ticked) => one.kind === other.kind && one.name === other.name;

/** 清單上的那一項：同一件事的做法合成一項。 */
const itemOf = (skill: string) =>
  SKILL_GROUPS.flatMap(({ skills }) => skills).find((one) => one.skill === skill || waysOf(one.skill).includes(skill))!;

/** 每一組標題前的色點，和看板上那個階段的顏色相同。 */
const GROUP_TONE: Record<string, string> = {
  規劃: "bg-stage-discussion",
  實作: "bg-stage-in-progress",
  品質: "bg-status-warning",
  收尾: "bg-stage-ready",
  專案: "bg-muted-foreground",
};

/** 不能做的原因；`target` 是不能做的那一個。 */
interface Refused {
  reason: Reason;
  target?: string;
}
/** 按下按鈕會做的事，或不能按的原因；還在讀取時兩個都沒有。 */
type Planned<Act> = { out: Act } | Refused | null;
/** 要放進輸入區的文字。 */
type Text = { text: string };

/** 一個分頁自己的部分，其他的兩頁共用。 */
interface Page {
  list: ReactNode;
  /** 選中的技能做什麼。 */
  about?: string;
  ways?: ReactNode;
  /** 搭配的對象。 */
  pairing?: ReactNode;
  /** 補充說明是討論的主題，放在搭配的對象上面。 */
  isTopic?: boolean;
  /** 開新的 agent 來做。 */
  opening: Planned<Outgoing>;
  /** 放進主區的 agent 的輸入區。 */
  giving: Planned<Text>;
  /** 專案裡沒有這種 agent 的這個技能。 */
  lacksSkill?: boolean;
  /** 會開幾個。 */
  count?: number;
}

/** 技能跳窗：挑一個技能與搭配的變更或討論，再開新的 agent 來做，或把指令放進主區的 agent 的輸入區。 */
export function SkillPicker({ project, request, list, work, launcher, onTools, onGive, onClose }: SkillPickerProps) {
  const { path, name: projectName } = project;
  const { t } = useI18n();
  const [status, setStatus] = useState<SpeclinkStatus | null>(null);
  const { data, problem } = useBoard(path, 0);
  /** 使用者切換過的分頁；還沒切換過時是 null。 */
  const [tab, setTab] = useState<string | null>(null);
  /** 選中的 Speclink 技能；讀到看板之前可能還不知道，是 null。 */
  const [skill, setSkill] = useState(request.skill ?? null);
  const [ticked, setTicked] = useState<Ticked[]>([]);
  /** 已經照 `request` 先選好。 */
  const [isPreset, setIsPreset] = useState(false);
  /** 「我的技能」選中的那一個，與搜尋的字。 */
  const [ownName, setOwnName] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  /** 還沒選過時是 null，用預設的那一種。 */
  const [picked, setPicked] = useState<AgentId | null>(null);
  const [note, setNote] = useState("");
  const [refusal, setRefusal] = useState<Refusal | null>(null);
  const deliver = useDeliver(project, work, launcher);
  const focusTo = useRef<FocusTo>("opener");

  useEffect(() => {
    // 讀不到時，「我的技能」會說明原因。
    speclink.status(path).then(setStatus, () => setStatus({ state: "none", later: false, tools: [] }));
  }, [path]);

  const isReady = status?.state === "ready";
  /** 斷線時左欄是空的，留著斷線前的。 */
  const lastRows = useRef(project.rows);
  if (work.isLive) lastRows.current = project.rows;
  const currentRows = lastRows.current;
  const coming = work.coming(path);
  const currentRules = useMemo(
    () => (isReady && data ? workRules(data, { path, rows: currentRows }, list, coming) : null),
    // `coming` 每次都是新的陣列；內容沒有變就不重算，打字時才不會一直算。
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [isReady, data, path, currentRows, list, JSON.stringify(coming)],
  );
  const latest = {
    rows: currentRows,
    rules: currentRules,
    batch: work.batch(path),
    isConnected: work.isConnected,
    isLive: work.isLive,
  };
  /** 按下送出那一刻的。送出中照它畫，正在開的那一個才不會被說成別人在做。 */
  const [pressed, setPressed] = useState<typeof latest | null>(null);
  const { rows, rules, batch, isConnected, isLive } = pressed ?? latest;

  if (rules && !isPreset) {
    setIsPreset(true);
    const working = request.agent && rules.aboutOf(request.agent);
    const abouts = working ? [working] : (request.targets ?? []);
    setTicked(ticksOf(abouts));
    // 沒有指定技能時，是這個變更或討論建議的下一步。
    if (skill === null) setSkill((abouts[0] && rules.suggested(abouts[0])) ?? "discuss");
  }

  /** 打開時主區的 agent；主區是別的東西時沒有。跳窗開著時不換，它可能已經結束。 */
  const mine = request.agent && request.agent.agent !== "terminal" ? request.agent : null;
  const live = mine && rows.find(({ address, agent }) => address === mine.address && agent !== "terminal");
  // 同一個終端機可能結束了原本的 agent，改跑另一種。
  const own = (live ?? mine)?.agent;
  // 主區的那一種就算在設定裡隱藏了，也要能選。
  const kinds = (list?.agents ?? []).filter(({ id, installed, hidden, skills }) => installed && skills && (!hidden || id === own));
  const agent = picked ?? (own && usesSkills(own) ? own : (pickAgent(kinds, list?.default ?? null)?.id ?? "claude"));
  /** 現在不能開新的，或不能放進輸入區，和選了哪個技能無關的原因。 */
  const cannotOpen: Reason | null = !isConnected ? { key: "picker.offline" } : !isLive ? { key: "column.reading" } : null;
  const cannotPlace: Reason | null = !isConnected
    ? { key: "side.send.offline" }
    : (cannotOpen ?? (live ? cannotGive(live, agent) : { key: "error.terminalGone" }));
  const scan = useSkillScan(path, status && list ? agent : null);
  const ownSkills = useMemo(() => mySkills(scan?.skills ?? []), [scan]);
  const ownGroups = useMemo(() => mySkillGroups(ownSkills, query), [ownSkills, query]);

  /** 改了內容之後，上次沒有送出的說明就過時了。送出中不能改。 */
  const edit =
    <Args extends unknown[]>(change: (...args: Args) => void) =>
    (...args: Args) => {
      if (pressed) return;
      setRefusal(null);
      change(...args);
    };

  /** 現在能放進輸入區的那一個。 */
  const placeable = !cannotPlace && live ? live : null;
  const pairsOf = (skill: string) => {
    const opens = rules?.targets(skill, { agent, row: null }) ?? [];
    const gives = (placeable && rules?.targets(skill, { agent, row: placeable })) ?? [];
    // 開新的與放到輸入框，有一邊能搭配就能選；都不能時，原因是開新的那一邊的。
    const either = opens.map((one) => (gives.some((other) => !other.reason && isSame(one)(other)) ? { ...one, reason: null } : one));
    return { opens, gives, targets: [...either.filter(({ reason }) => !reason), ...either.filter(({ reason }) => reason)] };
  };
  /** 每個技能現在能搭配幾個；有好幾種做法的，選中時照選的那一種算。 */
  const fits = useMemo(() => {
    const chosen = skill && itemOf(skill).skill;
    const all = SKILL_GROUPS.flatMap(({ skills }) => skills.map(({ skill: one }) => one));
    return new Map(all.map((one) => [one, pairsOf(one === chosen ? skill! : one).targets.filter(({ reason }) => !reason).length]));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [rules, agent, placeable, skill]);

  const speclinkPage = (): Page => {
    const isTicked = (target: Target) => ticked.some(isSame(target));
    const { opens, gives, targets } = skill ? pairsOf(skill) : { opens: [], gives: [], targets: [] };
    const orderFor = (of: Target[], row: typeof live): Order | null =>
      rules && skill ? rules.order(skill, of.filter(isTicked), { agent, row: row ?? null }, note) : null;
    const opening = (): Planned<Outgoing> => {
      const order = orderFor(opens, null);
      if (order?.kind !== "open") return order as Refused | null;
      const out = outgoingOf(order, skill!);
      // 每個專案一次只跑一批，再開一批會蓋掉前一批還沒輪到的。
      const isSecond = out.kind === "open" && inTurns(out.plans).length > 0 && batch && !batch.stopped;
      return isSecond ? { reason: { key: "picker.batchRunning" } } : { out };
    };
    const giving = (): Planned<Text> => {
      const order = orderFor(gives, live);
      return order?.kind === "send" ? { out: order } : (order as Refused | null);
    };
    const toggle = (target: Target) => {
      if (isTicked(target)) return setTicked(ticked.filter((one) => !isSame(target)(one)));
      // 討論一次接續一場。
      setTicked([...(target.kind === "discussion" ? ticked.filter(({ kind }) => kind !== target.kind) : ticked), target]);
    };
    /** 現在的階段與進度。 */
    const noteOf = ({ kind, name }: Target) => {
      if (kind === "discussion") {
        const found = data?.discussions.active.find(({ slug }) => slug === name);
        return found && t(discussionStatusPill(found).labelKey);
      }
      const found = data?.changes.find((one) => one.name === name);
      if (!found) return undefined;
      const { completedTasks, totalTasks } = found;
      return `${t(`stage.${changeStage(found)}`)}${totalTasks ? ` ${completedTasks}/${totalTasks}` : ""}`;
    };
    const item = skill === null ? null : itemOf(skill);
    return {
      list: (
        <SkillList
          autoFocus={tab === null}
          label={t("picker.title")}
          groups={SKILL_GROUPS.map(({ group, skills }) => ({
            label: group,
            tone: GROUP_TONE[group],
            collapsed: group === "專案" ? t("picker.expand").replace("{n}", String(skills.length)) : undefined,
            items: skills.map(({ skill, about }) => {
              const n = fits.get(skill);
              return {
                id: skill,
                name: skill,
                about: n ? t("picker.fits").replace("{about}", about).replace("{n}", String(n)) : about,
                end: n ? <span className="font-mono text-xs text-muted-foreground">{n}</span> : null,
              };
            }),
          }))}
          value={item && item.skill}
          onPick={edit(setSkill)}
        />
      ),
      about: item?.about,
      ways: skill && rules && <Ways skill={skill} onPick={edit(setSkill)} />,
      pairing: (
        <>
          {problem && (
            <Callout role="alert" tone="warning" title={t("board.unreadable")} className="mb-0 mt-2.5">
              {t(problem)}
            </Callout>
          )}
          {!data && !problem && <p className="mt-2.5 text-muted-foreground">{t("column.reading")}</p>}
          {skill && rules && <Targets skill={skill} targets={targets} noteOf={noteOf} ticked={ticked} onToggle={edit(toggle)} />}
        </>
      ),
      isTopic: skill === "discuss",
      opening: opening(),
      giving: giving(),
      lacksSkill: skill !== null && status !== null && scan !== null && !scan.problem && fitsAgent(skill, agent) && !hasSpeclinkSkill(scan, status, agent, skill),
      count: targets.filter(isTicked).length,
    };
  };

  const ownPage = (): Page => {
    // 只能送出看得到的。
    const chosen = ownGroups.flatMap(({ skills }) => skills).find(({ name }) => name === ownName);
    const giving: Planned<Text> = chosen ? { out: { text: mySkillText(chosen.name, note, agent) } } : { reason: { key: "picker.chooseSkill" } };
    const opening = (): Planned<Outgoing> => {
      if (kinds.length === 0) return { reason: { key: list ? "install.title" : "column.reading" } };
      return "out" in giving ? { out: { kind: "own", agent, ...giving.out } } : giving;
    };
    const search = (next: string) => {
      setQuery(next);
      // 選好的被濾掉時，改選找到的第一個。
      const names = mySkillGroups(ownSkills, next).flatMap(({ skills }) => skills.map(({ name }) => name));
      if (ownName === null || !names.includes(ownName)) setOwnName(names[0] ?? null);
    };
    return {
      list: (
        <MySkills
          agent={t(`agent.${agent}`)}
          scan={scan}
          isEmpty={ownSkills.length === 0}
          groups={ownGroups}
          query={query}
          onSearch={edit(search)}
          value={ownName}
          onPick={edit(setOwnName)}
          autoFocus={!isReady && !picked}
        />
      ),
      about: chosen?.about,
      opening: opening(),
      giving,
    };
  };

  const isOwn = status !== null && (!isReady || tab === "mine");
  const page = isOwn ? ownPage() : speclinkPage();
  const opening = cannotOpen ? { reason: cannotOpen } : page.opening;
  const giving = cannotPlace ? { reason: cannotPlace } : page.giving;
  const outOf = <Act,>(planned: Planned<Act>) => (planned && "out" in planned && !page.lacksSkill ? planned.out : null);
  const out = outOf(opening);
  const given = mine && outOf(giving);
  const texts = out ? (out.kind === "open" ? out.plans.map(({ text }) => text) : [out.text]) : given ? [given.text] : [];

  const close = (to: FocusTo) => {
    focusTo.current = to;
    onClose(to);
  };
  const open = async () => {
    if (!out || pressed) return;
    setPressed(latest);
    setRefusal(null);
    const refused = await deliver(out);
    if (!refused) return close(out.kind === "own" || out.follow ? "opened" : "opener");
    setPressed(null);
    setRefusal(refused);
    // 已經開的不再勾著，再按一次就是把剩下的開完。
    if (out.kind === "open") setTicked(ticksOf(refused.left.map(({ work }) => work)));
  };
  const give = () => {
    if (!given || pressed) return;
    const refused = onGive(mine.address, given.text);
    if (refused) return setRefusal({ title: refused, left: [] });
    close("terminal");
  };

  const platform = detectPlatform();
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== "Enter") return;
    // 選字的 Enter 不算；按住不放的只算第一下，打開跳窗的那一下可能還按著。
    if (event.repeat || isComposing(event.nativeEvent)) return event.preventDefault();
    const { metaKey, ctrlKey, shiftKey, altKey } = event;
    const [mod, other] = platform === "macos" ? [metaKey, ctrlKey] : [ctrlKey, metaKey];
    if (other || shiftKey || altKey) return;
    // 按鈕與勾選框上的 Enter 是它自己的動作。
    if (!mod && (event.target as Element).closest("button")) return;
    event.preventDefault();
    if (mod) void open();
    else give();
  };

  const { count = 1 } = page;
  const whyId = useId();
  const whyOf = (planned: Planned<unknown>) =>
    planned && "reason" in planned ? { target: planned.target, text: reasonText(planned.reason, t) } : null;
  const whyGive = mine && whyOf(giving);
  const whyOpen = whyOf(opening);
  const isSameWhy = whyGive !== null && whyGive.text === whyOpen?.text && whyGive.target === whyOpen.target;
  /** 不能按的原因，由左到右；兩顆的原因相同時只寫一次。`button` 是哪一顆，只有一顆或相同時不寫。 */
  const whys = [
    ...(whyGive && !isSameWhy ? [{ id: `${whyId}-give`, button: t("picker.give"), ...whyGive }] : []),
    ...(whyOpen ? [{ id: `${whyId}-open`, button: mine && !isSameWhy ? t("work.openNew") : null, ...whyOpen }] : []),
  ];

  const noteField = (
    <Input
      autoComplete="off"
      aria-label={t("picker.note")}
      placeholder={t(page.isTopic ? "picker.noteTopic" : "picker.noteOptional")}
      value={note}
      onChange={({ target }) => edit(setNote)(target.value)}
      className="mt-2.5 h-[34px] text-[13px]"
    />
  );

  return (
    <AlertDialog open onOpenChange={() => !pressed && close("opener")}>
      <AlertDialogContent
        className="h-[min(620px,calc(100vh-2rem))] w-[720px] gap-0 overflow-hidden p-0 text-[13px]"
        onOpenAutoFocus={(event) => {
          // 清單出現之後會自己取得焦點，這之前先留在跳窗裡。
          event.preventDefault();
          (event.currentTarget as HTMLElement).focus();
        }}
        onEscapeKeyDown={(event) => isComposing(event) && event.preventDefault()}
        onCloseAutoFocus={(event) => {
          event.preventDefault();
          // 其他兩種由終端機自己取得焦點。
          if (focusTo.current === "opener") request.restoreFocus();
        }}
        onKeyDown={onKeyDown}
      >
        <AlertDialogTitle className="sr-only">{t("picker.title")}</AlertDialogTitle>
        <AlertDialogDescription className="sr-only">{projectName}</AlertDialogDescription>
        <Tabs value={isOwn ? "mine" : "speclink"} onValueChange={edit(setTab)} className="flex min-h-0 flex-1 flex-col">
          <TabsList
            variant="strip"
            className="h-[46px] shrink-0 px-2.5 py-0"
            actions={
              <>
                {kinds.length > 0 && <Kinds kinds={kinds.map(({ id }) => id)} value={agent} onPick={edit(setPicked)} />}
                <Button
                  type="button"
                  variant="subtle"
                  size="icon-sm"
                  aria-label={t("picker.close")}
                  title={t("picker.closeHint")}
                  disabled={pressed !== null}
                  onClick={() => close("opener")}
                >
                  <X aria-hidden="true" className="h-4 w-4" />
                </Button>
              </>
            }
          >
            {(!status || isReady) && <TabsTrigger value="speclink">Speclink</TabsTrigger>}
            <TabsTrigger value="mine">
              {t("picker.mine")}
              {scan && !scan.problem && <span className="text-[11.5px]"> {ownSkills.length}</span>}
            </TabsTrigger>
          </TabsList>
          <TabsContent value={isOwn ? "mine" : "speclink"} className="flex min-h-0 flex-1">
            {status ? (
              <>
                <div className="flex min-h-0 w-[210px] shrink-0 flex-col border-r border-border">{page.list}</div>
                <div className="min-h-0 min-w-0 flex-1 overflow-y-auto px-4 py-3">
                  {page.about && <p className="text-muted-foreground">{page.about}</p>}
                  {page.ways}
                  {page.isTopic && noteField}
                  {page.pairing}
                  {!page.isTopic && noteField}
                  {page.lacksSkill && (
                    <Callout role="status" tone="warning" title={missingText(projectName, agent, t)} className="mb-0 mt-3">
                      <InstallSkills agent={agent} onTools={onTools} />
                    </Callout>
                  )}
                </div>
              </>
            ) : (
              <p className="p-4 text-muted-foreground">{t("column.reading")}</p>
            )}
          </TabsContent>
        </Tabs>
        <div className="flex shrink-0 flex-col gap-[9px] border-t border-border px-3.5 py-2.5">
          {texts.length > 0 && (
            // 最多三行，再多的捲動。
            <ul aria-label={t("picker.outgoing")} className="max-h-12 overflow-y-auto font-mono text-xs">
              {texts.map((text) => (
                <li key={text} className="break-words">
                  {text}
                </li>
              ))}
            </ul>
          )}
          <div role="status" className="flex flex-col gap-1 text-xs text-muted-foreground empty:-mt-[9px]">
            {whys.map(({ id, button, target, text }) => (
              <p key={id}>
                {button && <span className="mr-2 font-medium text-foreground">{button}</span>}
                <span id={id}>
                  {target && <span className="font-mono">{target}：</span>}
                  {text}
                </span>
              </p>
            ))}
          </div>
          {refusal && <NotSent refusal={refusal} project={projectName} onTools={onTools} />}
          <div className="flex justify-end gap-2">
            {mine && (
              <Button
                type="button"
                variant="outline"
                size="toolbar"
                disabled={!given || pressed !== null}
                aria-describedby={whyGive ? `${whyId}-${isSameWhy ? "open" : "give"}` : undefined}
                onClick={give}
              >
                {t("picker.give")} <Kbd variant="inherit" className="font-sans">{ENTER}</Kbd>
              </Button>
            )}
            <Button
              type="button"
              size="toolbar"
              disabled={!out || pressed !== null}
              aria-describedby={whyOpen ? `${whyId}-open` : undefined}
              onClick={() => void open()}
            >
              {pressed ? t("card.sending") : count > 1 ? t("picker.openMany").replace("{n}", String(count)) : t("picker.open")}{" "}
              <Kbd variant="inherit" className="font-sans">{modKey(platform)}{ENTER}</Kbd>
            </Button>
          </div>
        </div>
      </AlertDialogContent>
    </AlertDialog>
  );
}

interface ChoiceProps {
  /** 沒選到與選到（`data-state="active"`）的樣子。 */
  look: string;
  group: string;
  checked: boolean;
  onPick: () => void;
  children: ReactNode;
}

/** 並排單選的一項；方向鍵由瀏覽器處理。 */
function Choice({ look, group, checked, onPick, children }: ChoiceProps) {
  return (
    <label
      data-state={checked ? "active" : "inactive"}
      className={cn(look, "relative has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-ring")}
    >
      <input type="radio" name={group} checked={checked} onChange={onPick} className="sr-only" />
      {children}
    </label>
  );
}

function Ways({ skill, onPick }: { skill: string; onPick: (skill: string) => void }) {
  const { t } = useI18n();
  const group = useId();
  const ways = waysOf(itemOf(skill).skill);
  if (ways.length === 0) return null;
  return (
    <div role="radiogroup" aria-label={t("picker.ways")} className="mt-2 flex flex-wrap gap-1.5">
      {ways.map((way) => (
        <Choice
          key={way}
          look={buttonVariants({ variant: "choice", size: "sm" })}
          group={group}
          checked={way === skill}
          onPick={() => onPick(way)}
        >
          {t(`picker.way.${way}`)}
        </Choice>
      ))}
    </div>
  );
}

interface TargetsProps {
  skill: string;
  targets: Target[];
  /** 能選的右邊寫什麼。 */
  noteOf: (target: Target) => string | undefined;
  ticked: Ticked[];
  onToggle: (target: Target) => void;
}

/** 搭配的變更或討論；不能用的沒有勾選框。已經勾了的，後來不能選時還可以取消。 */
function Targets({ skill, targets, noteOf, ticked, onToggle }: TargetsProps) {
  const { t } = useI18n();
  const id = useId();
  const pair = pairOf(skill);
  if (!pair) return null;
  const isChange = pair === "change";
  const row = "-mx-2 min-h-[34px] gap-[9px] py-0";
  return (
    <div role="group" aria-labelledby={id} className="mt-3.5">
      <div id={id}>
        <SectionHeader label={t(isChange ? "picker.changes" : "picker.discussions")} className="mb-1.5" />
      </div>
      {targets.length === 0 && <p className="text-muted-foreground">{t(isChange ? "picker.noChanges" : "picker.noDiscussions")}</p>}
      {targets.map((target, index) => {
        const { name, topic, reason } = target;
        const isTicked = ticked.some(isSame(target));
        const noteId = `${id}-${index}`;
        const content = (
          <>
            <span title={topic ?? name} className="min-w-0 truncate font-mono text-[12.5px] font-medium">
              {name}
            </span>
            <span id={noteId} className={cn("ml-auto shrink-0 text-right text-xs text-muted-foreground", reason && "max-w-1/2")}>
              {reason ? reasonText(reason, t) : noteOf(target)}
            </span>
          </>
        );
        if (reason && !isTicked) {
          return (
            <div key={name} className={cn("flex items-center px-2 text-muted-foreground", row)}>
              <span className="w-4 shrink-0" />
              {content}
            </div>
          );
        }
        return (
          <CheckRow key={name} label={name} describedBy={noteId} checked={isTicked} onChange={() => onToggle(target)} className={row}>
            {content}
          </CheckRow>
        );
      })}
    </div>
  );
}

/** 給哪一種 agent；和左邊的分頁同一種樣子。 */
function Kinds({ kinds, value, onPick }: { kinds: AgentId[]; value: AgentId; onPick: (agent: AgentId) => void }) {
  const { t } = useI18n();
  const id = useId();
  return (
    <div role="radiogroup" aria-labelledby={id} className="flex items-center gap-1">
      <span id={id} className="pr-1 text-muted-foreground">
        {t("picker.to")}
      </span>
      {kinds.map((agent) => (
        <Choice key={agent} look={STRIP_TRIGGER} group={id} checked={value === agent} onPick={() => onPick(agent)}>
          <span aria-hidden="true" className="flex">
            <AgentIcon agent={agent} />
          </span>
          {t(`agent.${agent}`)}
        </Choice>
      ))}
    </div>
  );
}

/** 沒有放進輸入區，或沒有全部開起來：是哪一個、為什麼，與還沒開的。 */
function NotSent({ refusal: { title, reason, missing, left }, project, onTools }: { refusal: Refusal; project: string; onTools: () => void }) {
  const { t } = useI18n();
  const rest = left.slice(1).map(({ work }) => work.change);
  return (
    <Callout role="alert" tone="caution" title={title} className="my-0">
      {reason && <p>{reason}</p>}
      {missing && (
        <>
          <p>{missingText(project, missing, t)}</p>
          <InstallSkills agent={missing} onTools={onTools} />
        </>
      )}
      {rest.length > 0 && <p>{t("picker.rest").replace("{names}", rest.join("、"))}</p>}
    </Callout>
  );
}
