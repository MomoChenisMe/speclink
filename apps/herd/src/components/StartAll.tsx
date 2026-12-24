import { Button, Callout, useI18n } from "@speclink/ui";

import type { Batch } from "../work";

/** 「提案中」標題上的按鈕；`count` 是現在能一起開工的數量。 */
export function StartAllButton({ count, onClick }: { count: number; onClick: () => void }) {
  const { t } = useI18n();
  return (
    <Button type="button" variant="secondary" size="sm" onClick={onClick}>
      {t("all.start").replace("{n}", String(count))}
    </Button>
  );
}

/** 整批開工進行到哪裡；停下來時寫出哪一個沒有建好、哪些還沒開工。 */
export function StartAllNotice({ batch, onStop, onDismiss }: { batch: Batch; onStop: () => void; onDismiss: () => void }) {
  const { t } = useI18n();
  const { plans, at, stopped } = batch;
  const name = plans[at].work.change!;
  const rest = plans.slice(at + 1).map(({ work }) => work.change);
  const text = (key: string) => t(key).replace("{name}", name).replace("{n}", String(at + 1)).replace("{total}", String(plans.length));
  const button = (key: string, onClick: () => void) => (
    <Button type="button" variant="outline" size="sm" className="ml-auto" onClick={onClick}>
      {t(key)}
    </Button>
  );
  if (!stopped) {
    return (
      <Callout role="status" tone="note" title={text("all.running")} className="my-0">
        <div className="flex items-center gap-2">
          <span>{text(rest.length > 0 ? "all.waits" : "all.last")}</span>
          {button("all.stop", onStop)}
        </div>
      </Callout>
    );
  }
  return (
    <Callout role="alert" tone="warning" title={text(`all.stopped.${stopped}`)} className="my-0">
      <div className="flex items-center gap-2">
        <span>
          {t(`all.stopped.${stopped}Desc`)}
          {rest.length > 0 && t("all.rest").replace("{names}", rest.join("、"))}
        </span>
        {button("all.dismiss", onDismiss)}
      </div>
    </Callout>
  );
}
