import { useState } from "react";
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

import { useDialogFocus } from "../dialogFocus";
import { reasonText } from "../guide";
import { leadSkill, type LeadSkillStatus } from "../leadSkill";
import { WrittenContent } from "./WrittenContent";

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
  const focus = useDialogFocus(busy);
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
      <AlertDialogContent {...focus} className="max-h-[calc(100vh-2rem)] w-[640px] outline-none">
        <AlertDialogHeader>
          <AlertDialogTitle>{t("leadSkill.ask")}</AlertDialogTitle>
          <AlertDialogDescription>{t("leadSkill.askDesc")}</AlertDialogDescription>
        </AlertDialogHeader>
        <p className="text-[13px]">
          {t("leadSkill.writesTo")}
          <span className="block break-all font-mono text-xs text-muted-foreground">{skill.path}</span>
        </p>
        <WrittenContent label={t("leadSkill.content")} className="max-h-[360px]">
          {skill.files.map(({ name, text }) => (
            <section key={name} className="[&+&]:mt-4">
              <h3 className="mb-1 font-semibold">{name}</h3>
              <div className="whitespace-pre-wrap break-words text-muted-foreground">{text.trim()}</div>
            </section>
          ))}
        </WrittenContent>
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
