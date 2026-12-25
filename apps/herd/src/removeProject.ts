// 移出清單，以及之後 10 秒的「放回來」。
import { useRef } from "react";
import { useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { herd, type Project } from "./herdState";
import { useShowError } from "./showError";

/** 「放回來」留多久。 */
const RESTORE_MS = 10_000;

interface Removed {
  path: string;
  name: string;
  /** 移出時它在清單上的位置。 */
  index: number;
  /** 第幾個按下移出的。清單上有讀得很慢的資料夾時，先移出的可能比較晚有結果。 */
  order: number;
}

/** 回傳移出一個專案的動作，整個 app 只用一次。 */
export function useRemoveProject() {
  const { t } = useI18n();
  const showError = useShowError();
  /** 還放得回來的專案，先移出的在前，與說明它們的那一則通知。通知一次只看得到一則，所以合在一起。 */
  const offered = useRef<{ id: string | number; projects: Removed[] } | null>(null);
  const count = useRef(0);

  /** 說明移出了什麼，並提供「放回來」；`failed` 是剛才沒有放回來的原因。 */
  const offer = (removed: Removed[], failed?: string) => {
    const isAgain = ({ path }: Removed) => removed.some((one) => one.path === path);
    const kept = offered.current?.projects.filter((one) => !isAgain(one)) ?? [];
    const projects = [...kept, ...removed].sort((a, b) => a.order - b.order);
    // 每次都換一則新的，10 秒才會重新計算。
    if (offered.current) toast.dismiss(offered.current.id);
    const forget = ({ id }: { id: string | number }) => {
      if (offered.current?.id === id) offered.current = null;
    };
    const [show, title] = failed ? [toast.error, "column.notRestored"] : [toast, "column.removed"];
    const id = show(t(title).replace("{name}", projects.map(({ name }) => name).join("、")), {
      duration: RESTORE_MS,
      description: t(failed ?? "column.removedDesc"),
      action: { label: t("column.restore"), onClick: () => void restore(projects) },
      onAutoClose: forget,
      onDismiss: forget,
    });
    offered.current = { id, projects };
  };

  const restore = async (projects: Removed[]) => {
    offered.current = null;
    const left = [...projects];
    try {
      // 後移出的先放回去，清單才和移出它的時候一樣，位置才對得上。
      while (left.length > 0) {
        const { path, index } = left[left.length - 1];
        await herd.restoreProject(path, index);
        left.pop();
      }
    } catch (reason) {
      offer(left, String(reason));
    }
  };

  return ({ path, name }: Project) => {
    const order = count.current++;
    void herd.removeProject(path).then(({ index }) => offer([{ path, name, index, order }]), showError);
  };
}
