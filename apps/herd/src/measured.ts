import { useLayoutEffect } from "react";

/** 在畫面更新之前量 `element`，它的大小改變時再量一次。 */
export function useMeasured(element: HTMLElement | null, onMeasure: (element: HTMLElement) => void) {
  useLayoutEffect(() => {
    if (!element) return;
    const measure = () => onMeasure(element);
    measure();
    const resized = new ResizeObserver(measure);
    resized.observe(element);
    return () => resized.disconnect();
  }, [element]);
}
