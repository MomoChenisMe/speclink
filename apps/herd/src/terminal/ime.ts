// 補上 xterm.js 6.0.0 在 WebKit 裡的輸入法缺口。升版時逐一關掉重測。
import type { Terminal } from "@xterm/xterm";

import { isComposing } from "./keys";

/** xterm.js 送出一個字最多需要的時間，超過就當成它漏掉了。 */
const WAIT_MS = 30;
const MODIFIERS = ["Shift", "Control", "Alt", "Meta", "CapsLock"];

/**
 * 輸入法開著時打的符號（例如 Shift+1），xterm.js 會丟掉（它的 issue 5374 與 5887）。
 * 輸入框收到的每一段文字，等一下仍沒看到它送出，就由這裡送。
 */
function sendMissedText(term: Terminal, box: HTMLElement): () => void {
  // 還沒對上輸入框文字的送出內容；按下一個鍵就重新開始。
  let sent: string[] = [];
  let waiting: { text: string; timer: ReturnType<typeof setTimeout> }[] = [];
  let resending = false;

  const resend = (text: string) => {
    resending = true;
    term.input(text);
    resending = false;
  };
  const onKeyDown = ({ key, keyCode }: KeyboardEvent) => {
    sent = [];
    // 輸入法處理的鍵（229）跟在它自己的文字後面；其他的鍵在文字之後才按，文字要先送。
    if (keyCode === 229 || MODIFIERS.includes(key)) return;
    for (const { text, timer } of waiting.splice(0)) {
      clearTimeout(timer);
      resend(text);
    }
  };
  const onInput = (event: Event) => {
    const { data, inputType, isComposing } = event as InputEvent;
    if (inputType !== "insertText" || !data || isComposing) return;
    const already = sent.findIndex((text) => text.includes(data));
    if (already >= 0) {
      sent.splice(already, 1);
      return;
    }
    const timer = setTimeout(() => {
      waiting = waiting.filter((one) => one.timer !== timer);
      resend(data);
    }, WAIT_MS);
    waiting.push({ text: data, timer });
  };
  const sending = term.onData((text) => {
    // 按鍵的編碼與自動回覆，不是文字。
    if (resending || text.startsWith("\x1b")) return;
    const match = waiting.findIndex((one) => text.includes(one.text));
    if (match >= 0) clearTimeout(waiting.splice(match, 1)[0].timer);
    else sent.push(text);
  });

  // 在外層先聽到，xterm.js 在輸入框上的處理都排在後面。
  box.addEventListener("keydown", onKeyDown, true);
  box.addEventListener("input", onInput, true);
  return () => {
    box.removeEventListener("keydown", onKeyDown, true);
    box.removeEventListener("input", onInput, true);
    sending.dispose();
    for (const { timer } of waiting) clearTimeout(timer);
  };
}

/**
 * xterm.js 的輸入框留著打過的字，它從最後面開始讀新的字。⌘← 與 ⌘A 會移動裡面的游標，
 * 接下來用輸入法打的字就不在最後面，會送成別的字；所以按 ⌘ 時先清空。
 */
function forgetTypedText(term: Terminal, box: HTMLElement): () => void {
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.metaKey && !isComposing(event) && term.textarea) term.textarea.value = "";
  };
  box.addEventListener("keydown", onKeyDown, true);
  return () => box.removeEventListener("keydown", onKeyDown, true);
}

/** 選字的文字超出右緣時往左移，輸入框跟著移，候選字視窗的位置才對。 */
function keepCompositionInside(term: Terminal, box: HTMLElement): () => void {
  const view = box.querySelector<HTMLElement>(".composition-view");
  const screen = box.querySelector<HTMLElement>(".xterm-screen");
  const area = term.textarea;
  if (!view || !screen || !area) return () => {};
  const observer = new MutationObserver(() => {
    if (!view.classList.contains("active")) return;
    const room = screen.offsetWidth - view.offsetWidth;
    if (parseFloat(view.style.left) <= room) return;
    const left = `${Math.max(0, room)}px`;
    if (view.style.left !== left) view.style.left = left;
    if (area.style.left !== left) area.style.left = left;
  });
  observer.observe(view, { attributes: true, attributeFilter: ["class", "style"], childList: true });
  observer.observe(area, { attributes: true, attributeFilter: ["style"] });
  return () => observer.disconnect();
}

/** 終端機的外層都不該捲動；WebKit 為了讓輸入框看得見會去捲它們，把整張卡推走。 */
function keepOuterStill(box: HTMLElement): () => void {
  const onScroll = ({ target }: Event) => {
    const outer = target === document ? document.scrollingElement : target;
    if (outer instanceof Element && outer !== box && outer.contains(box)) {
      if (outer.scrollLeft) outer.scrollLeft = 0;
      if (outer.scrollTop) outer.scrollTop = 0;
    }
  };
  document.addEventListener("scroll", onScroll, true);
  return () => document.removeEventListener("scroll", onScroll, true);
}

/** `box` 是終端機打開在裡面的元素。回傳停止的函式。 */
export function fixIme(term: Terminal, box: HTMLElement): () => void {
  const stops = [
    sendMissedText(term, box),
    forgetTypedText(term, box),
    keepCompositionInside(term, box),
    keepOuterStill(box),
  ];
  return () => stops.forEach((stop) => stop());
}
