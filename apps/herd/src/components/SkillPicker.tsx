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
  STAGE_BAR,
  STRIP_TRIGGER,
  Tabs,
  TabsContent,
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
  cannotOpen,
  fitsAgent,
  mySkillGroups,
  mySkills,
  mySkillText,
  pairOf,
  SKILL_GROUPS,
  usesSkills,
  waysOf,
  withSkills,
  workRules,
  type About,
  type Reason,
  type Target,
} from "../panelRules";
import { ENTER } from "../shortcuts";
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
import { CheckRow, PlainRow } from "./CheckRow";
import { MySkills } from "./MySkills";
import type { GiveText } from "./SendSelection";
import { SkillList } from "./SkillList";
import { InstallSkills, missingText } from "./SkillsMissing";
import { reasonText } from "./StepButton";
import { TopTabs } from "./TopTabs";

/** 跳窗關閉後焦點到哪裡：打開它的地方、新開的 agent、目前的終端機。 */
type FocusTo = "opener" | "opened" | "terminal";

interface SkillPickerProps {
  project: Project;
  request: PickerRequest;
  list: AgentList | null;
  work: WorkHandle;
  launcher: Launcher;
  /** 這個終端機還在執行，不論它在哪個專案、在不在清單上。 */
  isRunning: (address: string) => boolean;
  /** 關掉跳窗，打開這個專案的「AI 工具」，在那裡安裝技能。 */
  onTools: () => void;
  /** 把文字放進主區的 agent 的輸入區。 */
  onGive: GiveText;
  onClose: (focusTo: FocusTo) => void;
}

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

/** 每一組標題前的色點，實作與收尾和看板上那兩欄同色；`isFolded` 是沒有選到時收成一行。 */
const GROUP_LOOK: Record<string, { tone: string; isFolded?: true }> = {
  規劃: { tone: "bg-stage-discussion" },
  實作: { tone: STAGE_BAR["in-progress"] },
  品質: { tone: "bg-status-warning" },
  收尾: { tone: STAGE_BAR.ready },
  專案: { tone: "bg-muted-foreground", isFolded: true },
};

/** 按鈕不能按的原因；`target` 是不能做的那一個。 */
interface Unavailable {
  reason: Reason;
  target?: string;
}
/** 按下按鈕會做的事，或不能按的原因；還在讀取時兩個都沒有。 */
type Planned<Act> = { out: Act } | Unavailable | null;
/** 要放進輸入區的那一行。 */
type GivenLine = { text: string };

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
  giving: Planned<GivenLine>;
  /** 專案裡沒有這種 agent 的這個技能。 */
  lacksSkill?: boolean;
  /** 會開幾個。 */
  count?: number;
}

/** 技能跳窗：挑一個技能與搭配的變更或討論，再開新的 agent 來做，或把指令放進主區的 agent 的輸入區。 */
export function SkillPicker({ project, request, list, work, launcher, isRunning, onTools, onGive, onClose }: SkillPickerProps) {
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
  const shown = request.agent && request.agent.agent !== "terminal" ? request.agent : null;
  /** 它現在的那一列；結束了就沒有。 */
  const shownNow = shown && rows.find(({ address, agent }) => address === shown.address && agent !== "terminal");
  // 同一個終端機可能結束了原本的 agent，改跑另一種。
  const shownKind = (shownNow ?? shown)?.agent;
  // 主區的那一種就算在設定裡隱藏了，也要能選。
  const kinds = list ? withSkills(list, shownKind) : [];
  const agent = picked ?? (shownKind && usesSkills(shownKind) ? shownKind : (pickAgent(kinds, list?.default ?? null)?.id ?? "claude"));
  /** 不能開新的，和選了哪個技能無關的原因。 */
  const whyNotOpen = (): Reason | null => {
    if (!isConnected) return { key: "picker.offline" };
    if (!isLive) return { key: "column.reading" };
    return cannotOpen(list, agent, shownKind);
  };
  /** 不能放進輸入區，和選了哪個技能無關的原因。 */
  const whyNotGive = (): Reason | null => {
    if (!isConnected) return { key: "side.send.offline" };
    if (!isLive) return { key: "column.reading" };
    if (shownNow) return cannotGive(shownNow, agent);
    // 換到別的專案或清單以外的還在執行，不能說它已經結束。
    const hasLeft = shown && !rows.some(({ address }) => address === shown.address) && isRunning(shown.address);
    return hasLeft ? { key: "picker.away", name: shown.address } : { key: "error.terminalGone" };
  };
  const [notOpen, notGive] = [whyNotOpen(), whyNotGive()];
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

  /** 現在能收指令的那一個。 */
  const receiver = !notGive && shownNow ? shownNow : null;
  /** 每個技能能搭配的；有好幾種做法的，選中時照選的那一種算。隨看板的資料重算，打字時不重算。 */
  const choices = useMemo(() => {
    const choicesOf = (name: string) => {
      const opens = rules?.targets(name, { agent, row: null }) ?? [];
      const gives = (receiver && rules?.targets(name, { agent, row: receiver })) ?? [];
      // 開新的與放到輸入框，有一邊能搭配就能選；都不能時，原因是開新的那一邊的。
      const either = opens.map((one) => (gives.some((other) => !other.reason && isSame(one)(other)) ? { ...one, reason: null } : one));
      return { opens, gives, targets: [...either.filter(({ reason }) => !reason), ...either.filter(({ reason }) => reason)] };
    };
    const chosen = skill && itemOf(skill).skill;
    const items = SKILL_GROUPS.flatMap(({ skills }) => skills);
    return new Map(items.map((item) => [item.skill, choicesOf(item.skill === chosen ? skill! : item.skill)]));
  }, [rules, agent, receiver, skill]);

  const speclinkPage = (): Page => {
    const isTicked = (target: Target) => ticked.some(isSame(target));
    const item = skill === null ? null : itemOf(skill);
    const { opens, gives, targets } = item ? choices.get(item.skill)! : { opens: [], gives: [], targets: [] };
    const opening = (): Planned<Outgoing> => {
      if (!rules || !skill) return null;
      const order = rules.order(skill, opens.filter(isTicked), { agent, row: null }, note);
      if (order.kind === "none") return order;
      // 每個專案一次只跑一批，再開一批會蓋掉前一批還沒輪到的。
      const isSecond = inTurns(order.plans).length > 0 && batch && !batch.stopped;
      return isSecond ? { reason: { key: "picker.batchRunning" } } : { out: outgoingOf(order, skill) };
    };
    const giving = (): Planned<GivenLine> => {
      if (!rules || !skill || !receiver) return null;
      // 開新的由後端檢查有沒有這個技能；放進輸入區的只有這裡檢查。
      if (!scan) return { reason: { key: "column.reading" } };
      if (scan.problem) return { reason: { key: "mine.unreadable", agent } };
      const order = rules.order(skill, gives.filter(isTicked), { agent, row: receiver }, note);
      return order.kind === "none" ? order : { out: order };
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
    return {
      list: (
        <SkillList
          autoFocus={tab === null}
          label={t("picker.title")}
          groups={SKILL_GROUPS.map(({ group, skills }) => ({
            label: group,
            tone: GROUP_LOOK[group].tone,
            collapsed: GROUP_LOOK[group].isFolded && t("picker.expand").replace("{n}", String(skills.length)),
            items: skills.map(({ skill, about }) => {
              const n = choices.get(skill)!.targets.filter(({ reason }) => !reason).length;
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
    const line = chosen && { text: mySkillText(chosen.name, note, agent) };
    const unchosen = { reason: { key: "picker.chooseSkill" } };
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
      opening: line ? { out: { kind: "own", agent, ...line } } : unchosen,
      giving: line ? { out: line } : unchosen,
    };
  };

  const isOwn = status !== null && (!isReady || tab === "mine");
  const page = isOwn ? ownPage() : speclinkPage();
  const opening = notOpen ? { reason: notOpen } : page.opening;
  const giving = notGive ? { reason: notGive } : page.giving;
  const outOf = <Act,>(planned: Planned<Act>) => (planned && "out" in planned && !page.lacksSkill ? planned.out : null);
  const out = outOf(opening);
  const given = shown && outOf(giving);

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
    const refused = onGive(shown.address, given.text);
    if (refused) return setRefusal({ title: refused.text, left: [] });
    close("terminal");
  };

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== "Enter") return;
    // 選字的 Enter 不算；按住不放的只算第一下，打開跳窗的那一下可能還按著。
    if (event.repeat || isComposing(event.nativeEvent)) return event.preventDefault();
    const { metaKey, ctrlKey, shiftKey, altKey } = event;
    const [mod, other] = detectPlatform() === "macos" ? [metaKey, ctrlKey] : [ctrlKey, metaKey];
    if (other || shiftKey || altKey) return;
    // 按鈕與勾選框上的 Enter 是它自己的動作。
    if (!mod && (event.target as Element).closest("button")) return;
    event.preventDefault();
    if (mod) void open();
    else give();
  };

  const whyOf = (planned: Planned<unknown>): Why =>
    planned && "reason" in planned ? { target: planned.target, text: reasonText(planned.reason, t) } : null;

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
          <TopTabs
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
            <TabsTrigger value="mine" count={scan && !scan.problem ? ownSkills.length : undefined}>
              {t("picker.mine")}
            </TabsTrigger>
          </TopTabs>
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
        <Actions
          out={out}
          given={given}
          whyOpen={whyOf(opening)}
          whyGive={shown && whyOf(giving)}
          count={page.count ?? 1}
          canGive={shown !== null}
          isSending={pressed !== null}
          onOpen={() => void open()}
          onGive={give}
        >
          {refusal && <NotSent refusal={refusal} project={projectName} onTools={onTools} />}
        </Actions>
      </AlertDialogContent>
    </AlertDialog>
  );
}

/** 一顆按鈕不能按的原因；`target` 是不能做的那一個。 */
type Why = { target?: string; text: string } | null;

interface ActionsProps {
  /** 按下去會做的事；不能按時是 null。 */
  out: Outgoing | null;
  given: GivenLine | null;
  whyOpen: Why;
  whyGive: Why;
  /** 會開幾個。 */
  count: number;
  /** 主區是 agent，有「放到輸入框」。 */
  canGive: boolean;
  isSending: boolean;
  onOpen: () => void;
  onGive: () => void;
  /** 沒有做到的說明，寫在按鈕上面。 */
  children: ReactNode;
}

/** 最下面的一塊：會送出的文字、不能按的原因與兩顆按鈕。 */
function Actions({ out, given, whyOpen, whyGive, count, canGive, isSending, onOpen, onGive, children }: ActionsProps) {
  const { t } = useI18n();
  const id = useId();
  const texts = out ? (out.kind === "open" ? out.plans.map(({ text }) => text) : [out.text]) : given ? [given.text] : [];
  const isSameWhy = whyGive !== null && whyGive.text === whyOpen?.text && whyGive.target === whyOpen.target;
  /** 由左到右；兩顆的原因相同時只寫一次。`button` 是哪一顆，只有一顆或相同時不寫。 */
  const whys = [
    ...(whyGive && !isSameWhy ? [{ id: `${id}-give`, button: t("picker.give"), ...whyGive }] : []),
    ...(whyOpen ? [{ id: `${id}-open`, button: canGive && !isSameWhy ? t("work.openNew") : null, ...whyOpen }] : []),
  ];
  return (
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
      {children}
      <div className="flex justify-end gap-2">
        {canGive && (
          <Button
            type="button"
            variant="outline"
            size="toolbar"
            disabled={!given || isSending}
            aria-describedby={whyGive ? `${id}-${isSameWhy ? "open" : "give"}` : undefined}
            onClick={onGive}
          >
            {t("picker.give")} <Kbd variant="inherit" plain>{ENTER}</Kbd>
          </Button>
        )}
        <Button
          type="button"
          size="toolbar"
          disabled={!out || isSending}
          aria-describedby={whyOpen ? `${id}-open` : undefined}
          onClick={onOpen}
        >
          {isSending ? t("card.sending") : count > 1 ? t("picker.openMany").replace("{n}", String(count)) : t("picker.open")}{" "}
          <Kbd variant="inherit" plain>{modKey(detectPlatform())}{ENTER}</Kbd>
        </Button>
      </div>
    </div>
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
            <PlainRow key={name} className={row}>
              {content}
            </PlainRow>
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
