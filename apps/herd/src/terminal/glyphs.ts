// 讓終端機用久了，早先顯示過的字不會變成別的字的碎片。
//
// @xterm/addon-webgl 0.19.0 把每個字畫一次，存在「字形貼圖」裡重複使用。貼圖的頁數有上限（macOS 是 16 頁），
// 用完時它把四頁併成一頁，但換了位置的頁可能沒有重新傳給顯示卡，那些頁上的字就畫錯。這裡在用到一半時
// 換一份新的貼圖，不讓它走到合併。
//
// 上游在 0.19.0 之後修正：xterm.js 的 #5883、#6042、#6043、#6055。升級到包含這四個的正式版時，刪掉這個檔，
// 並重跑變更 fix-herd-terminal-garbled-text 設計 D5 的比對。
import type { WebglAddon } from "@xterm/addon-webgl";
import type { Terminal } from "@xterm/xterm";

/** WebGL2 規定至少放得下 16 頁；一半時就換，留下的一半夠一次大量輸出用。 */
const PAGE_LIMIT = 8;
/** 程式正在同步輸出時，隔多久再看一次、最多看幾次，合計約 0.3 秒。 */
const SYNC_WAIT_MS = 16;
const SYNC_WAITS = 20;

/** 共用貼圖的終端機，與各自換寫法的函式。 */
const members = new Map<Terminal, () => void>();
/** 換了這一份之後多出來的頁。每個終端機都會回報同一頁，所以以畫布去除重複。 */
const pages = new Set<HTMLCanvasElement>();
/** 目前用的是不是多寫一次 `monospace` 的寫法。 */
let doubled = false;
let waiting: ReturnType<typeof setTimeout> | undefined;

/**
 * 讓終端機加入共用。失去顯示卡繪製或關掉終端機之前，要先呼叫回傳的函式離開。
 */
export function shareGlyphs(term: Terminal, gpu: WebglAddon): () => void {
  const family = term.options.fontFamily;
  // 設定完全相同的終端機共用一份貼圖。最後的 monospace 多寫一次，畫出來相同，卻會得到另一份。
  const apply = () => {
    term.options.fontFamily = doubled ? `${family}, monospace` : family;
  };
  const listening = [
    gpu.onAddTextureAtlasCanvas((page) => {
      pages.add(page);
      if (pages.size >= PAGE_LIMIT) renewSoon();
    }),
    // 只有合併時才會少一頁：已經有字畫錯了，馬上換。
    gpu.onRemoveTextureAtlasCanvas(renewSoon),
  ];
  members.set(term, apply);
  apply();

  return () => {
    for (const one of listening) one.dispose();
    if (!members.delete(term) || members.size > 0) return;
    // 沒有人用，貼圖就全部丟掉了，從頭開始。
    clearTimeout(waiting);
    waiting = undefined;
    pages.clear();
    doubled = false;
  };
}

/** 換會清空畫面，xterm.js 在下一格重畫。這時可能正在畫，所以排成下一個工作。 */
function renewSoon() {
  waiting ??= setTimeout(renew, 0, SYNC_WAITS);
}

function renew(waits: number) {
  // 同步輸出時 xterm.js 要等它結束才重畫，現在換會留下空白。
  const syncing = [...members.keys()].some((term) => term.modes.synchronizedOutputMode);
  if (syncing && waits > 0) {
    waiting = setTimeout(renew, SYNC_WAIT_MS, waits - 1);
    return;
  }
  waiting = undefined;
  pages.clear();
  doubled = !doubled;
  // 一次全部換，包含沒顯示的：還有人用的話，舊的貼圖不會丟掉，下次換回這個寫法時又會接到它。
  for (const apply of members.values()) apply();
}
