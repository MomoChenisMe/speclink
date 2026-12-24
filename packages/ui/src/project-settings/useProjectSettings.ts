// 專案設定的狀態與動作（desktop-settings-mode design D8）：自 ProjectSettingsView 原樣搬出——
// 兩層設定的載入、儲存、remote revision 衝突對照與產出流程的切換／fork／建立／刪除，邏輯不變；
// 四個分類頁共用同一份狀態，切頁不重載、各頁的編輯態與草稿跨頁保留。
import { useEffect, useRef, useState } from "react";
import { REVIEW_LISTS, type ReviewBaseline, type ReviewList, type ReviewRules } from "../adapter";
import { useI18n } from "../i18n";

import type {
  ProjectSettingsProvider,
  SchemaEntry,
  SettingsSnapshot,
  SubagentModelConfig,
  WorkflowFields,
} from "./types";
import { workflowConfigFile } from "./categories";
import { entriesToText, keepUnedited, sameEntries } from "./lines";
import {
  EMPTY_SUBAGENT_MODEL,
  SUBAGENT_STATIONS,
  fromDraft,
  mergeDraft,
  sameSubagentModel,
  toDraft,
  type SubagentDraft,
} from "./subagentModel";

/** locale／spec_locale 的「未設定」在 config 裡是空字串，Radix Select 的 item 不接受空字串。 */
export const LOCALE_UNSET = "__unset__";

/** 官方合法語系代碼（引擎 LOCALE_CODES／SPEC_LOCALE_CODES 的前端鏡像）。 */
export const LOCALE_OPTIONS: readonly string[] = ["tw", "ja", "en"];
export const SPEC_LOCALE_OPTIONS: readonly string[] = ["auto", "tw", "ja", "en"];

/** 對話用語的兩個選項（引擎 Conversation::VALUES 的前端鏡像）；沒有「未設定」，白話就是預設。 */
const PLAIN = "plain";
export const CONVERSATION_OPTIONS: readonly string[] = [PLAIN, "technical"];

/** 設定檔的 conversation → 下拉的值：未設定（含空字串）即白話，其餘原樣（值域外的由畫面標無效）。 */
const conversationChoice = (stored: string | null) => stored || PLAIN;
/** 下拉的值 → 寫入的 conversation（conversationChoice 的反向）：白話即未設定，送 null 移除鍵。 */
const conversationStored = (choice: string) => (choice === PLAIN ? null : choice);

type PendingRemoteWrite =
  | { kind: "policy"; fields: WorkflowFields }
  | { kind: "context"; context: string }
  | { kind: "rules"; rules: Array<[string, string[]]> }
  | { kind: "review"; review: ReviewRules }
  | { kind: "subagentModel"; config: SubagentModelConfig }
  | { kind: "schema"; name: string };

/** 有自己編輯態的四張內容卡。 */
type CardKind = "context" | "rules" | "review" | "subagentModel";

/** 只取物件自己的鍵：工具名稱 `constructor` 之類與物件內建屬性同名時，不會取到原型上的值。 */
const own = <T,>(map: Record<string, T>, key: string): T | undefined =>
  Object.prototype.hasOwnProperty.call(map, key) ? map[key] : undefined;

interface ConflictRow {
  key: string;
  label: string;
  server: string;
  mine: string;
}

export interface PolicyConflict {
  latest: SettingsSnapshot;
  pending: PendingRemoteWrite;
  rows: ConflictRow[];
}

function remoteErrorReason(error: unknown): string | null {
  if (typeof error === "object" && error !== null && "reason" in error) {
    const reason = (error as { reason?: unknown }).reason;
    return typeof reason === "string" ? reason : null;
  }
  if (typeof error === "string") {
    try {
      return remoteErrorReason(JSON.parse(error));
    } catch {
      return null;
    }
  }
  return null;
}

export function errorMessage(error: unknown): string {
  if (typeof error === "object" && error !== null && "message" in error) {
    const message = (error as { message?: unknown }).message;
    if (typeof message === "string") return message;
  }
  return String(error);
}

/** 審查規則編輯草稿：預設清單模式＋三節各一份「一行一條」文字。 */
export type ReviewDraft = { baseline: ReviewBaseline } & Record<ReviewList, string>;

const reviewToDraft = (review: ReviewRules): ReviewDraft => ({
  baseline: review.baseline,
  critical: entriesToText(review.critical),
  warning: entriesToText(review.warning),
  suggestion: entriesToText(review.suggestion),
});
const draftToReview = (draft: ReviewDraft, current: ReviewRules): ReviewRules => ({
  baseline: draft.baseline,
  critical: keepUnedited(draft.critical, current.critical),
  warning: keepUnedited(draft.warning, current.warning),
  suggestion: keepUnedited(draft.suggestion, current.suggestion),
});
const sameReview = (a: ReviewRules, b: ReviewRules) =>
  a.baseline === b.baseline &&
  REVIEW_LISTS.every((list) => a[list].length === b[list].length && a[list].every((entry, i) => entry === b[list][i]));
const sameTools = (a: string[], b: string[]) => a.length === b.length && a.every((tool) => b.includes(tool));
const sameRules = (a: Record<string, string[]>, b: Record<string, string[]>) =>
  [...Object.keys(a), ...Object.keys(b)].every((id) => sameEntries(a[id] ?? [], b[id] ?? []));
/** 檔案的值從 `old` 變成 `next`：沒改過的換成新的，使用者改過的留著。 */
const unlessEdited = <T,>(old: T, next: T) => (mine: T) => (mine === old ? next : mine);
/** 工具逐個看：使用者開的留著、關掉的不回來，其他的照新的檔案。 */
const mergeTools = (old: string[], next: string[]) => (mine: string[]) => [
  ...next.filter((tool) => mine.includes(tool) || !old.includes(tool)),
  ...mine.filter((tool) => !next.includes(tool) && !old.includes(tool)),
];
const EMPTY_REVIEW: ReviewRules = { baseline: "extend", critical: [], warning: [], suggestion: [] };

export function useProjectSettings(settings: ProjectSettingsProvider) {
  const { t } = useI18n();
  const [snap, setSnap] = useState<SettingsSnapshot | null>(null);
  const [tools, setTools] = useState<string[]>([]);
  const [locale, setLocale] = useState("");
  const [specLocale, setSpecLocale] = useState("");
  const [tdd, setTdd] = useState(false);
  const [audit, setAudit] = useState(false);
  const [worktree, setWorktree] = useState(false);
  const [conversation, setConversation] = useState(PLAIN);
  const [contextText, setContextText] = useState("");
  /** 產出規則現值：產出名稱 → 條目清單（清單順序即檔案順序）。檔案裡的都在，包含別的產出
   * 流程的；沒有規則的產出可能沒有鍵，也可能是空清單。 */
  const [rules, setRules] = useState<Record<string, string[]>>({});
  // 拆卡獨立編輯態（design D2）：專案說明卡與產出規則卡各持 editing 旗標與草稿，
  // 編輯／取消／儲存互不影響；各卡儲存僅寫對應鍵。
  const [ctxEditing, setCtxEditing] = useState(false);
  const [draftContext, setDraftContext] = useState("");
  const [ctxMsg, setCtxMsg] = useState<string | null>(null);
  const [rulesEditing, setRulesEditing] = useState(false);
  const [draftRules, setDraftRules] = useState<Record<string, string>>({});
  /** 編輯面凍結鍵集（review N4）：開編輯當下的 schemaArtifacts 快照——編輯中
   * 固定鍵換集（切換 schema、fork／建立／刪除改變活躍解析）不換編輯面，儲存
   * 也以此鍵集送草稿，新固定鍵的既有規則走非凍結鍵兜底原樣保留。 */
  const [editingRuleKeys, setEditingRuleKeys] = useState<string[]>([]);
  const [rulesMsg, setRulesMsg] = useState<string | null>(null);
  // 審查規則頁：與產出規則卡同一套獨立編輯態（唯讀現值、編輯旗標、草稿、訊息、寫入中）。
  const [review, setReview] = useState<ReviewRules>(EMPTY_REVIEW);
  const [reviewEditing, setReviewEditing] = useState(false);
  const [draftReview, setDraftReview] = useState<ReviewDraft>(reviewToDraft(EMPTY_REVIEW));
  const [reviewMsg, setReviewMsg] = useState<string | null>(null);
  // 子代理模型頁：同一套獨立編輯態；草稿見 subagentModel.ts。
  const [subagentModel, setSubagentModel] = useState<SubagentModelConfig>(EMPTY_SUBAGENT_MODEL);
  const [subagentEditing, setSubagentEditing] = useState(false);
  const [draftSubagent, setDraftSubagent] = useState<SubagentDraft>(() => toDraft(EMPTY_SUBAGENT_MODEL, {}));
  const [subagentMsg, setSubagentMsg] = useState<string | null>(null);
  // 寫入中（desktop-settings-editors design D2）：state 驅動按鈕停用與編輯器唯讀，ref 擋同一輪
  // 事件內的重送；放在四頁共用的狀態裡，儲存中切頁再切回也不重送。
  const [ctxSaving, setCtxSaving] = useState(false);
  const [rulesSaving, setRulesSaving] = useState(false);
  const [reviewSaving, setReviewSaving] = useState(false);
  const [subagentSaving, setSubagentSaving] = useState(false);
  const writing = useRef({ context: false, rules: false, review: false, subagentModel: false });
  /** 編輯期間被別的寫入帶到較新的 revision、且 server 值已與開編輯時不同的卡（review R3）。 */
  const [staleCards, setStaleCards] = useState<ReadonlySet<CardKind>>(() => new Set());
  const [appMsg, setAppMsg] = useState<string | null>(null);
  const [wfMsg, setWfMsg] = useState<string | null>(null);
  const [conflict, setConflictState] = useState<PolicyConflict | null>(null);
  /** 衝突狀態的同步鏡像：409 設下衝突到下一次 render 之間，寫入守門也要看得到它。 */
  const conflictOpen = useRef(false);
  const setConflict = (next: PolicyConflict | null) => {
    conflictOpen.current = next !== null;
    setConflictState(next);
  };
  // 產出流程頁籤（desktop-schema-panel design D4/D5）：清單快照、展開中的項、
  // 建立表單草稿與表單訊息。
  const [schemas, setSchemas] = useState<SchemaEntry[]>([]);
  /** 清單讀不到的原因，讀到之後就沒有了。 */
  const [schemasError, setSchemasError] = useState<string | null>(null);
  const showSchemas = (list: SchemaEntry[]) => {
    setSchemas(list);
    setSchemasError(null);
  };
  const [expandedSchema, setExpandedSchema] = useState<string | null>(null);
  const [schemaMsg, setSchemaMsg] = useState<string | null>(null);
  const [createName, setCreateName] = useState("");
  /** 待確認刪除的專案層 schema 名稱（確認框開關；D7 確認後才執行）。 */
  const [pendingDeleteSchema, setPendingDeleteSchema] = useState<string | null>(null);
  /** 有沒儲存的修改時，檔案被別人改了。 */
  const [changedOutside, setChangedOutside] = useState(false);
  /** 換上重讀到的檔案內容，沒儲存的修改留著；回傳和畫面上的是不是不同，以及 worktree 現在的值。
   * 本機的重讀都走這裡，比對基準才不會和畫面脫節。第一次讀到之前是 null。 */
  const adoptFile = useRef<((fresh: SettingsSnapshot) => { changed: boolean; worktree: boolean }) | null>(null);
  /** 產出流程動作（切換／fork／建立／刪除＋重讀）進行中：所有寫入入口停用。動作完成後
   * 重讀依按下當時的編輯與未存狀態採納新值，等待期間不得再有新改動。 */
  const [schemaBusy, setSchemaBusy] = useState(false);

  const hydrate = (next: SettingsSnapshot) => {
    setSnap(next);
    setTools(next.app.tools);
    setLocale(next.workflow.locale ?? "");
    setSpecLocale(next.workflow.specLocale ?? "");
    setTdd(next.workflow.tdd);
    setAudit(next.workflow.audit);
    setWorktree(next.workflow.worktree);
    setConversation(conversationChoice(next.workflow.conversation));
    setContextText(next.workflow.context ?? "");
    setRules(next.workflow.rules);
    setDraftContext(next.workflow.context ?? "");
    setDraftRules(
      Object.fromEntries(
        next.workflow.schemaArtifacts.map((id) => [
          id,
          entriesToText(next.workflow.rules[id] ?? []),
        ]),
      ),
    );
    setReview(next.workflow.review);
    setDraftReview(reviewToDraft(next.workflow.review));
    setSubagentModel(next.workflow.subagentModel);
    setDraftSubagent(toDraft(next.workflow.subagentModel, next.workflow.builtinSubagentModels));
    setCtxEditing(false);
    setRulesEditing(false);
    setReviewEditing(false);
    setSubagentEditing(false);
    setStaleCards(new Set());
  };

  useEffect(() => {
    // stale-guard＋錯誤浮出（review R7）：session 快速切換時舊回應不得覆寫
    // 新清單；讀取失敗以表單訊息浮出而非 unhandled rejection 靜默空白。
    let cancelled = false;
    void settings.readSettings().then((next) => {
      if (!cancelled) hydrate(next);
    });
    void settings.readSchemas().then(
      (list) => {
        if (!cancelled) showSchemas(list);
      },
      (e) => {
        if (!cancelled) setSchemasError(errorMessage(e));
      },
    );
    // 這次讀不到就維持原樣，下次改變時再讀。
    const reread = () => {
      void settings.readSettings().then(
        (next) => {
          if (!cancelled && adoptFile.current?.(next).changed) setChangedOutside(true);
        },
        () => {},
      );
      void settings.readSchemas().then((list) => !cancelled && showSchemas(list), () => {});
    };
    const stop = settings.watch?.(reread);
    return () => {
      cancelled = true;
      stop?.();
    };
  }, [settings]);

  if (!snap) return null;

  const isRemote = settings.kind === "remote";
  const appDisabled = snap.app.parseError !== null;
  const wfDisabled =
    snap.workflow.parseError !== null ||
    (isRemote && !settings.policyWrite) ||
    conflict !== null ||
    schemaBusy;

  // 政策表單相對快照的未存修改（dirty 與 adoptFresh 共用）。
  const policyDirty =
    locale !== (snap.workflow.locale ?? "") ||
    specLocale !== (snap.workflow.specLocale ?? "") ||
    tdd !== snap.workflow.tdd ||
    audit !== snap.workflow.audit ||
    worktree !== snap.workflow.worktree ||
    conversation !== conversationChoice(snap.workflow.conversation);

  /** 採納最新快照裡「不是這次寫入、也不在編輯中」各區的現值（review R8）：remote 的
   * readSettings 會靜默換上最新 revision，留著舊現值再起草儲存，就會不經 409 蓋掉別人的修改。
   * 編輯中的卡保留草稿；它的 server 值若已變，記為 stale，儲存時先浮出對照（isStale）。
   * 政策欄位只在表單沒有未存修改時採納。 */
  const adoptFresh = (fresh: SettingsSnapshot, written: PendingRemoteWrite["kind"]) => {
    const w = fresh.workflow;
    if (written !== "policy" && !policyDirty) {
      setLocale(w.locale ?? "");
      setSpecLocale(w.specLocale ?? "");
      setTdd(w.tdd);
      setAudit(w.audit);
      setWorktree(w.worktree);
      setConversation(conversationChoice(w.conversation));
    }
    if (written !== "context" && !ctxEditing) setContextText(w.context ?? "");
    if (written !== "rules" && !rulesEditing) setRules(w.rules);
    if (written !== "review" && !reviewEditing) setReview(w.review);
    if (written !== "subagentModel" && !subagentEditing) setSubagentModel(w.subagentModel);
    const stale: CardKind[] = [];
    if (written !== "context" && ctxEditing && (w.context ?? "") !== contextText) stale.push("context");
    if (
      written !== "rules" &&
      rulesEditing &&
      editingRuleKeys.some((id) => entriesToText(w.rules[id] ?? []) !== entriesToText(rules[id] ?? []))
    ) {
      stale.push("rules");
    }
    if (written !== "review" && reviewEditing && !sameReview(w.review, review)) stale.push("review");
    if (written !== "subagentModel" && subagentEditing && !sameSubagentModel(w.subagentModel, subagentModel)) {
      stale.push("subagentModel");
    }
    if (stale.length > 0) setStaleCards((prev) => new Set([...prev, ...stale]));
  };

  const adoptRevision = (next: number | void) => {
    if (typeof next !== "number") return;
    setSnap((current) =>
      current === null
        ? current
        : { ...current, workflow: { ...current.workflow, revision: next } },
    );
  };

  // 寫入成功後把已存值併進快照：快照＝檔案現值，未存修改（dirty）以它為基準比對。
  const adoptTools = (saved: string[]) =>
    setSnap((current) => current && { ...current, app: { ...current.app, tools: saved } });
  const adoptPolicy = (fields: WorkflowFields) =>
    setSnap((current) => current && { ...current, workflow: { ...current.workflow, ...fields } });

  const toggleTool = (tool: string, on: boolean) =>
    setTools((prev) => (on ? [...prev.filter((x) => x !== tool), tool] : prev.filter((x) => x !== tool)));

  const saveApp = async () => {
    try {
      await settings.writeAppTools(tools);
      adoptTools(tools);
      setAppMsg(t("settings.saved"));
    } catch (e) {
      // 寫入失敗：單行錯誤（指明檔案與階段，來自 desktop-core），表單維持原值。
      setAppMsg(errorMessage(e));
    }
  };

  /** 政策表單目前的值：一次儲存送出的整組欄位，也是衝突對照裡「我的輸入」。 */
  const policyFields = (): WorkflowFields => ({
    locale: locale || null,
    specLocale: specLocale || null,
    tdd,
    audit,
    worktree,
    conversation: conversationStored(conversation),
  });

  const buildConflictRows = (
    latest: SettingsSnapshot,
    pending: PendingRemoteWrite,
  ): ConflictRow[] => {
    const policy = pending.kind === "policy" ? pending.fields : policyFields();
    const mineContext =
      pending.kind === "context" ? pending.context : ctxEditing ? draftContext : contextText;
    const mineSchema = pending.kind === "schema" ? pending.name : snap.workflow.schemaName;
    // 編輯中以凍結鍵集入表（review S-a）：payload 鍵集由 editingRuleKeys 決定，
    // 對照表列的行必須跟 payload 同源，凍結鍵才不會從對照中消失。
    const artifactIds = Array.from(
      new Set([
        ...(rulesEditing ? editingRuleKeys : snap.workflow.schemaArtifacts),
        ...latest.workflow.schemaArtifacts,
      ]),
    );
    const pendingRules = pending.kind === "rules" ? Object.fromEntries(pending.rules) : null;
    const mineReview =
      pending.kind === "review" ? pending.review : reviewEditing ? draftToReview(draftReview, review) : review;
    const mineSubagent =
      pending.kind === "subagentModel"
        ? pending.config
        : subagentEditing
          ? fromDraft(draftSubagent, subagentModel)
          : subagentModel;
    const show = (value: string | null | undefined) => value || "—";
    // 對話用語以畫面上的選項名顯示（白話／技術）；值域外的原值照樣顯示。
    const showConversation = (value: string | null) => {
      const choice = conversationChoice(value);
      return CONVERSATION_OPTIONS.includes(choice) ? t(`settings.conversation.${choice}`) : choice;
    };
    const rows: ConflictRow[] = [
      {
        key: "schema",
        label: "schema",
        server: show(latest.workflow.schemaName),
        mine: show(mineSchema),
      },
      {
        key: "context",
        label: t("settings.contextLabel"),
        server: show(latest.workflow.context),
        mine: show(mineContext),
      },
      {
        key: "locale",
        label: "locale",
        server: show(latest.workflow.locale),
        mine: show(policy.locale),
      },
      {
        key: "spec-locale",
        label: "spec_locale",
        server: show(latest.workflow.specLocale),
        mine: show(policy.specLocale),
      },
      {
        key: "conversation",
        label: t("settings.conversationLabel"),
        server: showConversation(latest.workflow.conversation),
        mine: showConversation(policy.conversation),
      },
      {
        key: "tdd",
        label: "tdd",
        server: String(latest.workflow.tdd),
        mine: String(policy.tdd),
      },
      {
        key: "audit",
        label: "audit",
        server: String(latest.workflow.audit),
        mine: String(policy.audit),
      },
    ];
    for (const id of artifactIds) {
      // 編輯中：凍結鍵顯示草稿；非凍結鍵（編輯期間換入的新固定鍵）顯示將被
      // 兜底原樣保留的現值，而非誤導的空白（review S-a）。
      const mine = rulesEditing
        ? editingRuleKeys.includes(id)
          ? draftRules[id] ?? ""
          : entriesToText(snap.workflow.rules[id] ?? [])
        : entriesToText(pendingRules?.[id] ?? rules[id] ?? []);
      rows.push({
        key: `rules-${id}`,
        label: `rules.${id}`,
        server: show(entriesToText(latest.workflow.rules[id] ?? [])),
        mine: show(mine),
      });
    }
    rows.push({
      key: "review-baseline",
      label: "review.baseline",
      server: latest.workflow.review.baseline,
      mine: mineReview.baseline,
    });
    for (const list of REVIEW_LISTS) {
      rows.push({
        key: `review-${list}`,
        label: `review.${list}`,
        server: show(entriesToText(latest.workflow.review[list])),
        mine: show(entriesToText(mineReview[list])),
      });
    }
    // 子代理模型：各站與各清單取兩邊出現過的工具名稱聯集，一個工具一列。
    const serverSubagent = latest.workflow.subagentModel;
    const toolsOf = (a: Record<string, unknown>, b: Record<string, unknown>) =>
      Array.from(new Set([...Object.keys(a), ...Object.keys(b)])).sort();
    for (const station of SUBAGENT_STATIONS) {
      for (const tool of toolsOf(serverSubagent[station], mineSubagent[station])) {
        const key = `subagent_model.${station}.${tool}`;
        rows.push({
          key,
          label: key,
          server: show(own(serverSubagent[station], tool)),
          mine: show(own(mineSubagent[station], tool)),
        });
      }
    }
    for (const tool of toolsOf(serverSubagent.choices, mineSubagent.choices)) {
      const key = `subagent_model.choices.${tool}`;
      rows.push({
        key,
        label: key,
        server: show(entriesToText(own(serverSubagent.choices, tool) ?? [])),
        mine: show(entriesToText(own(mineSubagent.choices, tool) ?? [])),
      });
    }
    return rows;
  };

  /** 各種寫入的訊息落點（衝突重讀失敗、重送失敗時共用）。 */
  const MSG_SETTERS: Record<PendingRemoteWrite["kind"], (message: string | null) => void> = {
    policy: setWfMsg,
    context: setCtxMsg,
    rules: setRulesMsg,
    review: setReviewMsg,
    subagentModel: setSubagentMsg,
    schema: setSchemaMsg,
  };

  /** 重讀 server 最新版並浮出逐欄位對照；重讀失敗時把原因寫到該卡的訊息。 */
  const openConflict = async (pending: PendingRemoteWrite) => {
    try {
      const latest = await settings.readSettings();
      setConflict({ latest, pending, rows: buildConflictRows(latest, pending) });
    } catch (readError) {
      MSG_SETTERS[pending.kind](errorMessage(readError));
    }
  };

  const handleWriteError = async (
    error: unknown,
    pending: PendingRemoteWrite,
  ): Promise<boolean> => {
    if (!isRemote || remoteErrorReason(error) !== "revision_conflict") return false;
    await openConflict(pending);
    return true;
  };

  /** stale 的卡（見 adoptFresh）不直接寫入：adapter 已帶著新 revision，寫入不會再 409，會蓋掉
   * 別人的修改——儲存改為比照 409 浮出對照（openConflict），看過差異再選重載或重送。 */
  const isStale = (kind: CardKind) => isRemote && staleCards.has(kind);

  const saveWorkflow = async () => {
    const fields = policyFields();
    try {
      const next = await settings.writeWorkflowConfig(fields);
      adoptRevision(next);
      adoptPolicy(fields);
      setWfMsg(t("settings.saved"));
    } catch (e) {
      if (await handleWriteError(e, { kind: "policy", fields })) setWfMsg(null);
      else if (!isRemote) {
        // local 失敗有兩種身分：被拒（例如 worktree 掛著時關不掉，檔案沒變）
        // 或技能同步失敗（config 已寫入、新值為正典）。重讀檔案現值——開關以檔案為準，
        // 沒改過的欄位也換成新的，才不會在下次儲存時靜默把政策寫回舊值。
        try {
          const fresh = await settings.readSettings();
          setWorktree(adoptFile.current!(fresh).worktree);
        } catch {
          setWorktree(snap?.workflow.worktree ?? false);
        }
        setWfMsg(errorMessage(e));
      } else {
        // remote 不重讀：adapter 的 readSettings 會靜默採納最新 revision，
        // 之後再存等於帶新 revision 提交過期欄位值、繞過 409 衝突對照。
        // 維持舊 revision，讓併發修改照常走 revision_conflict 對話框。
        setWorktree(snap?.workflow.worktree ?? false);
        setWfMsg(errorMessage(e));
      }
    }
  };

  const beginCtxEdit = () => {
    setDraftContext(contextText);
    setCtxMsg(null);
    setCtxEditing(true);
  };

  /** 按鈕、編輯器內 ⌘S 與頁層 ⌘S 共用的寫入守門：停用時（解析失敗、檢視者、衝突對照中）
   * 不送——衝突對照中 adapter 已採用最新 revision，再送會繞過對照卡蓋掉 server 版；
   * 同一份寫入進行中也不重送。 */
  const guardWrite = async (
    kind: "context" | "rules" | "review" | "subagentModel",
    setSaving: (saving: boolean) => void,
    write: () => Promise<void>,
  ) => {
    if (wfDisabled || conflictOpen.current || writing.current[kind]) return;
    writing.current[kind] = true;
    setSaving(true);
    try {
      await write();
    } finally {
      writing.current[kind] = false;
      setSaving(false);
    }
  };

  const saveContext = () => guardWrite("context", setCtxSaving, async () => {
    // 僅寫 context 鍵（清空＝移除鍵）；產出規則卡對應的 rules 鍵不觸碰。
    const pending = { kind: "context", context: draftContext } as const;
    if (isStale(pending.kind)) {
      setCtxMsg(null);
      await openConflict(pending);
      return;
    }
    try {
      const next = await settings.writeWorkflowContext(draftContext);
      adoptRevision(next);
      setContextText(draftContext);
      setCtxEditing(false);
      setCtxMsg(t("settings.saved"));
    } catch (e) {
      // 寫入失敗：單行錯誤，維持編輯態不遺失輸入。
      if (await handleWriteError(e, pending)) setCtxMsg(null);
      else setCtxMsg(errorMessage(e));
    }
  });

  const beginRulesEdit = () => {
    // 凍結編輯面鍵集（review N4）：編輯期間固定鍵換集不影響編輯中的分節。
    setEditingRuleKeys(snap.workflow.schemaArtifacts);
    setDraftRules(
      Object.fromEntries(
        snap.workflow.schemaArtifacts.map((id) => [id, entriesToText(rules[id] ?? [])]),
      ),
    );
    setRulesMsg(null);
    setRulesEditing(true);
  };

  const saveRules = () => guardWrite("rules", setRulesSaving, async () => {
    // 整份代換 payload：全部固定鍵依 schemaArtifacts 順序送出（空節＝移除鍵、全空＝移除 rules 鍵）；
    // 僅寫 rules 鍵，context 逐字元不變（不經寫入路徑）。
    // 以凍結鍵集送出草稿（review N4）：編輯中固定鍵換集時，草稿仍對應開編輯
    // 當下的分節，不對新鍵送空值。
    const nextRules: Array<[string, string[]]> = editingRuleKeys.map((id) => [
      id,
      keepUnedited(draftRules[id] ?? "", rules[id] ?? []),
    ]);
    // 非凍結鍵的既有分節原樣附上（review R3／N4）：整份代換不得靜默刪掉其他
    // schema 的分節——含編輯期間換入的新固定鍵既有規則。
    for (const [key, entries] of Object.entries(snap.workflow.rules)) {
      if (!editingRuleKeys.includes(key)) nextRules.push([key, entries]);
    }
    const pending = { kind: "rules", rules: nextRules } as const;
    if (isStale(pending.kind)) {
      setRulesMsg(null);
      await openConflict(pending);
      return;
    }
    try {
      const next = await settings.writeWorkflowRules(nextRules);
      adoptRevision(next);
      setRules(Object.fromEntries(nextRules));
      setRulesEditing(false);
      setRulesMsg(t("settings.saved"));
    } catch (e) {
      if (await handleWriteError(e, pending)) setRulesMsg(null);
      else setRulesMsg(errorMessage(e));
    }
  });

  const beginReviewEdit = () => {
    setDraftReview(reviewToDraft(review));
    setReviewMsg(null);
    setReviewEditing(true);
  };

  const saveReview = () => guardWrite("review", setReviewSaving, async () => {
    // 整塊代換、只寫 review 鍵：逐行修剪、空行不寫；移除語意（extend 不寫 baseline、空節移除、
    // 全空移除 review）在 core 落實。
    const nextReview = draftToReview(draftReview, review);
    const pending = { kind: "review", review: nextReview } as const;
    if (isStale(pending.kind)) {
      setReviewMsg(null);
      await openConflict(pending);
      return;
    }
    try {
      const next = await settings.writeWorkflowReview(nextReview);
      adoptRevision(next);
      setReview(nextReview);
      setReviewEditing(false);
      setReviewMsg(t("settings.saved"));
    } catch (e) {
      if (await handleWriteError(e, pending)) setReviewMsg(null);
      else setReviewMsg(errorMessage(e));
    }
  });

  const beginSubagentEdit = () => {
    setDraftSubagent(toDraft(subagentModel, snap.workflow.builtinSubagentModels));
    setSubagentMsg(null);
    setSubagentEditing(true);
  };

  const saveSubagentModel = () => guardWrite("subagentModel", setSubagentSaving, async () => {
    // 整塊代換、只寫 subagent_model 鍵；內容與現值相同時不寫檔——整塊代換會丟掉區塊內的註解。
    const nextModel = fromDraft(draftSubagent, subagentModel);
    if (sameSubagentModel(nextModel, subagentModel)) {
      setSubagentEditing(false);
      setSubagentMsg(null);
      return;
    }
    const pending = { kind: "subagentModel", config: nextModel } as const;
    if (isStale(pending.kind)) {
      setSubagentMsg(null);
      await openConflict(pending);
      return;
    }
    try {
      const next = await settings.writeWorkflowSubagentModel(nextModel);
      adoptRevision(next);
      setSubagentModel(nextModel);
      setSubagentEditing(false);
      setSubagentMsg(t("settings.saved"));
    } catch (e) {
      if (await handleWriteError(e, pending)) setSubagentMsg(null);
      else setSubagentMsg(errorMessage(e));
    }
  });

  /** 產出流程來源層級的顯示詞（package／project／user → 內建／專案／使用者）。 */
  const SCHEMA_SOURCE_LABEL_KEY = {
    package: "settings.schemaSourceBuiltin",
    project: "settings.schemaSourceProject",
    user: "settings.schemaSourceUser",
  } as const;
  const schemaSourceLabel = (source: keyof typeof SCHEMA_SOURCE_LABEL_KEY) =>
    t(SCHEMA_SOURCE_LABEL_KEY[source]);

  /** 引擎 fork 以 project→user→built-in 第一命中解析來源；被同名前層 shadow 的
   * 項不給 fork 入口——按下去複製到的會是前層內容（review R8）。引擎的層命中
   * 只看 schema.yaml 檔案存在，前層壞檔也算 shadow（不看 error）。 */
  const SCHEMA_RESOLUTION_ORDER = { project: 0, user: 1, package: 2 } as const;
  const isResolutionHit = (entry: SchemaEntry) =>
    !schemas.some(
      (s) =>
        s.name === entry.name &&
        SCHEMA_RESOLUTION_ORDER[s.source] < SCHEMA_RESOLUTION_ORDER[entry.source],
    );

  /** 切換／fork／建立／刪除成功後的快照局部採納（review R4／N1／N4）：只更新
   * schema 面與沒改過的值——不走 hydrate，任一卡的編輯態與草稿不得被重設。
   * 產出規則編輯中時，編輯面凍結在 editingRuleKeys（開編輯當下的鍵集），儲存時
   * 換入的新固定鍵規則由非凍結鍵兜底保留。重讀失敗不改報成錯誤：寫入已成功，快照留舊值待下次載入補上。 */
  const refreshSchemaFacts = async () => {
    try {
      const fresh = await settings.readSettings();
      if (isRemote) {
        setSnap(fresh);
        adoptFresh(fresh, "schema");
      } else adoptFile.current!(fresh);
    } catch {
      /* 寫入已成功；重讀失敗容忍。 */
    }
  };

  const switchSchema = async (name: string) => {
    if (name === snap.workflow.schemaName) return;
    setSchemaBusy(true);
    try {
      const next = await settings.writeWorkflowSchema(name);
      adoptRevision(next);
      setSchemaMsg(t("settings.saved"));
      await refreshSchemaFacts();
    } catch (e) {
      // remote revision 落後走衝突對照（review R5）；其餘失敗單行浮出、下拉維持原值。
      if (await handleWriteError(e, { kind: "schema", name })) setSchemaMsg(null);
      else setSchemaMsg(errorMessage(e));
    } finally {
      setSchemaBusy(false);
    }
  };

  /** schema 動作共用骨架（review S3）：執行 → 重拉清單＋局部採納快照（fork／
   * 建立／刪除都可能改變同名 shadow 下的活躍解析，固定鍵一併跟上）→ 已儲存；
   * 失敗單行浮出。 */
  const runSchemaAction = async (action: () => Promise<unknown>) => {
    setSchemaBusy(true);
    try {
      await action();
      showSchemas(await settings.readSchemas());
      await refreshSchemaFacts();
      setSchemaMsg(t("settings.saved"));
    } catch (e) {
      setSchemaMsg(errorMessage(e));
    } finally {
      setSchemaBusy(false);
    }
  };

  const forkSchemaAction = (source: string) => runSchemaAction(() => settings.forkSchema(source));

  const confirmDeleteSchema = () => {
    const name = pendingDeleteSchema;
    setPendingDeleteSchema(null);
    if (name === null) return Promise.resolve();
    return runSchemaAction(() => settings.deleteSchema(name));
  };

  const createSchemaAction = () => {
    // 名稱驗證在引擎（D5）：kebab-case 規則與已存在檢查不在前端重複，錯誤原樣浮出。
    const name = createName.trim();
    if (name === "") return Promise.resolve();
    return runSchemaAction(async () => {
      await settings.createSchema(name);
      setCreateName("");
    });
  };

  const reloadServerVersion = () => {
    if (conflict === null) return;
    hydrate(conflict.latest);
    setConflict(null);
    setCtxMsg(null);
    setRulesMsg(null);
    setReviewMsg(null);
    setSubagentMsg(null);
    setWfMsg(null);
  };

  /** 以最新 revision 重送一筆被擋下的寫入：每種寫入的送出與成功後的採納寫在同一處。 */
  const resend = async (pending: PendingRemoteWrite): Promise<[number | void, () => void]> => {
    switch (pending.kind) {
      case "policy":
        return [await settings.writeWorkflowConfig(pending.fields), () => adoptPolicy(pending.fields)];
      case "context":
        return [
          await settings.writeWorkflowContext(pending.context),
          () => {
            setContextText(pending.context);
            setCtxEditing(false);
          },
        ];
      case "rules":
        return [
          await settings.writeWorkflowRules(pending.rules),
          () => {
            setRules(Object.fromEntries(pending.rules));
            setRulesEditing(false);
          },
        ];
      case "review":
        return [
          await settings.writeWorkflowReview(pending.review),
          () => {
            setReview(pending.review);
            setReviewEditing(false);
          },
        ];
      case "subagentModel":
        return [
          await settings.writeWorkflowSubagentModel(pending.config),
          () => {
            setSubagentModel(pending.config);
            setSubagentEditing(false);
          },
        ];
      case "schema":
        return [await settings.writeWorkflowSchema(pending.name), () => {}];
    }
  };

  const retryConflict = async () => {
    if (conflict === null) return;
    const { latest, pending } = conflict;
    try {
      const [next, adoptSaved] = await resend(pending);
      MSG_SETTERS[pending.kind](t("settings.saved"));
      if (pending.kind === "schema") {
        adoptRevision(next);
        setConflict(null);
        await refreshSchemaFacts();
        return;
      }
      // 以最新 revision 重送成功：快照換成 server 最新版，其他區一併採納（review R8）。
      setSnap(latest);
      adoptFresh(latest, pending.kind);
      adoptSaved();
      setStaleCards((prev) => new Set([...prev].filter((kind) => kind !== pending.kind)));
      adoptRevision(next);
      setConflict(null);
    } catch (error) {
      if (!(await handleWriteError(error, pending))) MSG_SETTERS[pending.kind](errorMessage(error));
    }
  };

  // 未存修改（App 的返回據此先問要不要捨棄）：表單值對照快照，兩張文字卡只看編輯中的草稿。
  const dirty =
    !sameTools(tools, snap.app.tools) ||
    policyDirty ||
    (ctxEditing && draftContext !== contextText) ||
    (rulesEditing && editingRuleKeys.some((id) => (draftRules[id] ?? "") !== entriesToText(rules[id] ?? []))) ||
    (reviewEditing && !sameReview(draftToReview(draftReview, review), review)) ||
    (subagentEditing && !sameSubagentModel(fromDraft(draftSubagent, subagentModel), subagentModel));
  if (changedOutside && !dirty) setChangedOutside(false);

  /** 編輯中的卡也換上新的現值：草稿另外放，取消後看到的才是檔案現在的內容。自己剛存好的
   * 和畫面上的相同，不算被別人改。 */
  adoptFile.current = (fresh) => {
    const was = snap.workflow;
    const w = fresh.workflow;
    // 讀不懂的那一份內容都是預設值，不是檔案真的變成那樣：只記下原因，其他都不動，等修好再換。
    const app = fresh.app.parseError === null ? fresh.app : { ...snap.app, parseError: fresh.app.parseError };
    setTools(mergeTools(snap.app.tools, app.tools));
    // `.speclink.yaml` 讀不懂時連規格在哪個資料夾都不知道，流程設定也一樣。
    if (app.parseError !== null || w.parseError !== null) {
      setSnap({ ...snap, app, workflow: { ...was, parseError: w.parseError } });
      return { changed: !sameTools(app.tools, snap.app.tools), worktree: was.worktree };
    }
    const context = w.context ?? "";
    const same =
      sameTools(app.tools, snap.app.tools) &&
      context.trim() === contextText.trim() &&
      sameRules(w.rules, rules) &&
      w.review.baseline === review.baseline &&
      REVIEW_LISTS.every((list) => sameEntries(w.review[list], review[list])) &&
      sameSubagentModel(w.subagentModel, subagentModel) &&
      (["locale", "specLocale", "tdd", "audit", "worktree", "conversation", "schemaName"] as const).every(
        (key) => w[key] === was[key],
      );
    setSnap(fresh);
    setLocale(unlessEdited(was.locale ?? "", w.locale ?? ""));
    setSpecLocale(unlessEdited(was.specLocale ?? "", w.specLocale ?? ""));
    setTdd(unlessEdited(was.tdd, w.tdd));
    setAudit(unlessEdited(was.audit, w.audit));
    setWorktree(unlessEdited(was.worktree, w.worktree));
    setConversation(unlessEdited(conversationChoice(was.conversation), conversationChoice(w.conversation)));
    setContextText(context);
    setDraftContext(unlessEdited(contextText, context));
    setRules(w.rules);
    setDraftRules((mine) =>
      Object.fromEntries(
        Object.entries(mine).map(([id, text]) => [
          id,
          unlessEdited(entriesToText(rules[id] ?? []), entriesToText(w.rules[id] ?? []))(text),
        ]),
      ),
    );
    setReview(w.review);
    setDraftReview((mine) => {
      const [old, next] = [reviewToDraft(review), reviewToDraft(w.review)];
      const draft = { ...mine, baseline: unlessEdited(old.baseline, next.baseline)(mine.baseline) };
      for (const list of REVIEW_LISTS) draft[list] = unlessEdited(old[list], next[list])(mine[list]);
      return draft;
    });
    setSubagentModel(w.subagentModel);
    setDraftSubagent((mine) =>
      mergeDraft(
        mine,
        toDraft(subagentModel, was.builtinSubagentModels),
        toDraft(w.subagentModel, w.builtinSubagentModels),
      ),
    );
    return { changed: !same, worktree: w.worktree };
  };

  // 頁標題下的 remote 註記：policy revision 與檢視者說明（local 為 null，改顯示檔案鍵）。
  const remoteNote = isRemote
    ? { revision: snap.workflow.revision ?? null, reader: !settings.policyWrite }
    : null;

  const populatedRuleKeys = snap.workflow.schemaArtifacts.filter((id) => (rules[id] ?? []).length > 0);
  // 「整份換掉」且三節皆空：Standards 軸只剩 repo 文件可依——頁內提示，但不擋儲存。
  const reviewDraft = draftToReview(draftReview, review);
  const reviewReplaceEmpty =
    draftReview.baseline === "replace" && REVIEW_LISTS.every((list) => reviewDraft[list].length === 0);
  // 下拉選項：壞項不可選；同名跨層去重（解析語意本就取第一命中）。
  const selectableSchemaNames = Array.from(
    new Set(schemas.filter((s) => s.error === null).map((s) => s.name)),
  );


  // 頁標題下檔案註記的檔名：依專案實際的規格資料夾（desktop-spec-dir-migration D4）。
  const configFile = workflowConfigFile(snap.specDir);

  return {
    settings, snap, isRemote, appDisabled, wfDisabled, dirty, changedOutside, remoteNote, configFile,
    tools, toggleTool, saveApp, appMsg,
    locale, setLocale, specLocale, setSpecLocale, tdd, setTdd, audit, setAudit, worktree, setWorktree,
    conversation, setConversation,
    saveWorkflow, wfMsg,
    contextText, ctxEditing, setCtxEditing, draftContext, setDraftContext, ctxMsg, beginCtxEdit, saveContext, ctxSaving,
    rules, rulesEditing, setRulesEditing, draftRules, setDraftRules, editingRuleKeys, rulesMsg,
    beginRulesEdit, saveRules, rulesSaving, populatedRuleKeys,
    review, reviewEditing, setReviewEditing, draftReview, setDraftReview, reviewMsg,
    beginReviewEdit, saveReview, reviewSaving, reviewReplaceEmpty,
    subagentModel, subagentEditing, setSubagentEditing, draftSubagent, setDraftSubagent, subagentMsg,
    beginSubagentEdit, saveSubagentModel, subagentSaving,
    conflict, reloadServerVersion, retryConflict,
    schemas, expandedSchema, setExpandedSchema, schemaMsg: schemaMsg ?? schemasError, setSchemaMsg, createName, setCreateName,
    pendingDeleteSchema, setPendingDeleteSchema, schemaSourceLabel, isResolutionHit, switchSchema,
    forkSchemaAction, confirmDeleteSchema, createSchemaAction, selectableSchemaNames,
  };
}

export type ProjectSettingsState = NonNullable<ReturnType<typeof useProjectSettings>>;
