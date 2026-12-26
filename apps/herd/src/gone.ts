// 要看的終端機不在左欄時怎麼說。主區與從網址、通知點進來的提示用同一份。
import type { Unlisted } from "./herdState";

/** 還在執行的說它在哪裡，不在了才說已經結束。 */
export function goneText(address: string, unlisted: Unlisted[], t: (key: string) => string) {
  const running = unlisted.find((one) => one.address === address);
  const title = t(running ? "main.unlisted" : "main.ended").replace("{address}", address);
  return { title, description: running && t("main.unlistedDesc").replace("{folder}", () => running.folder) };
}
