import { SEMANTIC_SURFACE } from "../tone";

/**
 * 命中高亮（design D7）：以不分大小寫子字串定位 query 於 text 的首個命中，
 * 命中原文以 mark 標示（琥珀底、不改字色——「注意這裡」屬警示層級，主色留給
 * 連結與互動）。無 query 或無連續子字串命中（僅模糊命中）時原樣輸出、不高亮。
 * query 給陣列時是分開比對的幾個詞：每個詞的每一處都標。
 */
export function HighlightText({ text, query }: { text: string; query?: string | string[] }) {
  if (Array.isArray(query)) return <EveryWord text={text} words={query} />;
  const q = (query ?? "").trim().toLowerCase();
  if (!q) return <>{text}</>;
  const idx = text.toLowerCase().indexOf(q);
  if (idx < 0) return <>{text}</>;
  return (
    <>
      {text.slice(0, idx)}
      <Hit>{text.slice(idx, idx + q.length)}</Hit>
      {text.slice(idx + q.length)}
    </>
  );
}

function EveryWord({ text, words }: { text: string; words: string[] }) {
  // 長的在前：一個詞包含另一個時標長的。
  const sorted = words.filter(Boolean).sort((a, b) => b.length - a.length);
  if (sorted.length === 0) return <>{text}</>;
  const any = new RegExp(`(${sorted.map((word) => word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|")})`, "gi");
  // 樣式只有一個括號，所以切開之後奇數項是符合的。
  return <>{text.split(any).map((part, at) => (at % 2 === 1 ? <Hit key={at}>{part}</Hit> : part))}</>;
}

function Hit({ children }: { children: string }) {
  return <mark className={`rounded-sm text-inherit ${SEMANTIC_SURFACE.warning}`}>{children}</mark>;
}
