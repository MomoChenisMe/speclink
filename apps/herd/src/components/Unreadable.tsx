import { Button, Callout, useI18n } from "@speclink/ui";

/** 一頁的清單讀不到時的原因；上一次讀到的內容還在下面。 */
export function Unreadable({ reason, onRetry }: { reason: string; onRetry: () => void }) {
  const { t } = useI18n();
  return (
    <Callout role="alert" tone="warning" title={t("library.unreadable")} className="my-0 shrink-0">
      <span className="flex flex-col items-start gap-1.5">
        <span>{t(reason)}</span>
        <Button type="button" variant="outline" size="sm" onClick={onRetry}>
          {t("library.retry")}
        </Button>
      </span>
    </Callout>
  );
}
