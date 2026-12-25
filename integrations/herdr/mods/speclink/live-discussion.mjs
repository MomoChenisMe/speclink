// 專案裡有沒有這場還沒封存的討論，給 label-skill.mjs 和 pi-labels.ts 用。
// 問 speclink 而不是直接看檔案：連到遠端的專案沒有本機的檔案。
import { execFileSync } from "node:child_process";

// cwd 是事件的資料夾，沒有值時用程序目前的。找不到 speclink、逾時或輸出讀不懂時，當成沒有這場討論。
export const hasDiscussion = (cwd) => (slug) => {
  try {
    const options = { cwd, timeout: 2000, killSignal: "SIGKILL", encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] };
    const { discussions } = JSON.parse(execFileSync("speclink", ["discuss", "list", "--json"], options));
    return discussions.some((d) => d.slug === slug);
  } catch {
    return false;
  }
};
