import { useEffect, useState } from "react";
import { Callout, useI18n } from "@speclink/ui";

import { herd } from "../herdState";

const EVERY_MS = 2000;

/** 一個終端機目前的畫面，每 2 秒讀一次。換終端機時由上層以 key 換成新的一份。 */
export function LastLines({ address }: { address: string }) {
  const { t } = useI18n();
  const [text, setText] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let live = true;
    let reading = false;
    const read = async () => {
      if (reading || document.hidden) return;
      reading = true;
      try {
        const next = await herd.readLastLines(address);
        if (live) {
          setText(next);
          setError(null);
        }
      } catch (reason) {
        if (live) setError(String(reason));
      } finally {
        reading = false;
      }
    };
    void read();
    const timer = setInterval(read, EVERY_MS);
    // 視窗回到前景時不等下一次，立刻更新。
    document.addEventListener("visibilitychange", read);
    return () => {
      live = false;
      clearInterval(timer);
      document.removeEventListener("visibilitychange", read);
    };
  }, [address]);

  if (error) {
    return (
      <Callout role="alert" tone="caution" title={t("main.readFailed")} className="mx-4 text-[13px]">
        {t(error)}
      </Callout>
    );
  }
  return (
    // 反向排列讓捲動位置停在最後一行；內容比畫面短時，mb-auto 把它推回上方。
    <div
      role="region"
      aria-label={t("main.screen").replace("{address}", address)}
      tabIndex={0}
      className="flex min-h-0 flex-1 flex-col-reverse overflow-auto px-4 pb-4"
    >
      <pre className="mb-auto font-mono text-xs leading-5">{text}</pre>
    </div>
  );
}
