import { useEffect, useId, useLayoutEffect, useRef, useState, type FormEvent, type RefObject } from "react";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
  MenuNote,
  useI18n,
} from "@speclink/ui";
import { ChevronDown } from "lucide-react";

import type { AgentsHandle, KnownAgent } from "../agents";
import { choiceParts, effortsOf, effortText, modelLabel, modelText, withModel, type ModelChoice } from "../models";
import { useShowError } from "../showError";
import { isComposing } from "../terminal/keys";
import { ExactInput } from "./ExactInput";

/** 項目多的選單：視窗矮的時候可以捲動。 */
export const TALL_MENU = "max-h-(--radix-dropdown-menu-content-available-height) overflow-y-auto";
/** 裝 `ModelOptions` 或 `EffortOptions` 的選單的大小。 */
export const MODEL_MENU = `max-w-96 ${TALL_MENU}`;

interface ModelPickerProps {
  agent: KnownAgent;
  actions: AgentsHandle;
}

/** 目前的選擇。太長時只截短模型的名稱，思考程度一直看得到。 */
function ChoiceLabel({ choice }: { choice: ModelChoice }) {
  const { t } = useI18n();
  const { name, level } = choiceParts(choice, t);
  return (
    <span className="flex max-w-56 min-w-0">
      <span className="truncate">{name}</span>
      {level && <span className="shrink-0">{level}</span>}
    </span>
  );
}

interface Option {
  value: string;
  name: string;
  note?: string;
}

/** 選單裡的一組選項。選了之後選單不關，可以接著選另一項。 */
function Options({ options }: { options: Option[] }) {
  return options.map(({ value, name, note }) => (
    <DropdownMenuRadioItem key={value} value={value} onSelect={(event) => event.preventDefault()}>
      <span title={name} className="truncate">
        {name}
      </span>
      {note && <MenuNote className="shrink-0">{note}</MenuNote>}
    </DropdownMenuRadioItem>
  ));
}

/** 這種 agent 可以選的模型，沒有讀過就去讀；還有「照 agent 的預設」與保存選擇的動作。 */
function useChoices({ id }: KnownAgent, { models, readModels, setModel }: AgentsHandle) {
  const { t } = useI18n();
  const showError = useShowError();
  useEffect(() => readModels(id), [readModels, id]);
  const usual: Option = { value: "", name: modelText(null, t) };
  return { models: models[id], usual, pick: (choice: ModelChoice) => void setModel(id, choice).catch(showError) };
}

interface ModelOptionsProps extends ModelPickerProps {
  /** 使用者要自己填模型名稱；選單會關閉，所以對話框由外面打開。 */
  onType: () => void;
}

/** 選單的內容：一種 agent 的模型。 */
export function ModelOptions({ agent, actions, onType }: ModelOptionsProps) {
  const { t } = useI18n();
  const status = useId();
  const { models, usual, pick } = useChoices(agent, actions);
  const { model } = agent;
  // 清單回來前後，同一個選項要是同一個元件，焦點才留得住：每一組都只有一份清單。
  const names: Option[] = (models ?? []).map(({ id, name }) => ({ value: id, name }));
  if (model && !names.some(({ value }) => value === model))
    names.unshift({ value: model, name: model, note: models ? t("models.unlisted") : undefined });
  return (
    <>
      <DropdownMenuLabel aria-hidden="true">{t("models.model")}</DropdownMenuLabel>
      {/* 模型可能有上百個，接在後面的要一直看得到。 */}
      <DropdownMenuRadioGroup
        aria-label={t("models.model")}
        aria-describedby={models ? undefined : status}
        className="max-h-64 overflow-y-auto"
        value={model ?? ""}
        onValueChange={(name) => pick(withModel(agent, models, name || null))}
      >
        <Options options={[usual, ...names]} />
      </DropdownMenuRadioGroup>
      {!models && (
        <DropdownMenuLabel id={status}>{t(models === undefined ? "column.reading" : "models.none")}</DropdownMenuLabel>
      )}
      <DropdownMenuItem onSelect={onType}>
        <span className="pl-6.5">{t("models.type")}</span>
      </DropdownMenuItem>
    </>
  );
}

interface EffortOptionsProps extends ModelPickerProps {
  /** 選單裡沒有 `ModelOptions`：清單還在讀或取不到，要在這裡說明。 */
  alone?: boolean;
}

/** 選單的內容：一種 agent 的思考程度，只列出目前的模型支援的。 */
export function EffortOptions({ agent, actions, alone }: EffortOptionsProps) {
  const { t } = useI18n();
  const status = useId();
  const { models, usual, pick } = useChoices(agent, actions);
  const { model, effort } = agent;

  const reading = models === undefined;
  const levels = useRef<HTMLDivElement>(null);
  const wasReading = useRef(reading);
  // 清單回來後，焦點停著的思考程度可能不見了，焦點會掉到頁面上。
  useLayoutEffect(() => {
    const answered = wasReading.current && !reading;
    wasReading.current = reading;
    if (!answered || document.activeElement !== document.body) return;
    levels.current?.querySelector<HTMLElement>("[aria-checked=true]")?.focus();
  }, [reading]);

  const supported = effortsOf(agent, models, model);
  const efforts: Option[] = agent.efforts
    .filter((level) => supported.includes(level) || level === effort)
    .map((level) => ({
      value: level,
      name: effortText(level, t),
      note: supported.includes(level) ? undefined : t("models.unsupported"),
    }));
  return (
    <>
      <DropdownMenuLabel aria-hidden="true">{t("models.effort")}</DropdownMenuLabel>
      <DropdownMenuRadioGroup
        ref={levels}
        aria-label={t("models.effort")}
        aria-describedby={alone && !models ? status : undefined}
        value={effort ?? ""}
        onValueChange={(level) => pick({ model, effort: level || null })}
      >
        <Options options={[usual, ...efforts]} />
      </DropdownMenuRadioGroup>
      {alone && !models && (
        <DropdownMenuLabel id={status}>{t(reading ? "column.reading" : "models.noneForEffort")}</DropdownMenuLabel>
      )}
    </>
  );
}

/** 寫著目前選擇的按鈕，按了選模型與思考程度。 */
export function ModelButton({ agent, actions }: ModelPickerProps) {
  const { t } = useI18n();
  const [typing, setTyping] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button ref={button} type="button" variant="outline" size="sm" aria-label={modelLabel(agent, t)}>
            <ChoiceLabel choice={agent} />
            <ChevronDown aria-hidden="true" className="h-3.5 w-3.5 text-muted-foreground" />
          </Button>
        </DropdownMenuTrigger>
        {/* 選項比按鈕上下剩的空間多，往旁邊展開才放得下。 */}
        <DropdownMenuContent side="left" align="start" className={MODEL_MENU}>
          <ModelOptions agent={agent} actions={actions} onType={() => setTyping(true)} />
          <DropdownMenuSeparator />
          <EffortOptions agent={agent} actions={actions} />
        </DropdownMenuContent>
      </DropdownMenu>
      {typing && (
        <ModelNameDialog agent={agent} actions={actions} opener={button} onClose={() => setTyping(false)} />
      )}
    </>
  );
}

interface ModelNameDialogProps extends ModelPickerProps {
  /** 打開選單的按鈕；選單已經關了，關閉對話框時把焦點還給它。 */
  opener: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
}

/** 自己填模型名稱。每次打開都是目前的那一個。 */
export function ModelNameDialog({ agent, actions, opener, onClose }: ModelNameDialogProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const input = useRef<HTMLInputElement>(null);
  const [name, setName] = useState(agent.model ?? "");
  /** 沒有存好的原因。 */
  const [problem, setProblem] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  /** 對話框還開著；存好之前使用者可能就關掉了。 */
  const shown = useRef(false);
  useEffect(() => {
    shown.current = true;
    return () => void (shown.current = false);
  }, []);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setSaving(true);
    try {
      await actions.setModel(agent.id, withModel(agent, actions.models[agent.id], name.trim() ? name : null));
      if (shown.current) onClose();
    } catch (reason) {
      if (!shown.current) return showError(reason);
      setSaving(false);
      setProblem(String(reason));
      input.current?.focus();
    }
  };

  return (
    <AlertDialog open onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent
        onOpenAutoFocus={(event) => {
          event.preventDefault();
          input.current?.focus();
        }}
        onEscapeKeyDown={(event) => isComposing(event) && event.preventDefault()}
        onCloseAutoFocus={() => opener.current?.focus()}
      >
        <AlertDialogHeader>
          <AlertDialogTitle>{t("models.typeOf").replace("{name}", t(`agent.${agent.id}`))}</AlertDialogTitle>
          <AlertDialogDescription>{t("models.typeDesc")}</AlertDialogDescription>
        </AlertDialogHeader>
        <form onSubmit={(event) => void submit(event)} className="flex flex-col gap-4">
          <div>
            <ExactInput
              ref={input}
              aria-label={t("models.name")}
              className="font-mono"
              value={name}
              readOnly={saving}
              problem={problem && t(problem)}
              onChange={(value) => {
                setName(value);
                setProblem(null);
              }}
            />
          </div>
          <AlertDialogFooter>
            <AlertDialogCancel type="button">{t("common.cancel")}</AlertDialogCancel>
            <Button type="submit" size="toolbar" disabled={saving}>
              {t("models.use")}
            </Button>
          </AlertDialogFooter>
        </form>
      </AlertDialogContent>
    </AlertDialog>
  );
}
