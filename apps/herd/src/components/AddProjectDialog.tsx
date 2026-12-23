import { useState } from "react";
import { FolderOpen } from "lucide-react";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  Callout,
  Checkbox,
  useI18n,
} from "@speclink/ui";

import { herd, type Found } from "../herdState";

type Problem = { kind: "alreadyListed"; path: string } | { kind: "failed"; reason: string };

/** 加入專案：選一個資料夾，或勾選 app 找到的專案。每次打開都是新的一份。 */
export function AddProjectDialog({ found, onClose }: { found: Found[]; onClose: () => void }) {
  const { t } = useI18n();
  const [checked, setChecked] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<Problem | null>(null);
  // 終端機結束後專案會從找到的清單消失，只加入還看得到的。
  const chosen = found.filter((item) => checked.includes(item.path));

  const add = async (paths: () => Promise<string[]>) => {
    setBusy(true);
    setProblem(null);
    try {
      const picked = await paths();
      for (const path of picked) {
        const added = await herd.addProject(path);
        if (added.outcome === "alreadyListed") {
          setProblem({ kind: "alreadyListed", path: added.path });
          return;
        }
      }
      if (picked.length > 0) onClose();
    } catch (reason) {
      setProblem({ kind: "failed", reason: String(reason) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <AlertDialog open onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("add.title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("add.desc")}</AlertDialogDescription>
        </AlertDialogHeader>
        {found.length === 0 ? (
          <p className="text-[13px] text-muted-foreground">{t("add.noneFound")}</p>
        ) : (
          <ul className="flex max-h-72 flex-col overflow-y-auto">
            {found.map(({ path, name, terminals }) => (
              <li key={path}>
                <label className="flex items-center gap-3 rounded-lg px-2 py-1.5 text-[13px] hover:bg-foreground/5">
                  <Checkbox
                    aria-label={name}
                    checked={checked.includes(path)}
                    disabled={busy}
                    onCheckedChange={(on) =>
                      setChecked((paths) => (on === true ? [...paths, path] : paths.filter((other) => other !== path)))
                    }
                  />
                  <span className="flex min-w-0 flex-1 flex-col">
                    <span className="truncate">{name}</span>
                    <span title={path} className="truncate text-xs text-muted-foreground">
                      {path}
                    </span>
                  </span>
                  <span className="shrink-0 text-xs text-muted-foreground">
                    {t("add.terminals").replace("{n}", String(terminals))}
                  </span>
                </label>
              </li>
            ))}
          </ul>
        )}
        {problem?.kind === "alreadyListed" && (
          <Callout role="alert" tone="note" title={t("add.alreadyListed")} className="my-0 text-[13px]">
            {problem.path}
          </Callout>
        )}
        {problem?.kind === "failed" && (
          <Callout role="alert" tone="caution" title={t("add.failed")} className="my-0 text-[13px]">
            {t(problem.reason)}
          </Callout>
        )}
        <AlertDialogFooter>
          <Button
            type="button"
            variant="outline"
            disabled={busy}
            className="mr-auto"
            onClick={() => void add(async () => [(await herd.pickFolder()) ?? []].flat())}
          >
            <FolderOpen className="h-4 w-4" />
            {t("add.pick")}
          </Button>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          {found.length > 0 && (
            <Button
              type="button"
              disabled={busy || chosen.length === 0}
              onClick={() => void add(async () => chosen.map((item) => item.path))}
            >
              {t("add.confirm")}
            </Button>
          )}
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
