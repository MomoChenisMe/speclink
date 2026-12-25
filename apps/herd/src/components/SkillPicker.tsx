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
  StatusDot,
  StatusText,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  useI18n,
} from "@speclink/ui";

import type { AgentList } from "../agents";
import { AgentIcon } from "../agentIcons";
import { useFollowedBoard } from "../board";
import type { Project, Row } from "../herdState";
import type { useLauncher } from "../launcher";
import {
  cannotTake,
  fitsAgent,
  mySkills,
  mySkillText,
  pairOf,
  SKILL_GROUPS,
  waysOf,
  withSkills,
  workRules,
  type About,
  type Reason,
  type Recipient,
  type StepWork,
  type Target,
} from "../panelRules";
import {
  hasSpeclinkSkill,
  outgoingOf,
  useDeliver,
  useSkillScan,
  type Outgoing,
  type PickerRequest,
  type Refusal,
} from "../skillPicker";
import { speclink, type SpeclinkStatus } from "../speclink";
import type { WorkHandle } from "../work";
import { CheckRow } from "./CheckRow";
import { MySkills } from "./MySkills";
import { isComposing, SkillList } from "./SkillList";
import { InstallSkills, missingText } from "./SkillsMissing";
import { reasonText } from "./StepButton";
import { RowName, stateLabel, stepText } from "./TerminalRow";

interface SkillPickerProps {
  project: Project;
  request: PickerRequest;
  list: AgentList | null;
  work: WorkHandle;
  launcher: Pick<ReturnType<typeof useLauncher>, "launch">;
  /** 關掉跳窗，打開這個專案的「AI 工具」，在那裡安裝技能。 */
  onTools: () => void;
  onClose: () => void;
}

const keyOf = ({ kind, name }: Pick<Target, "kind" | "name">) => `${kind} ${name}`;
const keysOf = (all: (About | StepWork)[]) =>
  all.flatMap(({ change, discussion }) => [
    ...(change ? [keyOf({ kind: "change", name: change })] : []),
    ...(discussion ? [keyOf({ kind: "discussion", name: discussion })] : []),
  ]);
/** 清單上的那一項：同一件事的做法合成一項。 */
const rowOf = (skill: string) =>
  SKILL_GROUPS.flatMap(({ skills }) => skills).find((one) => one.skill === skill || waysOf(one.skill).includes(skill))!;

/** 技能跳窗：挑一個技能、搭配的變更或討論，以及要交給誰。 */
export function SkillPicker({ project, request, list, work, launcher, onTools, onClose }: SkillPickerProps) {
  const { path, rows } = project;
  const { t } = useI18n();
  const [status, setStatus] = useState<SpeclinkStatus | null>(null);
  const { data, problem } = useFollowedBoard(path);
  /** 使用者切換過的分頁；還沒切換過時是 null。 */
  const [page, setPage] = useState<string | null>(null);
  const [skill, setSkill] = useState(request.skill ?? null);
  const [ticked, setTicked] = useState(() => keysOf(request.targets ?? []));
  /** 「我的技能」選中的那一個。 */
  const [mine, setMine] = useState<string | null>(null);
  /** 還沒選過時是 null，用預設的那一種。 */
  const [to, setTo] = useState<Recipient | null>(null);
  const [note, setNote] = useState("");
  const [sending, setSending] = useState(false);
  const [refusal, setRefusal] = useState<Refusal | null>(null);
  const deliver = useDeliver(project, work, launcher);
  /** 送出後主區會換到新的 agent。 */
  const entering = useRef(false);

  useEffect(() => {
    // 讀不到時，「我的技能」會說明原因。
    speclink.status(path).then(setStatus, () => setStatus({ state: "none", later: false, tools: [] }));
  }, [path]);

  /** 能開的種類；還不知道裝了哪些時，由規則說明原因。 */
  const kinds = list ? withSkills(list).map(({ id }) => id) : [];
  const { agent, row: picked } = to ?? { agent: kinds.find((id) => id === list?.default) ?? kinds[0] ?? "claude", row: null };
  const live = picked && rows.find(({ address }) => address === picked.address);
  const recipient: Recipient = { agent, row: live ?? picked };
  const scan = useSkillScan(path, status && (picked || list) ? agent : null);

  const isReady = status?.state === "ready";
  const isMine = status !== null && (!isReady || page === "mine");
  const rules = isReady && data ? workRules(data, project, list, work.coming(path)) : null;
  // 沒有指定技能時，是這個變更或討論建議的下一步。
  if (rules && skill === null) setSkill((request.targets?.[0] && rules.suggested(request.targets[0])) ?? "discuss");

  const targets = (skill && rules?.targets(skill, recipient)) || [];
  const chosen = targets.filter((one) => ticked.includes(keyOf(one)));
  const own = useMemo(() => mySkills(scan?.skills ?? []), [scan]);
  const ownSkill = own.find(({ name }) => name === mine);

  const cannotUse = (row: Row): Reason | null =>
    cannotTake(row) ?? (work.isSent(row.address) ? { key: "work.justSent", name: row.address } : null);
  /** 會做的事，或不能送出的原因；還在讀取時兩個都沒有。 */
  const plan = (): { out: Outgoing } | { reason: Reason; target?: string } | null => {
    if (picked && !live) return { reason: { key: "error.terminalGone" } };
    const busy = recipient.row && cannotUse(recipient.row);
    if (busy) return { reason: busy };
    if (isMine) {
      if (!recipient.row && kinds.length === 0) return { reason: { key: list ? "install.title" : "column.reading" } };
      if (!ownSkill) return { reason: { key: "picker.chooseSkill" } };
      const text = mySkillText(ownSkill.name, note, agent);
      const { address } = recipient.row ?? {};
      return { out: address ? { kind: "send", address, text, work: null } : { kind: "own", agent, text } };
    }
    if (!rules || !skill) return null;
    const order = rules.order(skill, chosen, recipient, note);
    if (order.kind === "none") return order;
    const out = outgoingOf(order, skill)!;
    // 每個專案一次只跑一批，前一批還在開時不能再開另一批。
    const batch = work.batch(path);
    if (chosen.length > 1 && skill === "apply-with-worktree" && batch && !batch.stopped) return { reason: { key: "picker.batchRunning" } };
    return { out };
  };
  const planned = plan();
  const lacksSkill =
    !isMine && skill !== null && status !== null && scan !== null && !scan.problem && fitsAgent(skill, agent) && !hasSpeclinkSkill(scan, status, agent, skill);
  const out = planned && "out" in planned && !lacksSkill ? planned.out : null;
  const texts = out ? (out.kind === "open" ? out.plans.map(({ text }) => text) : [out.text]) : [];

  /** 改了內容之後，上次沒有送出的說明就過時了。 */
  const edit =
    <Args extends unknown[]>(change: (...args: Args) => void) =>
    (...args: Args) => {
      setRefusal(null);
      change(...args);
    };
  const toggle = edit((target: Target) => {
    const key = keyOf(target);
    if (ticked.includes(key)) return setTicked(ticked.filter((one) => one !== key));
    // 討論一次接續一場；現有的 agent 一次只能做一個。
    const isOne = target.kind === "discussion" || recipient.row !== null;
    setTicked([...(isOne ? ticked.filter((one) => !one.startsWith(`${target.kind} `)) : ticked), key]);
  });

  const send = async (event: FormEvent) => {
    event.preventDefault();
    if (!out || sending) return;
    setSending(true);
    setRefusal(null);
    const refused = await deliver(out);
    if (!refused) {
      entering.current = out.kind === "own" || (out.kind === "open" && out.follow);
      return onClose();
    }
    setSending(false);
    setRefusal(refused);
    // 已經開的不再勾著，再按一次就是把剩下的開完。
    if (out.kind === "open") setTicked(keysOf(refused.left.map((left) => left.work)));
  };

  const count = !isMine && !recipient.row ? Math.max(chosen.length, 1) : 1;
  const action = recipient.row
    ? t("work.sendTo").replace("{address}", recipient.row.address)
    : count > 1
      ? t("picker.openMany").replace("{n}", String(count))
      : t("work.openNew");

  const speclinkList = (
    <SkillList
      autoFocus={page === null}
      label={t("picker.title")}
      groups={SKILL_GROUPS.map(({ group, skills }) => ({
        label: group,
        items: skills.map(({ skill, about }) => ({ id: skill, name: t(`skill.speclink-${skill}`), about })),
      }))}
      value={skill && rowOf(skill).skill}
      onPick={edit(setSkill)}
    />
  );
  const myList = (
    <MySkills agent={t(`agent.${agent}`)} scan={scan} skills={own} value={mine} onPick={edit(setMine)} autoFocus={!isReady && !to} />
  );
  const about = isMine ? ownSkill && { name: ownSkill.name, about: ownSkill.about } : skill && { name: t(`skill.speclink-${rowOf(skill).skill}`), about: rowOf(skill).about };
  const body = (
    <>
      <div className="flex min-h-0 w-64 shrink-0 flex-col gap-2">{isMine ? myList : speclinkList}</div>
      <div className="flex min-h-0 min-w-0 flex-1 flex-col gap-4 overflow-y-auto pr-1">
        {about && (
          <div>
            <h3 className="font-medium">{about.name}</h3>
            <p className="text-xs text-muted-foreground">{about.about}</p>
          </div>
        )}
        {!isMine && problem && (
          <Callout role="alert" tone="warning" title={t("board.unreadable")} className="my-0">
            {t(problem)}
          </Callout>
        )}
        {!isMine && !data && !problem && <p className="text-muted-foreground">{t("column.reading")}</p>}
        {!isMine && skill && rules && (
          <>
            <Ways skill={skill} onPick={edit(setSkill)} />
            <Targets skill={skill} targets={targets} ticked={(one) => ticked.includes(keyOf(one))} onToggle={toggle} />
          </>
        )}
        <Recipients rows={rows} kinds={kinds} value={recipient} cannotUse={cannotUse} onPick={edit(setTo)} />
        {lacksSkill && (
          <Callout role="status" tone="warning" title={missingText(project.name, agent, t)} className="my-0">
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
    <AlertDialog open onOpenChange={() => !sending && onClose()}>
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
          // 主區換到新的 agent 時，焦點由它的終端機接手。
          if (!entering.current) (request.opener as HTMLElement | null)?.focus();
        }}
      >
        <form
          className="flex min-h-0 flex-1 flex-col gap-4 text-[13px]"
          onSubmit={(event) => void send(event)}
          onKeyDown={(event) => {
            // 選字的 Enter 不能送出。
            if (event.key === "Enter" && isComposing(event.nativeEvent)) event.preventDefault();
          }}
        >
          <Tabs value={isMine ? "mine" : "speclink"} onValueChange={edit(setPage)} className="flex min-h-0 flex-1 flex-col gap-4">
            <div className="flex items-start gap-3">
              <AlertDialogHeader className="min-w-0 flex-1 gap-0.5">
                <AlertDialogTitle>{t("picker.title")}</AlertDialogTitle>
                <AlertDialogDescription>{project.name}</AlertDialogDescription>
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
              <TabsContent value={isMine ? "mine" : "speclink"} className={columns}>
                {body}
              </TabsContent>
            )}
            {status && !isReady && <div className={columns}>{body}</div>}
          </Tabs>
          <div className="flex flex-col gap-2 border-t border-border pt-3">
            {refusal && <NotSent refusal={refusal} project={project.name} onTools={onTools} />}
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
            <AlertDialogCancel disabled={sending}>{t("common.cancel")}</AlertDialogCancel>
            <Button type="submit" disabled={!out || sending}>
              {sending ? t("card.sending") : action}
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
      <div id={id} className="mb-1 text-xs font-semibold text-muted-foreground">
        {label}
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
  const ways = waysOf(rowOf(skill).skill);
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
  ticked: (target: Target) => boolean;
  onToggle: (target: Target) => void;
}

/** 搭配的變更或討論。已經勾了的，後來不能選時還可以取消。 */
function Targets({ skill, targets, ticked, onToggle }: TargetsProps) {
  const { t } = useI18n();
  const id = useId();
  const pair = pairOf(skill);
  if (!pair) return null;
  const isChange = pair === "變更";
  return (
    <Section role="group" label={t(isChange ? "picker.changes" : "picker.discussions")}>
      {targets.length === 0 && <p className="px-2 text-muted-foreground">{t(isChange ? "picker.noChanges" : "picker.noDiscussions")}</p>}
      {targets.map((target, index) => {
        const { name, topic, reason } = target;
        const isTicked = ticked(target);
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
          const state = stateLabel(row);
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
                {reason ? (
                  <span className="text-muted-foreground">{reasonText(reason, t)}</span>
                ) : (
                  state && (
                    <>
                      <StatusDot tone={state.tone} />
                      <StatusText tone={state.tone}>{t(state.key)}</StatusText>
                    </>
                  )
                )}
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
