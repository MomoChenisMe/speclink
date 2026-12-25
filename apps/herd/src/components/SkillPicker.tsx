import { useEffect, useId, useMemo, useRef, useState, type FormEvent, type ReactNode } from "react";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  Callout,
  Input,
  SectionHeader,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  useI18n,
} from "@speclink/ui";

import { pickAgent, type AgentList } from "../agents";
import { AgentIcon } from "../agentIcons";
import { useBoard } from "../board";
import type { Project, Row } from "../herdState";
import {
  cannotTake,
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
  type Recipient,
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
import { SkillList } from "./SkillList";
import { InstallSkills, missingText } from "./SkillsMissing";
import { reasonText } from "./StepButton";
import { RowName, RowState, stepText } from "./TerminalRow";

interface SkillPickerProps {
  project: Project;
  request: PickerRequest;
  list: AgentList | null;
  work: WorkHandle;
  launcher: Launcher;
  /** 關掉跳窗，打開這個專案的「AI 工具」，在那裡安裝技能。 */
  onTools: () => void;
  /** `isEntering` 是主區正要換到新開的 agent。 */
  onClose: (isEntering: boolean) => void;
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

/** 會做的事，或不能送出的原因；還在讀取時兩個都沒有。`target` 是不能做的那一個。 */
type Planned = { out: Outgoing } | { reason: Reason; target?: string } | null;

/** 一個分頁自己的部分，其他的兩頁共用。 */
interface Page {
  list: ReactNode;
  /** 選中的技能。 */
  chosen?: { name: string; about: string } | null;
  /** 做法與搭配的對象。 */
  pairing?: ReactNode;
  planned: Planned;
  /** 專案裡沒有這種 agent 的這個技能。 */
  lacksSkill?: boolean;
  /** 開新的時，會開幾個。 */
  count?: number;
}

/** 技能跳窗：挑一個技能、搭配的變更或討論，以及要交給誰。 */
export function SkillPicker({ project, request, list, work, launcher, onTools, onClose }: SkillPickerProps) {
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
  const [to, setTo] = useState<Recipient | null>(null);
  const [note, setNote] = useState("");
  const [refusal, setRefusal] = useState<Refusal | null>(null);
  const deliver = useDeliver(project, work, launcher);
  const entering = useRef(false);

  useEffect(() => {
    // 讀不到時，「我的技能」會說明原因。
    speclink.status(path).then(setStatus, () => setStatus({ state: "none", later: false, tools: [] }));
  }, [path]);

  const isReady = status?.state === "ready";
  /** 斷線時左欄是空的，留著斷線前的。 */
  const lastRows = useRef(project.rows);
  if (work.isLive) lastRows.current = project.rows;
  const latest = {
    rows: lastRows.current,
    rules: isReady && data ? workRules(data, { path, rows: lastRows.current }, list, work.coming(path)) : null,
    /** 現有的那一個現在不能收的原因。 */
    cannotUse: (row: Row): Reason | null =>
      cannotTake(row) ?? (work.isSent(row.address) ? { key: "work.justSent", name: row.address } : null),
    batch: work.batch(path),
    isConnected: work.isConnected,
    isLive: work.isLive,
  };
  /** 按下送出那一刻的。送出中照它畫，正在開的那一個才不會被說成別人在做。 */
  const [pressed, setPressed] = useState<typeof latest | null>(null);
  const { rows, rules, cannotUse, batch, isConnected, isLive } = pressed ?? latest;

  if (rules && !isPreset) {
    setIsPreset(true);
    const working = request.agent && rules.aboutOf(request.agent);
    const abouts = working ? [working] : (request.targets ?? []);
    setTicked(ticksOf(abouts));
    // 沒有指定技能時，是這個變更或討論建議的下一步。
    if (skill === null) setSkill((abouts[0] && rules.suggested(abouts[0])) ?? "discuss");
  }

  const usable = list ? withSkills(list) : [];
  const picked = to?.row ?? null;
  const live = picked && rows.find(({ address, agent }) => address === picked.address && agent !== "terminal");
  // 同一個終端機可能結束了原本的 agent，改跑另一種。
  const agent = live && usesSkills(live.agent) ? live.agent : (to?.agent ?? pickAgent(usable, list?.default ?? null)?.id ?? "claude");
  const recipient: Recipient = { agent, row: live ?? picked };
  const scan = useSkillScan(path, status && (picked || list) ? agent : null);
  const own = useMemo(() => mySkills(scan?.skills ?? []), [scan]);
  const ownGroups = useMemo(() => mySkillGroups(own, query), [own, query]);

  /** 改了內容之後，上次沒有送出的說明就過時了。送出中不能改。 */
  const edit =
    <Args extends unknown[]>(change: (...args: Args) => void) =>
    (...args: Args) => {
      if (pressed) return;
      setRefusal(null);
      change(...args);
    };

  const speclinkPage = (): Page => {
    const targets = (skill && rules?.targets(skill, recipient)) || [];
    const chosen = targets.filter((one) => ticked.some(isSame(one)));
    const plan = (): Planned => {
      if (!rules || !skill) return null;
      const order = rules.order(skill, chosen, recipient, note);
      if (order.kind === "none") return order;
      const out = outgoingOf(order, skill);
      // 每個專案一次只跑一批，再開一批會蓋掉前一批還沒輪到的。
      const isSecond = out.kind === "open" && inTurns(out.plans).length > 0 && batch && !batch.stopped;
      return isSecond ? { reason: { key: "picker.batchRunning" } } : { out };
    };
    const toggle = (target: Target) => {
      if (ticked.some(isSame(target))) return setTicked(ticked.filter((one) => !isSame(target)(one)));
      // 討論一次接續一場；現有的 agent 一次只能做一個。
      const isOnly = target.kind === "discussion" || recipient.row !== null;
      setTicked([...(isOnly ? ticked.filter(({ kind }) => kind !== target.kind) : ticked), target]);
    };
    const item = skill === null ? null : itemOf(skill);
    return {
      list: (
        <SkillList
          autoFocus={tab === null}
          label={t("picker.title")}
          groups={SKILL_GROUPS.map(({ group, skills }) => ({
            label: group,
            items: skills.map(({ skill, about }) => ({ id: skill, name: t(`skill.speclink-${skill}`), about })),
          }))}
          value={item && item.skill}
          onPick={edit(setSkill)}
        />
      ),
      chosen: item && { name: t(`skill.speclink-${item.skill}`), about: item.about },
      pairing: (
        <>
          {problem && (
            <Callout role="alert" tone="warning" title={t("board.unreadable")} className="my-0">
              {t(problem)}
            </Callout>
          )}
          {!data && !problem && <p className="text-muted-foreground">{t("column.reading")}</p>}
          {skill && rules && (
            <>
              <Ways skill={skill} onPick={edit(setSkill)} />
              <Targets skill={skill} targets={targets} ticked={ticked} onToggle={edit(toggle)} />
            </>
          )}
        </>
      ),
      planned: plan(),
      lacksSkill: skill !== null && status !== null && scan !== null && !scan.problem && fitsAgent(skill, agent) && !hasSpeclinkSkill(scan, status, agent, skill),
      count: chosen.length,
    };
  };

  const ownPage = (): Page => {
    // 只能送出看得到的。
    const chosen = ownGroups.flatMap(({ skills }) => skills).find(({ name }) => name === ownName);
    const plan = (): Planned => {
      if (!recipient.row && usable.length === 0) return { reason: { key: list ? "install.title" : "column.reading" } };
      if (!chosen) return { reason: { key: "picker.chooseSkill" } };
      const text = mySkillText(chosen.name, note, agent);
      const { address } = recipient.row ?? {};
      return { out: address ? { kind: "send", address, text, work: null } : { kind: "own", agent, text } };
    };
    const search = (next: string) => {
      setQuery(next);
      // 選好的被濾掉時，改選找到的第一個。
      const names = mySkillGroups(own, next).flatMap(({ skills }) => skills.map(({ name }) => name));
      if (ownName === null || !names.includes(ownName)) setOwnName(names[0] ?? null);
    };
    return {
      list: (
        <MySkills
          agent={t(`agent.${agent}`)}
          scan={scan}
          isEmpty={own.length === 0}
          groups={ownGroups}
          query={query}
          onSearch={edit(search)}
          value={ownName}
          onPick={edit(setOwnName)}
          autoFocus={!isReady && !to}
        />
      ),
      chosen,
      planned: plan(),
    };
  };

  const isOwn = status !== null && (!isReady || tab === "mine");
  const page = isOwn ? ownPage() : speclinkPage();
  /** 不管選了哪個技能都不能送出的原因：不知道現在有哪些 agent，或選好的那一個不能收。 */
  const blocked = (): Reason | null => {
    if (!isConnected) return { key: "picker.offline" };
    if (!isLive) return { key: "column.reading" };
    if (!picked) return null;
    return live ? cannotUse(live) : { key: "error.terminalGone" };
  };
  const reason = blocked();
  const planned: Planned = reason ? { reason } : page.planned;
  const out = planned && "out" in planned && !page.lacksSkill ? planned.out : null;
  const texts = out ? (out.kind === "open" ? out.plans.map(({ text }) => text) : [out.text]) : [];

  const send = async (event: FormEvent) => {
    event.preventDefault();
    if (!out || pressed) return;
    setPressed(latest);
    setRefusal(null);
    const refused = await deliver(out);
    if (!refused) {
      entering.current = out.kind === "own" || (out.kind === "open" && out.follow);
      return onClose(entering.current);
    }
    setPressed(null);
    setRefusal(refused);
    // 已經開的不再勾著，再按一次就是把剩下的開完。
    if (out.kind === "open") setTicked(ticksOf(refused.left.map(({ work }) => work)));
  };

  const { count = 1 } = page;
  const action = recipient.row
    ? t("work.sendTo").replace("{address}", recipient.row.address)
    : count > 1
      ? t("picker.openMany").replace("{n}", String(count))
      : t("work.openNew");

  const body = (
    <>
      <div className="flex min-h-0 w-64 shrink-0 flex-col gap-2">{page.list}</div>
      <div className="flex min-h-0 min-w-0 flex-1 flex-col gap-4 overflow-y-auto pr-1">
        {page.chosen && (
          <div>
            <h3 className="font-medium">{page.chosen.name}</h3>
            <p className="text-xs text-muted-foreground">{page.chosen.about}</p>
          </div>
        )}
        {page.pairing}
        <Recipients rows={rows} kinds={usable.map(({ id }) => id)} value={recipient} cannotUse={cannotUse} onPick={edit(setTo)} />
        {page.lacksSkill && (
          <Callout role="status" tone="warning" title={missingText(projectName, agent, t)} className="my-0">
            <InstallSkills agent={agent} onTools={onTools} />
          </Callout>
        )}
        <label className="flex flex-col gap-1">
          <span className="text-xs font-semibold text-muted-foreground">{t("picker.note")}</span>
          <Input
            autoComplete="off"
            placeholder={t("picker.noteOptional")}
            value={note}
            onChange={({ target }) => edit(setNote)(target.value)}
          />
        </label>
      </div>
    </>
  );
  const columns = "flex min-h-0 flex-1 gap-4";

  return (
    <AlertDialog open onOpenChange={() => !pressed && onClose(false)}>
      <AlertDialogContent
        className="h-[min(680px,calc(100vh-2rem))] w-[760px]"
        onOpenAutoFocus={(event) => {
          // 預設會到「取消」。清單出現之後會自己取得焦點，這之前先留在跳窗裡。
          event.preventDefault();
          (event.currentTarget as HTMLElement).focus();
        }}
        onEscapeKeyDown={(event) => isComposing(event) && event.preventDefault()}
        onCloseAutoFocus={(event) => {
          event.preventDefault();
          // 新開的 agent 出現時，焦點由它的終端機接手。
          if (!entering.current) request.restoreFocus();
        }}
      >
        <form
          className="flex min-h-0 flex-1 flex-col gap-4 text-[13px]"
          onSubmit={(event) => void send(event)}
          onKeyDown={(event) => {
            // 選字的 Enter 不能送出，按住不放的只算第一下。
            if (event.key === "Enter" && (event.repeat || isComposing(event.nativeEvent))) event.preventDefault();
          }}
        >
          <Tabs value={isOwn ? "mine" : "speclink"} onValueChange={edit(setTab)} className="flex min-h-0 flex-1 flex-col gap-4">
            <div className="flex items-start gap-3">
              <AlertDialogHeader className="min-w-0 flex-1 gap-0.5">
                <AlertDialogTitle>{t("picker.title")}</AlertDialogTitle>
                <AlertDialogDescription>{projectName}</AlertDialogDescription>
              </AlertDialogHeader>
              {isReady && (
                <TabsList variant="segmented">
                  <TabsTrigger value="speclink">Speclink</TabsTrigger>
                  <TabsTrigger value="mine">{t("picker.mine")}</TabsTrigger>
                </TabsList>
              )}
            </div>
            {!status && <p className="flex-1 text-muted-foreground">{t("column.reading")}</p>}
            {isReady && (
              <TabsContent value={isOwn ? "mine" : "speclink"} className={columns}>
                {body}
              </TabsContent>
            )}
            {status && !isReady && <div className={columns}>{body}</div>}
          </Tabs>
          <div className="flex flex-col gap-2 border-t border-border pt-3">
            {refusal && <NotSent refusal={refusal} project={projectName} onTools={onTools} />}
            {texts.length > 0 && (
              <ul aria-label={t("picker.outgoing")} className="max-h-24 overflow-y-auto font-mono text-xs">
                {texts.map((text) => (
                  <li key={text} className="break-words">
                    {text}
                  </li>
                ))}
              </ul>
            )}
            {planned && "reason" in planned && (
              <p role="status" className="text-xs text-muted-foreground">
                {planned.target && <span className="font-mono">{planned.target}：</span>}
                {reasonText(planned.reason, t)}
              </p>
            )}
          </div>
          <AlertDialogFooter>
            <AlertDialogCancel disabled={pressed !== null}>{t("common.cancel")}</AlertDialogCancel>
            <Button type="submit" disabled={!out || pressed !== null}>
              {pressed ? t("card.sending") : action}
            </Button>
          </AlertDialogFooter>
        </form>
      </AlertDialogContent>
    </AlertDialog>
  );
}

/** 一組選項的標題。 */
function Section({ role, label, children }: { role: "group" | "radiogroup"; label: string; children: ReactNode }) {
  const id = useId();
  return (
    <div role={role} aria-labelledby={id}>
      <div id={id}>
        <SectionHeader label={label} className="mb-1" />
      </div>
      {children}
    </div>
  );
}

interface RadioRowProps {
  group: string;
  checked: boolean;
  disabled?: boolean;
  onPick: () => void;
  children: ReactNode;
}

/** 單選的一項，整列都能按。 */
function RadioRow({ group, checked, disabled, onPick, children }: RadioRowProps) {
  return (
    <label className="flex min-w-0 items-center gap-2 rounded-lg px-2 py-1 hover:bg-foreground/5">
      <input type="radio" name={group} checked={checked} disabled={disabled} onChange={onPick} className="h-4 w-4 shrink-0 accent-primary" />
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
    <Section role="radiogroup" label={t("picker.ways")}>
      <div className="flex flex-wrap">
        {ways.map((way) => (
          <RadioRow key={way} group={group} checked={way === skill} onPick={() => onPick(way)}>
            {t(`picker.way.${way}`)}
          </RadioRow>
        ))}
      </div>
    </Section>
  );
}

interface TargetsProps {
  skill: string;
  targets: Target[];
  ticked: Ticked[];
  onToggle: (target: Target) => void;
}

/** 搭配的變更或討論。已經勾了的，後來不能選時還可以取消。 */
function Targets({ skill, targets, ticked, onToggle }: TargetsProps) {
  const { t } = useI18n();
  const id = useId();
  const pair = pairOf(skill);
  if (!pair) return null;
  const isChange = pair === "change";
  return (
    <Section role="group" label={t(isChange ? "picker.changes" : "picker.discussions")}>
      {targets.length === 0 && <p className="px-2 text-muted-foreground">{t(isChange ? "picker.noChanges" : "picker.noDiscussions")}</p>}
      {targets.map((target, index) => {
        const { name, topic, reason } = target;
        const isTicked = ticked.some(isSame(target));
        const why = `${id}-${index}`;
        return (
          <CheckRow
            key={name}
            label={name}
            describedBy={reason ? why : undefined}
            checked={isTicked}
            disabled={reason !== null && !isTicked}
            onChange={() => onToggle(target)}
          >
            <span title={name} className="min-w-0 truncate font-mono">
              {name}
            </span>
            {topic && <span className="min-w-0 truncate text-xs text-muted-foreground">{topic}</span>}
            {reason && (
              <span id={why} className="ml-auto max-w-1/2 shrink-0 text-right text-xs text-muted-foreground">
                {reasonText(reason, t)}
              </span>
            )}
          </CheckRow>
        );
      })}
    </Section>
  );
}

interface RecipientsProps {
  rows: Row[];
  kinds: Recipient["agent"][];
  value: Recipient;
  cannotUse: (row: Row) => Reason | null;
  onPick: (to: Recipient) => void;
}

/** 開新的哪一種，或這個專案現有的哪一個。 */
function Recipients({ rows, kinds, value, cannotUse, onPick }: RecipientsProps) {
  const { t } = useI18n();
  const group = useId();
  return (
    <Section role="radiogroup" label={t("picker.to")}>
      {kinds.map((agent) => (
        <RadioRow key={agent} group={group} checked={!value.row && value.agent === agent} onPick={() => onPick({ agent, row: null })}>
          <span aria-hidden="true" className="flex">
            <AgentIcon agent={agent} />
          </span>
          {t("picker.new").replace("{agent}", t(`agent.${agent}`))}
        </RadioRow>
      ))}
      {rows
        .filter(({ agent }) => agent !== "terminal")
        .map((row) => {
          const { address } = row;
          const reason = cannotUse(row);
          return (
            <RadioRow
              key={address}
              group={group}
              checked={value.row?.address === address}
              disabled={reason !== null}
              onPick={() => onPick({ agent: row.agent as Recipient["agent"], row })}
            >
              <AgentIcon agent={row.agent} /> <span className="shrink-0 text-muted-foreground">{address}</span>{" "}
              <span className="min-w-0 truncate">
                <RowName row={row} />
              </span>{" "}
              <span className="min-w-0 truncate text-xs text-muted-foreground">{stepText(row, t)}</span>{" "}
              <span className="ml-auto flex shrink-0 items-center gap-1.5 text-xs">
                {reason && <span className="text-muted-foreground">{reasonText(reason, t)}</span>}
                {/* 其他原因本身就說得出它在做什麼。 */}
                {(!reason || reason.key === "picker.noSkills") && <RowState row={row} />}
              </span>
            </RadioRow>
          );
        })}
    </Section>
  );
}

/** 沒有全部送出：是哪一個、為什麼，與還沒開的。 */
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
