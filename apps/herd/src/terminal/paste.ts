// 貼上：文字去掉控制字元，圖片存到終端機旁邊後貼上檔案的路徑。
import type { Terminal } from "@xterm/xterm";

import { herd } from "../herdState";

/** 和核心存圖片的上限相同。 */
const MAX_IMAGE = 8 * 1024 * 1024;

/** 貼上的文字只留換行與定位字元。留著控制字元的話，貼上的內容可以自己結束貼上，再當成按鍵執行。 */
const withoutControls = (text: string) => text.replace(/[\x00-\x08\x0b\x0c\x0e-\x1f\x7f-\x9f]/g, "");

export interface PasteOptions {
  address: string;
  /** 現在收不收輸入；中斷時不必先存圖片。 */
  isLive: () => boolean;
  /** 圖片沒有存成，附原因。 */
  onProblem: (reason: string) => void;
}

export interface Paste {
  /** 貼上存在終端機旁邊的檔案路徑，不送出。現在不收輸入時不貼，回傳 false。 */
  pasteFile: (path: string) => boolean;
  stop: () => void;
}

/** 接手 `host` 裡的貼上。 */
export function takePaste(term: Terminal, host: HTMLElement, { address, isLive, onProblem }: PasteOptions): Paste {
  let stopped = false;
  const paste = (text: string) => term.paste(withoutControls(text));
  const pasteFile = (path: string) => {
    if (stopped || !isLive()) return false;
    paste(path);
    return true;
  };
  const pasteImage = async (image: File) => {
    if (!isLive()) return;
    try {
      if (image.size > MAX_IMAGE) throw "error.imageTooLarge";
      pasteFile(await herd.putImage(address, new Uint8Array(await image.arrayBuffer())));
    } catch (reason) {
      onProblem(String(reason));
    }
  };
  const onPaste = (event: ClipboardEvent) => {
    event.preventDefault();
    event.stopPropagation();
    const text = event.clipboardData?.getData("text/plain");
    if (text) return paste(text);
    const images = Array.from(event.clipboardData?.items ?? []).filter(({ type }) => type.startsWith("image/"));
    const image = images[0]?.getAsFile();
    if (image) void pasteImage(image);
  };
  host.addEventListener("paste", onPaste, true);
  return {
    pasteFile,
    stop: () => {
      stopped = true;
      host.removeEventListener("paste", onPaste, true);
    },
  };
}
