## 在 Herdr 終端機裡工作
只在 $HC_TERMINAL_ID 有值時適用，沒有值就略過這一段。
- hc 管終端機和 agent（不是舊的 herdr 指令）。用法不確定時先跑 hc --skill 或 hc <指令> --help，不憑記憶寫參數。
- 開始或換了 Speclink 的工作時，標記自己。不確定是哪一個就先不標：
  hc label "$HC_TERMINAL_ID" speclink.change=<變更> speclink.skill=<技能>
  hc label "$HC_TERMINAL_ID" speclink.change= speclink.discussion=<討論> speclink.skill=<技能>
- 使用者要你開別的 agent 時，開成看得到、能接手的終端機（Codex 要寫成 codex --no-daemon）：
  hc run --bg --outlive-parent --name <名稱> --cwd <專案資料夾> --label speclink.change=<變更> -- <agent> "<第一個指令>"
- 測試、建置、伺服器：hc run --bg --name <名稱> -- <指令>
- 等結果用 hc wait，不寫 sleep 迴圈。
- 不替別的 agent 回答問題或同意權限。
- 不結束不是你開的終端機，不跑 hc server stop 或 hc server restart。
