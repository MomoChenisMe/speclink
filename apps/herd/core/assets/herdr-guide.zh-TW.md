## 在 Herdr 終端機裡工作
只在 $HC_TERMINAL_ID 有值時適用，沒有值就略過這一段。
- hc 管終端機和 agent（不是舊的 herdr 指令）。用法不確定時先跑 hc --skill 或 hc <指令> --help，不憑記憶寫參數。
- 收到工作後，先標記自己在做什麼，再開始做；換了工作就重新標記。使用者的左欄靠它寫出名稱：
  變更：hc label "$HC_TERMINAL_ID" speclink.change=<變更> speclink.discussion= speclink.skill=<技能> speclink-herd.task=
  討論：hc label "$HC_TERMINAL_ID" speclink.change= speclink.discussion=<討論> speclink.skill=<技能> speclink-herd.task=
  其他：hc label "$HC_TERMINAL_ID" speclink.change= speclink.discussion= speclink.skill= speclink-herd.task="<一句話>"
- 討論的名稱一想好就標，不等記錄建立。還不知道是哪個變更時，先只標 speclink.skill、清掉其他三個，知道了再補。<一句話>用使用者的語言寫在做什麼，一行以內。
- 使用者要你開別的 agent 時，開成看得到、能接手的終端機（Codex 要寫成 codex --no-daemon）：
  hc run --bg --outlive-parent --name <名稱> --cwd <專案資料夾> --label speclink.change=<變更> -- <agent> "<第一個指令>"
  不是做變更時，--label 改用 speclink-herd.task="<一句話>"。
- 測試、建置、伺服器：hc run --bg --name <名稱> -- <指令>
- 等結果用 hc wait，不寫 sleep 迴圈。
- 不替別的 agent 回答問題或同意權限。
- 不結束不是你開的終端機，不跑 hc server stop 或 hc server restart。
