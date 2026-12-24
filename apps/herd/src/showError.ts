import { useCallback } from "react";
import { useI18n } from "@speclink/ui";
import { toast } from "sonner";

/** 以提示說明動作失敗的原因：介面字典的鍵，或系統與 hc 的原文。 */
export function useShowError() {
  const { t } = useI18n();
  return useCallback((reason: unknown) => void toast.error(t(String(reason))), [t]);
}
