import { useCallback, useEffect, useRef, useState } from "react";

/** 讀一份資料，`reads` 不同時重讀。讀不到時留著原本的內容，`problem` 是最近一次的原因。`load` 要固定，換了就是另一份。 */
export function useLatest<Data>(load: () => Promise<Data>, reads: number) {
  const [shown, setShown] = useState<{ data: Data | null; problem: string | null }>({ data: null, problem: null });
  /** 第幾次讀。只用最後一次的回應，舊的才不會蓋掉新的。 */
  const latest = useRef(0);
  const read = useCallback(async () => {
    const mine = ++latest.current;
    const next = await load().then(
      (data) => ({ data, problem: null }),
      (reason) => ({ problem: String(reason) }),
    );
    if (mine === latest.current) setShown((now) => ({ ...now, ...next }));
  }, [load]);
  useEffect(() => void read(), [read, reads]);
  return { ...shown, read };
}
