import { useEffect, useState, type RefObject } from "react";
import { MessageSquareQuote } from "lucide-react";
import { Button, DOC_HEADINGS, useI18n } from "@speclink/ui";

import { detail, type Detail, type HerdDocument } from "../detail";
import { useShowError } from "../showError";

/** 把文字放進 `address` 的輸入區，不送出。沒有放進去時回傳原因。 */
export type GiveText = (address: string, text: string) => string | null;

/** 最多放這麼多個字。 */
const LONGEST = 4000;
/** 按鈕的高度，加上它和選取之間的空隙。 */
const ABOVE = 34;

const oneLine = (text: string) => text.replace(/\s+/g, " ").trim();

/** 選取的開頭在哪一個檔案裡；`tab` 是正在看的那一份。畫面上的內容不是從檔案來的時候是 null。 */
function documentAt({ kind, name }: Detail, tab: string, start: Element): HerdDocument | null {
  if (kind === "discussion") return { kind, name };
  const capability = start.closest<HTMLElement>("[data-spec-cap]")?.dataset.specCap;
  if (capability) return { kind, name, artifact: `specs/${capability}/spec.md` };
  const station = start.closest<HTMLElement>("[data-station]")?.dataset.station;
  if (station) return { kind, name, artifact: `${station}.md` };
  return ["proposal", "design", "tasks"].includes(tab) ? { kind, name, artifact: `${tab}.md` } : null;
}

/** 選取的開頭所在的標題：它自己，或在它前面、離它最近的那一個；前面沒有時是文件的名稱。 */
function headingAt(reading: Element, start: Node): string {
  const before = [...reading.querySelectorAll(`[data-doc-header] h2, ${DOC_HEADINGS}`)].filter(
    // 任務頁藏起來時內容還在。
    (heading) => !heading.closest("[hidden]") && heading.compareDocumentPosition(start) & Node.DOCUMENT_POSITION_FOLLOWING,
  );
  return before.pop()?.textContent?.trim() ?? "";
}

/** 右欄裡選取的範圍；沒有選到文字，或選到右欄外面時是 null。 */
function selectedIn(reading: Element | null | undefined): Range | null {
  const selection = document.getSelection();
  if (!reading || !selection?.rangeCount || !selection.toString().trim()) return null;
  const range = selection.getRangeAt(0);
  return reading.contains(range.commonAncestorContainer) ? range : null;
}

export interface SendSelectionProps {
  /** 右欄的內容；要有定位，按鈕疊在它上面。 */
  area: RefObject<HTMLElement | null>;
  about: Detail;
  /** 正在看的那一份文件。 */
  tab: string;
  project: string;
  /** 要交給的 agent。 */
  address: string;
  onGive: GiveText;
}

/** 在右欄選取文字後出現的「交給 agent」：把出處與文字放進終端機的輸入區，由使用者接著寫要它做什麼。 */
export function SendSelection({ area, about, tab, project, address, onGive }: SendSelectionProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const [place, setPlace] = useState<{ top: number; right: number } | null>(null);
  const [sending, setSending] = useState(false);
  const reading = () => area.current?.querySelector("[data-detail-reading]");

  useEffect(() => {
    let isPicking = false;
    const follow = () => {
      const range = isPicking ? null : selectedIn(reading());
      const end = range && [...range.getClientRects()].filter(({ width }) => width > 0).pop();
      if (!end) return setPlace(null);
      const box = area.current!.getBoundingClientRect();
      // 結尾捲到看不見的地方時，停在邊上。
      const within = (value: number, most: number) => Math.max(8, Math.min(value, most));
      setPlace({
        top: within(end.top - box.top - ABOVE, box.height - ABOVE),
        right: within(box.right - end.right, box.width - 120),
      });
    };
    const press = ({ target }: Event) => {
      isPicking = Boolean(reading()?.contains(target as Node));
      follow();
    };
    const release = () => {
      isPicking = false;
      follow();
    };
    const events: [string, (event: Event) => void][] = [
      ["selectionchange", follow],
      ["scroll", follow],
      ["pointerdown", press],
      ["pointerup", release],
      ["pointercancel", release],
    ];
    for (const [name, listener] of events) document.addEventListener(name, listener, true);
    window.addEventListener("resize", follow);
    return () => {
      for (const [name, listener] of events) document.removeEventListener(name, listener, true);
      window.removeEventListener("resize", follow);
    };
  }, []);

  const send = async () => {
    const range = selectedIn(reading());
    if (!range) return;
    const start = range.startContainer;
    const found = documentAt(about, tab, start instanceof Element ? start : start.parentElement!);
    const heading = headingAt(reading()!, start);
    const chars = Array.from(document.getSelection()!.toString().trim());
    const text = chars.length > LONGEST ? chars.slice(0, LONGEST).join("") + t("side.send.cut") : chars.join("");
    setSending(true);
    // 查不到檔案在哪裡時，寫變更或討論的名稱也看得懂。
    const location = found && (await detail.locate(project, found).catch(() => null));
    setSending(false);
    // 內容是別人寫的：每一行都標成引用，才不會看起來像使用者自己說的話。
    const source = oneLine(`${location?.relative ?? about.name}「${heading}」`);
    const quoted = text.split(/\r\n?|[\n\u2028\u2029]/).map((line) => `> ${line}`);
    const refused = onGive(address, [source, ...quoted, "", ""].join("\n"));
    if (refused) return showError(refused);
    document.getSelection()?.removeAllRanges();
    setPlace(null);
  };

  if (!place) return null;
  return (
    <Button
      type="button"
      size="sm"
      style={place}
      className="absolute z-10"
      disabled={sending}
      // 按下按鈕時不取消選取。
      onMouseDown={(event) => event.preventDefault()}
      onClick={() => void send()}
    >
      <MessageSquareQuote aria-hidden="true" className="h-3.5 w-3.5" />
      {t("side.send")}
    </Button>
  );
}
