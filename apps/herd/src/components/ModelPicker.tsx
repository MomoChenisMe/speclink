import { useEffect, useId, useRef, useState, type FormEvent, type RefObject } from "react";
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
  Input,
  useI18n,
} from "@speclink/ui";
import { ChevronDown } from "lucide-react";

import type { AgentsHandle, KnownAgent } from "../agents";
import { choiceParts, effortsOf, effortText, modelLabel, withModel, type ModelChoice } from "../models";
import { useShowError } from "../showError";

/** 裝 `ModelPicker` 的選單的大小：視窗矮的時候可以捲動。 */
export const MODEL_MENU = "max-w-96 max-h-(--radix-dropdown-menu-content-available-height) overflow-y-auto";

interface ModelPickerProps {
  agent: KnownAgent;
  actions: AgentsHandle;
  /** 使用者要自己填模型名稱；選單會關閉，所以對話框由外面打開。 */
  onType: () => void;
}

/** 目前的選擇。太長時只截短模型的名稱，思考程度一直看得到。 */
export function ChoiceLabel({ choice }: { choice: ModelChoice }) {
  const { t } = useI18n();
  const { name, level } = choiceParts(choice, t);
  return (
    <span className="flex max-w-56 min-w-0">
      <span className="truncate">{name}</span>
      {level && <span className="shrink-0">{level}</span>}
    </span>
  );
}

/** 選單的內容：一種 agent 的模型與思考程度。選了之後選單不關，可以接著選另一項。 */
export function ModelPicker({ agent, actions, onType }: ModelPickerProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const status = useId();
  const { readModels, setModel } = actions;
  const { id, model, effort } = agent;
  useEffect(() => readModels(id), [readModels, id]);

  const models = actions.models[id];
  const listed = models?.some((one) => one.id === model);
  const efforts = effortsOf(agent, models, model);
  const pick = (choice: ModelChoice) => void setModel(id, choice).catch(showError);
  const item = (value: string, name: string, note?: string) => (
    <DropdownMenuRadioItem key={value} value={value} onSelect={(event) => event.preventDefault()}>
      <span title={name} className="truncate">
        {name}
      </span>
      {note && <span className="ml-auto shrink-0 text-xs text-muted-foreground">{note}</span>}
    </DropdownMenuRadioItem>
  );
  return (
    <>
      <DropdownMenuLabel aria-hidden="true">{t("models.model")}</DropdownMenuLabel>
      {/* 模型可能有上百個，思考程度要一直看得到。 */}
      <DropdownMenuRadioGroup
        aria-label={t("models.model")}
        aria-describedby={models ? undefined : status}
        className="max-h-64 overflow-y-auto"
        value={model ?? ""}
        onValueChange={(name) => pick(withModel(agent, models, name || null))}
      >
        {item("", t("models.default"))}
        {model && !listed && item(model, model, models ? t("models.unlisted") : undefined)}
        {models?.map((one) => item(one.id, one.name))}
      </DropdownMenuRadioGroup>
      {!models && (
        <DropdownMenuLabel id={status}>{t(models === null ? "models.none" : "column.reading")}</DropdownMenuLabel>
      )}
      <DropdownMenuItem onSelect={onType}>
        <span className="pl-6.5">{t("models.type")}</span>
      </DropdownMenuItem>
      <DropdownMenuSeparator />
      <DropdownMenuLabel aria-hidden="true">{t("models.effort")}</DropdownMenuLabel>
      <DropdownMenuRadioGroup
        aria-label={t("models.effort")}
        value={effort ?? ""}
        onValueChange={(level) => pick({ model, effort: level || null })}
      >
        {item("", t("models.default"))}
        {efforts.map((level) => item(level, effortText(level, t)))}
        {effort && !efforts.includes(effort) && item(effort, effortText(effort, t))}
      </DropdownMenuRadioGroup>
    </>
  );
}

/** 寫著目前選擇的按鈕，按了選模型與思考程度。 */
export function ModelButton({ agent, actions }: Omit<ModelPickerProps, "onType">) {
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
          <ModelPicker agent={agent} actions={actions} onType={() => setTyping(true)} />
        </DropdownMenuContent>
      </DropdownMenu>
      {typing && (
        <ModelNameDialog agent={agent} actions={actions} opener={button} onClose={() => setTyping(false)} />
      )}
    </>
  );
}

interface ModelNameDialogProps extends Omit<ModelPickerProps, "onType"> {
  /** 打開選單的按鈕；選單已經關了，關閉對話框時把焦點還給它。 */
  opener: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
}

/** 自己填模型名稱。每次打開都是目前的那一個。 */
export function ModelNameDialog({ agent, actions, opener, onClose }: ModelNameDialogProps) {
  const { t } = useI18n();
  const id = useId();
  const input = useRef<HTMLInputElement>(null);
  const [name, setName] = useState(agent.model ?? "");
  /** 沒有存好的原因。 */
  const [problem, setProblem] = useState<string | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    try {
      await actions.setModel(agent.id, withModel(agent, actions.models[agent.id], name.trim() ? name : null));
      onClose();
    } catch (reason) {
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
        onCloseAutoFocus={() => opener.current?.focus()}
      >
        <AlertDialogHeader>
          <AlertDialogTitle>{t("models.typeOf").replace("{name}", t(`agent.${agent.id}`))}</AlertDialogTitle>
          <AlertDialogDescription>{t("models.typeDesc")}</AlertDialogDescription>
        </AlertDialogHeader>
        <form onSubmit={(event) => void submit(event)} className="flex flex-col gap-4">
          <div>
            <Input
              ref={input}
              aria-label={t("models.name")}
              className="font-mono"
              value={name}
              autoComplete="off"
              autoCapitalize="off"
              autoCorrect="off"
              spellCheck={false}
              aria-invalid={problem !== null || undefined}
              aria-describedby={problem === null ? undefined : id}
              onChange={({ target }) => {
                setName(target.value);
                setProblem(null);
              }}
            />
            {problem !== null && (
              <p id={id} role="alert" className="mt-1 text-xs text-destructive">
                {t(problem)}
              </p>
            )}
          </div>
          <AlertDialogFooter>
            <AlertDialogCancel type="button">{t("common.cancel")}</AlertDialogCancel>
            <Button type="submit">{t("models.use")}</Button>
          </AlertDialogFooter>
        </form>
      </AlertDialogContent>
    </AlertDialog>
  );
}
