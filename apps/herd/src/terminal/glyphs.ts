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

/** WebGL2 規定至少放得下 16 頁；到一半就換，剩下的夠一次大量輸出用。 */
const PAGE_LIMIT = 8;
/** 畫面本身就要這麼多頁時，換完很快又到上限。換一次又要重畫幾千個字，最久約 0.3 秒，所以和上一次至少隔 2 秒。 */
const BUSY_PAGES = 5;
const BUSY_WAIT_MS = 2000;

/** 共用貼圖的終端機，與各自換寫法的函式。 */
const members = new Map<Terminal, () => void>();
/** 換了這一份之後多出來的頁。每個終端機都會回報同一頁，所以以畫布去除重複。 */
const pages = new Set<HTMLCanvasElement>();
/** 目前用的是不是多寫一次 `monospace` 的寫法。 */
let doubled = false;
/** 該換了，等這一格畫完。 */
let due = false;
/** 剛換過，還沒重畫完。這時用掉的頁是畫面本身需要的，再換一次也一樣多。 */
let redrawing = false;
/** 換完重畫就用掉的頁數，也就是畫面本身需要的。 */
let needed = 0;
/** 換過之後又多用了頁而該換，或合併過而可能有字畫錯。 */
let worn = false;
/** 換過之後有新的輸出，或選取改變過。沒有的話，再換一次也一樣。 */
let changed = false;
let renewedAt = 0;
let retry: ReturnType<typeof setTimeout> | undefined;

/**
 * 讓終端機加入共用。失去顯示卡繪製或關掉終端機之前，要先呼叫回傳的函式離開。
 */
export function shareGlyphs(term: Terminal, gpu: WebglAddon): () => void {
  const family = term.options.fontFamily;
  // 設定完全相同的終端機共用一份貼圖。最後的 monospace 多寫一次，畫出來相同，卻會得到另一份。
  const apply = () => {
    term.options.fontFamily = doubled ? `${family}, monospace` : family;
  };
  let frame = 0;
  const swap = () => {
    // 切換終端機時，另一個可能剛換過。
    if (!due) return;
    // 同步輸出時 xterm.js 不畫，下一格再看。結束時它會排重畫，而且排在這裡後面，所以那一格是先換再畫。
    if (term.modes.synchronizedOutputMode) frame = requestAnimationFrame(swap);
    else renew();
  };

  const listening = [
    gpu.onAddTextureAtlasCanvas((page) => {
      pages.add(page);
      if (redrawing || pages.size < PAGE_LIMIT) return;
      if (needed < BUSY_PAGES) due = true;
      // 換完後外掛會自己先畫好常用的字，最多多用一頁，不算。
      else if (pages.size > needed + 1) wear();
    }),
    // 只有合併時才會少一頁，可能已經有字畫錯了。
    gpu.onRemoveTextureAtlasCanvas(() => {
      // 畫面本身就到上限的，馬上換也很快又會合併。
      if (redrawing || needed >= PAGE_LIMIT) {
        wear();
      } else {
        due = true;
        // 選取文字造成的重畫不會送出 onRender，另外再畫一次。
        renewIn(0);
      }
    }),
    // 沒顯示的終端機不會畫，所以這裡一定是主區的那一個。
    term.onRender(() => {
      if (redrawing) {
        redrawing = false;
        needed = pages.size;
      } else if (due) {
        // 換會清空畫面，要在同一格重畫好。同一格裡先登記的先執行，所以先排更換，再請 xterm.js 重畫。
        cancelAnimationFrame(frame);
        frame = requestAnimationFrame(swap);
        redraw(term);
      } else {
        change();
      }
    }),
    term.onSelectionChange(change),
  ];
  members.set(term, apply);
  apply();

  return () => {
    for (const one of listening) one.dispose();
    cancelAnimationFrame(frame);
    members.delete(term);
    if (members.size > 0) return;
    // 沒有人用，貼圖就全部丟掉了，從頭開始。
    reset();
    doubled = redrawing = false;
  };
}

function redraw(term: Terminal) {
  term.refresh(0, term.rows - 1);
}

/** 過 `ms` 毫秒再換；已經在等的就不等了。 */
function renewIn(ms: number) {
  clearTimeout(retry);
  retry = setTimeout(() => {
    retry = undefined;
    due = true;
    // 沒顯示的不會真的畫。
    for (const term of members.keys()) redraw(term);
  }, ms);
}

function wear() {
  worn = true;
  renewSlowly();
}

function change() {
  changed = true;
  renewSlowly();
}

function renewSlowly() {
  if (needed < BUSY_PAGES || !worn || !changed || retry !== undefined) return;
  // 從上一次更換算起：離開很滿的畫面後，`needed` 還是舊的，一般內容不該再等。
  renewIn(renewedAt + BUSY_WAIT_MS - performance.now());
}

function reset() {
  clearTimeout(retry);
  retry = undefined;
  pages.clear();
  needed = 0;
  due = worn = changed = false;
}

function renew() {
  reset();
  renewedAt = performance.now();
  redrawing = true;
  doubled = !doubled;
  // 一次全部換，包含沒顯示的：還有人用的話，舊的貼圖不會丟掉，下次換回這個寫法時又會接到它。
  for (const apply of members.values()) apply();
}
