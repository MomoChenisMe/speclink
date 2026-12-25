import { useEffect, useImperativeHandle, useRef, useState, type ReactNode, type Ref } from "react";
import { Callout, useI18n } from "@speclink/ui";

import { herd, type Refused } from "../herdState";
import { useShowError } from "../showError";
import { startSession, type Phase, type Session, type SessionEvents } from "../terminal/session";
import "@xterm/xterm/css/xterm.css";

export type DropImages = (paths: string[]) => void;

export interface TerminalViewProps {
  address: string;
  /** 主區正在顯示它。不顯示時留著連線與畫面。 */
  shown: boolean;
  /** Speclink Herd 是使用者正在操作的視窗。 */
  focused: boolean;
  /** 使用者每點一次左欄就加一；點同一列時，鍵盤焦點也要回到終端機。 */
  picks: number;
  /** 正在重新連線時的下一步。 */
  offline: ReactNode;
  /** 把拖進來的檔案當成圖片貼上。 */
  dropRef?: Ref<DropImages>;
  /** 貼上文字，不送出；沒有貼時回傳原因。 */
  textRef?: Ref<Session["pasteText"]>;
  onProblem: (address: string, reason: string) => void;
  /** 改說明裡列出的、拖進來沒有貼成的；一個都不剩時收起說明。 */
  onRefused: (address: string, change: (listed: Refused[]) => Refused[]) => void;
  onEnded: (address: string) => void;
}

/** 一個終端機的畫面。 */
export function TerminalView(props: TerminalViewProps) {
  const { address, shown, focused, picks, offline, dropRef, textRef, onProblem, onRefused, onEnded } = props;
  const { t } = useI18n();
  const showError = useShowError();
  const host = useRef<HTMLDivElement>(null);
  const session = useRef<Session | null>(null);
  const [phase, setPhase] = useState<Phase>({ kind: "live" });
  const inputLabel = t("terminal.input").replace("{address}", address);

  const latest = useRef<SessionEvents | null>(null);
  latest.current = {
    onPhase: setPhase,
    onProblem: (reason) => onProblem(address, reason),
    onEnded: () => onEnded(address),
    onOpenUrl: (url) => void herd.openUrl(url).catch(showError),
  };

  useEffect(() => {
    if (!host.current) return;
    const started = startSession(host.current, address, inputLabel, {
      onPhase: (next) => latest.current?.onPhase(next),
      onProblem: (reason) => latest.current?.onProblem(reason),
      onEnded: () => latest.current?.onEnded(),
      onOpenUrl: (url) => latest.current?.onOpenUrl(url),
    });
    session.current = started;
    return () => started.dispose();
  }, [address, inputLabel]);

  useEffect(() => session.current?.update(shown, shown && focused), [address, inputLabel, shown, focused]);

  useEffect(() => {
    if (shown) session.current?.focus();
  }, [shown, picks]);

  /** 依序存到終端機旁邊再貼上路徑，回傳沒有貼成的。 */
  const pasteImages = async (paths: string[]): Promise<Refused[]> => {
    // 拖進來的不是檔案時，一個路徑也沒有。
    if (paths.length === 0) return [{ path: "", reason: "error.notImage" }];
    if (phase.kind !== "live") return paths.map((path) => ({ path, reason: "terminal.dropOffline" }));
    const refused: Refused[] = [];
    let space = "";
    for (const path of paths) {
      try {
        const stored = await herd.dropImage(address, path);
        const offline = session.current!.pasteFile(space + stored);
        if (offline) throw offline;
        space = " ";
      } catch (reason) {
        refused.push({ path, reason: String(reason) });
      }
    }
    return refused;
  };

  /** 還在處理幾次拖放。 */
  const running = useRef(0);

  /** 說明只有一則：前一次還沒處理完時接著用它，處理完了就重新開始。 */
  const dropImages = async (paths: string[]) => {
    const without = (listed: Refused[], again: string[]) => listed.filter(({ path }) => !again.includes(path));
    const isOverlapping = running.current > 0;
    onRefused(address, (listed) => (isOverlapping ? without(listed, paths) : []));
    running.current += 1;
    const refused = await pasteImages(paths);
    running.current -= 1;
    const again = refused.map(({ path }) => path);
    if (refused.length > 0) onRefused(address, (listed) => [...without(listed, again), ...refused]);
  };
  useImperativeHandle(dropRef, () => (paths) => void dropImages(paths));
  useImperativeHandle(textRef, () => (text) => session.current!.pasteText(text));

  return (
    <div
      role="region"
      aria-label={t("main.screen").replace("{address}", address)}
      hidden={!shown}
      className="absolute inset-0"
    >
      <div className="h-full p-2" onClick={() => session.current?.focus()}>
        <div ref={host} className="isolate h-full w-full overflow-hidden" />
      </div>
      {phase.kind !== "live" && (
        // 提示框的底是半透明的，墊一層卡片的底色才蓋得住終端機的字。
        <div className="absolute inset-x-2 top-2 rounded-md bg-card">
          {phase.kind === "reconnecting" ? (
            <Callout role="status" tone="warning" title={t("terminal.reconnecting")} className="my-0 text-[13px]">
              {offline}
            </Callout>
          ) : (
            <Callout role="alert" tone="caution" title={t("terminal.openFailed")} className="my-0 text-[13px]">
              {t(phase.message)}
            </Callout>
          )}
        </div>
      )}
    </div>
  );
}
