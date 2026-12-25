import { useEffect, type CSSProperties } from "react";
import { Button, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import type { CoreUpdateHandle, CoreUpdateState } from "../coreUpdate";
import { UNTIL_CLOSED } from "../showError";
import { newVersionText } from "./CoreUpdateNotice";

/** 有新版時右下角的提示卡，留到使用者按下按鈕。它是 app 的通知之一，和其他通知排在一起，不會互相蓋住。 */
export function CoreUpdateCard({ update }: { update: CoreUpdateHandle }) {
  const { state, announced } = update;
  useEffect(() => {
    if (!state || !announced) return;
    // 每次出現都是新的一則：剛收起的那一則還在淡出時，用同一個編號叫不回來。
    const id = toast(<Content state={state} update={update} />, {
      ...UNTIL_CLOSED,
      dismissible: false,
      closeButton: false,
      classNames: { content: "w-full" },
      style: { "--width": "330px" } as CSSProperties,
    });
    return () => void toast.dismiss(id);
    // 只看卡片上寫的：其他的（例如上次檢查的時間）變了時不必重新出現。`update` 的動作不看當下的內容，用舊的也一樣。
  }, [announced, state?.kind, state?.current, state?.latest]);
  return null;
}

function Content({ state, update }: { state: CoreUpdateState; update: CoreUpdateHandle }) {
  const { t } = useI18n();
  const { kind, current, latest } = state;
  return (
    <div role="status" className="flex flex-col gap-0.5">
      <p className="font-semibold">{newVersionText(state, t)}</p>
      <p className="font-normal text-muted-foreground">{t(`update.card.${kind}`).replace("{version}", current ?? "")}</p>
      <div className="mt-2 flex gap-2">
        {kind === "available" && (
          <Button type="button" variant="outline" size="sm" onClick={() => void update.update()}>
            {t("update.start")}
          </Button>
        )}
        <Button type="button" variant="outline" size="sm" onClick={update.show}>
          {t("update.whatChanged")}
        </Button>
        <Button type="button" variant="outline" size="sm" className="ml-auto" onClick={() => update.acknowledge(latest)}>
          {t("update.gotIt")}
        </Button>
      </div>
    </div>
  );
}
