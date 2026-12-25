import { useEffect, useRef, useState, type Dispatch, type SetStateAction } from "react";

/**
 * 詳情頁的文件載入：開啟時全量載入、世代遞增時就地重載（不清空）。`load` 收到「此回應仍是最新」
 * 的檢查——回應晚到且已被後一次載入取代即丟棄（latest-wins）。換目標由呼叫端以 key 重掛處理。
 */
export function useGenerationLoad(gen: number, load: (isLatest: () => boolean) => void) {
  const seq = useRef(0);
  const loadedGen = useRef(-1);
  useEffect(() => {
    if (gen <= loadedGen.current) return;
    loadedGen.current = gen;
    const mine = ++seq.current;
    load(() => seq.current === mine);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [gen]);
}

/** 失敗收斂：還沒有東西可顯示才落終態空值（undefined 停著＝永久骨架）；已有內容維持前值。 */
export function settle<T>(apply: Dispatch<SetStateAction<T | undefined>>, empty: NoInfer<T>, isLatest: () => boolean) {
  return () => {
    if (isLatest()) apply((prev) => (prev === undefined ? empty : prev));
  };
}

/** 一次讀回來的好幾份文件；其中讀不到的（undefined）留著上一次的內容。 */
export const keepUnread = (docs: (readonly [string, string | null | undefined])[], prev: Record<string, string | null> | undefined) =>
  Object.fromEntries(docs.map(([name, doc]) => [name, doc === undefined ? (prev?.[name] ?? null) : doc]));

/** 宿主對「讀不到」的說明；沒有給時各頁沿用「沒有這份文件」的說法。 */
export type FailureText = (reason: unknown) => string;

/** 一份文件與它讀不到時的說明。`show` 換上一次讀取的結果：讀到了就清掉說明，讀不到時依 `settle` 收斂。 */
export function useShownDoc<T>(failureText: FailureText | undefined) {
  // undefined＝還沒載完；null＝沒有這份文件，或讀不到。
  const [doc, setDoc] = useState<T | null | undefined>();
  const [failure, setFailure] = useState<string>();
  const show = (reading: Promise<T | null>, isLatest: () => boolean) =>
    reading.then(
      (next) => {
        if (!isLatest()) return;
        setDoc(next);
        setFailure(undefined);
      },
      (reason) => {
        if (isLatest()) setFailure(failureText?.(reason));
        settle(setDoc, null, isLatest)();
      },
    );
  return { doc, failure, show, clear: () => setDoc(undefined) };
}

/** 一頁有好幾份文件時，各份讀不到的說明；鍵由頁面自己定，讀到了就清掉。`noting` 原樣交回那一次讀取。 */
export function useFailures(failureText: FailureText | undefined) {
  const [failures, setFailures] = useState<Partial<Record<string, string>>>({});
  const noting = <T>(key: string, reading: Promise<T>, isLatest: () => boolean) => {
    const note = (why?: string) => {
      if (isLatest()) setFailures((all) => (all[key] === why ? all : { ...all, [key]: why }));
    };
    reading.then(
      () => note(),
      (reason) => note(failureText?.(reason)),
    );
    return reading;
  };
  return { failures, noting, clearFailures: () => setFailures({}) };
}
