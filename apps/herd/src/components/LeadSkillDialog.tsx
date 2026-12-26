import { useEffect, useRef, useState } from "react";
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
  useI18n,
} from "@speclink/ui";

import { reasonText } from "../guide";
import { leadSkill, type LeadSkillStatus } from "../leadSkill";

export interface LeadSkillDialogProps {
  skill: LeadSkillStatus;
  /** 加入之後接著開統籌者；按鈕要寫出來。 */
  starts?: boolean;
  onAdded: () => void;
  onClose: () => void;
}

/** 加入統籌用的技能之前詢問：列出它的完整內容與會寫到哪裡。寫不進去時留在這裡說明原因。 */
export function LeadSkillDialog({ skill, starts = false, onAdded, onClose }: LeadSkillDialogProps) {
  const { t } = useI18n();
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  /** 打開它的按鈕；沒有加入時焦點要還給它。 */
  const [opener] = useState(() => document.activeElement as HTMLElement | null);
  const content = useRef<HTMLDivElement>(null);
  // 按鈕停用時會丟掉焦點，之後按 Tab 會跑到對話框後面。
  useEffect(() => {
    if (busy) content.current?.focus();
  }, [busy]);
  const add = async () => {
    setBusy(true);
    try {
      await leadSkill.put(false);
      onAdded();
    } catch (reason) {
      setFailure(String(reason));
      setBusy(false);
    }
  };
  return (
    <AlertDialog open onOpenChange={() => !busy && onClose()}>
      <AlertDialogContent
        ref={content}
        tabIndex={-1}
        className="max-h-[calc(100vh-2rem)] w-[640px] outline-none"
        onCloseAutoFocus={() => opener?.focus()}
      >
        <AlertDialogHeader>
          <AlertDialogTitle>{t("leadSkill.ask")}</AlertDialogTitle>
          <AlertDialogDescription>{t("leadSkill.askDesc")}</AlertDialogDescription>
        </AlertDialogHeader>
        <p className="text-[13px]">
          {t("leadSkill.writesTo")}
          <span className="block break-all font-mono text-xs text-muted-foreground">{skill.path}</span>
        </p>
        <div
          role="region"
          aria-label={t("leadSkill.content")}
          tabIndex={0}
          className="max-h-[360px] min-h-24 overflow-y-auto rounded-lg bg-muted px-3 py-2.5 font-mono text-[11.5px] leading-[1.7]"
        >
          {skill.files.map(({ name, text }) => (
            <section key={name} className="[&+&]:mt-4">
              <h3 className="mb-1 font-semibold">{name}</h3>
              <div className="whitespace-pre-wrap break-words text-muted-foreground">{text.trim()}</div>
            </section>
          ))}
        </div>
        {failure !== null && (
          <Callout role="alert" tone="caution" title={t("consent.failed")} className="my-0 text-[13px]">
            {reasonText(failure, t)}
          </Callout>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel disabled={busy}>{t("consent.notNow")}</AlertDialogCancel>
          <Button type="button" size="toolbar" disabled={busy} onClick={() => void add()}>
            {t(starts ? "consent.first.write" : "leadSkill.add")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
