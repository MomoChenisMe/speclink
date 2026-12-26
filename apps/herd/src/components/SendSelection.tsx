import { useEffect, useState, type RefObject } from "react";
import { MessageSquareQuote } from "lucide-react";
import { Button, changeArtifactAt, DOC_HEADINGS, useI18n } from "@speclink/ui";

import { detail, type HerdDocument, type SideDoc } from "../detail";
import { oneLine } from "../panelRules";
import { useShowError } from "../showError";

/** 沒有放進去的原因：介面字典的鍵，與寫出來的句子。 */
export interface NotGiven {
  key: string;
  text: string;
}

/** 把文字放進 `address` 的輸入區，不送出。沒有放進去時回傳原因。 */
export type GiveText = (address: string, text: string) => NotGiven | null;

/** 最多放這麼多個字。 */
const LONGEST = 4000;
/** 按鈕的高度，加上它和選取之間的空隙。 */
const ABOVE = 34;
/** 按鈕離邊緣最少這麼遠。 */
const EDGE = 8;
/** 按鈕的寬度，加上它和左邊的空隙；靠近左邊時不會超出去。 */
const BUTTON_WIDTH = 120;

/** 選取的開頭在哪一個檔案裡；畫面上的內容不是從檔案來的時候是 null。 */
function documentAt({ kind, name }: SideDoc, start: Element): HerdDocument | null {
  // 規格的溯源是從它的內容整理出來的。
  if (kind !== "change") return start.closest("[data-doc-tab=trace]") ? null : { kind, name };
  const artifact = changeArtifactAt(start);
  return artifact === null ? null : { kind, name, artifact };
}

/** 選取的開頭所在的標題：它自己，或在它前面、離它最近的那一個；前面沒有時是空的。 */
function headingAt(reading: Element, start: Node): string {
  const before = [...reading.querySelectorAll(`[data-doc-header] h2, [data-scenario] > button, ${DOC_HEADINGS}`)].filter(
    (heading) =>
      // 任務頁藏起來時內容還在。
      !heading.closest("[hidden]") &&
      // 品質頁一輪一張卡，標題只管那張卡裡的文字。
      heading.closest("[data-quality-round]")?.contains(start) !== false &&
      heading.compareDocumentPosition(start) & Node.DOCUMENT_POSITION_FOLLOWING,
  );
  return before.pop()?.textContent?.trim() ?? "";
}

/** `area` 裡選取的範圍；沒有選到文字，或也選到外面的文字時是 null。 */
function selectedIn(area: Element | null): Range | null {
  const reading = readingIn(area);
  const selection = document.getSelection();
  if (!reading || !selection?.rangeCount || !selection.toString().trim()) return null;
  const range = selection.getRangeAt(0).cloneRange();
  if (!reading.contains(range.startContainer)) return null;
  if (reading.contains(range.endContainer)) return range;
  // 連點三下選最後一段時，結尾會落在外面下一段的開頭，沒有多選到字。
  const outside = document.createRange();
  outside.setStartAfter(area!);
  if (outside.comparePoint(range.endContainer, range.endOffset) >= 0) outside.setEnd(range.endContainer, range.endOffset);
  if (outside.toString().trim()) return null;
  range.setEndAfter(reading.lastChild!);
  return range;
}

const readingIn = (area: Element | null) => area?.querySelector("[data-detail-reading]");

export interface SendSelectionProps {
  /** 右欄的內容；要有定位，按鈕疊在它上面。 */
  area: RefObject<HTMLElement | null>;
  about: SideDoc;
  project: string;
  /** 要交給的 agent。 */
  address: string;
  onGive: GiveText;
}

/** 在右欄選取文字後出現的「交給 agent」：把出處與文字放進終端機的輸入區，由使用者接著寫要它做什麼。 */
export function SendSelection({ area, about, project, address, onGive }: SendSelectionProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const [place, setPlace] = useState<{ top: number; right: number } | null>(null);
  const [sending, setSending] = useState(false);

  useEffect(() => {
    let isPicking = false;
    const follow = () => {
      const range = isPicking ? null : selectedIn(area.current);
      if (!range) return setPlace(null);
      const view = readingIn(area.current)!.getBoundingClientRect();
      // 跟著看得見的最後一行；整段都捲出去時收起來，捲回來再出現。
      const end = [...range.getClientRects()].filter(({ width, top, bottom }) => width > 0 && bottom > view.top && top < view.bottom).pop();
      if (!end) return setPlace(null);
      const box = area.current!.getBoundingClientRect();
      const within = (value: number, least: number, most: number) => Math.max(least, Math.min(value, most));
      setPlace({
        // 閱讀區上面是文件清單，不能蓋住。
        top: within(end.top - box.top - ABOVE, view.top - box.top + EDGE, box.height - ABOVE),
        right: within(box.right - end.right, EDGE, box.width - BUTTON_WIDTH),
      });
    };
    const press = (event: Event) => {
      const { target, button, ctrlKey } = event as PointerEvent;
      // 按右鍵是打開選單，選取還在；選單會收走放開的那一下。
      isPicking = button === 0 && !ctrlKey && Boolean(readingIn(area.current)?.contains(target as Node));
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
    // 文件自動重讀後，選到的內容可能換了位置或不見了。
    const changed = new MutationObserver(follow);
    changed.observe(area.current!, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["hidden"] });
    return () => {
      changed.disconnect();
      for (const [name, listener] of events) document.removeEventListener(name, listener, true);
      window.removeEventListener("resize", follow);
    };
  }, []);

  const send = async () => {
    const range = selectedIn(area.current);
    if (!range) return setPlace(null);
    const start = range.startContainer;
    const found = documentAt(about, start instanceof Element ? start : start.parentElement!);
    const heading = headingAt(readingIn(area.current)!, start);
    const selection = document.getSelection()!;
    // 結尾在外面時收回來，才不會帶到外面的字，例如這顆按鈕的。
    selection.setBaseAndExtent(start, range.startOffset, range.endContainer, range.endOffset);
    const chars = Array.from(selection.toString().trim());
    const text = chars.length > LONGEST ? chars.slice(0, LONGEST).join("") + t("side.send.cut") : chars.join("");
    setSending(true);
    // 查不到檔案在哪裡時，寫變更或討論的名稱也看得懂。
    const location = found && (await detail.locate(project, found).catch(() => null));
    setSending(false);
    // 內容是別人寫的：每一行都標成引用，才不會看起來像使用者自己說的話。
    const source = oneLine(`${location?.relative ?? about.name}${heading && `「${heading}」`}`);
    const quoted = text.split(/\r\n?|[\n\u2028\u2029]/).map((line) => `> ${line}`);
    const refused = onGive(address, [source, ...quoted, "", ""].join("\n"));
    if (refused) return showError(refused.text);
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
