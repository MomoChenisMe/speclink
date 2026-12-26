// 要看的終端機不在左欄時怎麼說。主區與從網址、通知點進來的提示用同一份。
import type { Unlisted } from "./herdState";

/** 有 `running` 時它還在執行，說它在哪裡；沒有才說已經結束。 */
export function notShownText(address: string, running: Unlisted | undefined, t: (key: string) => string) {
  const title = t(running ? "main.unlisted" : "main.ended").replace("{address}", address);
  return { title, description: running && t("main.unlistedDesc").replace("{folder}", () => running.folder) };
}
