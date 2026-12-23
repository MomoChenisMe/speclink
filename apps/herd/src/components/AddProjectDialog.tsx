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

/** 沒有加入的一個專案；`reason` 是 null 時，它本來就在清單上。 */
interface Problem {
  path: string;
  reason: string | null;
}

interface AddProjectDialogProps {
  found: Found[];
  /** 還沒讀完各專案的檔案，不知道有沒有可以加入的專案。 */
  reading: boolean;
  onClose: () => void;
}

/** 加入專案：選一個資料夾，或勾選 app 找到的專案。每次打開都是新的一份。 */
export function AddProjectDialog({ found, reading, onClose }: AddProjectDialogProps) {
  const { t } = useI18n();
  const [checked, setChecked] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [problems, setProblems] = useState<Problem[]>([]);
  // 終端機結束後專案會從找到的清單消失，只加入還看得到的。
  const chosen = found.filter((item) => checked.includes(item.path));

  const alreadyListed = problems.filter((problem) => problem.reason === null);
  const failed = problems.filter((problem) => problem.reason !== null);

  /** 一個一個加入；有一個失敗時其他的照樣加，最後才列出沒加入的。 */
  const add = async (paths: string[]) => {
    const left: Problem[] = [];
    for (const path of paths) {
      try {
        const added = await herd.addProject(path);
        if (added.outcome === "alreadyListed") left.push({ path: added.path, reason: null });
      } catch (reason) {
        left.push({ path, reason: String(reason) });
      }
    }
    setProblems(left);
    if (left.length === 0) onClose();
  };

  const whileBusy = async (work: () => Promise<void>) => {
    setBusy(true);
    setProblems([]);
    try {
      await work();
    } finally {
      setBusy(false);
    }
  };

  const pick = async () => {
    const folder = await herd.pickFolder();
    if (folder) await add([folder]);
  };

  return (
    <AlertDialog open onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("add.title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("add.desc")}</AlertDialogDescription>
        </AlertDialogHeader>
        {found.length === 0 ? (
          <p className="text-[13px] text-muted-foreground">{t(reading ? "column.reading" : "add.noneFound")}</p>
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
        {alreadyListed.length > 0 && (
          <Callout role="alert" tone="note" title={t("add.alreadyListed")} className="my-0 text-[13px]">
            {alreadyListed.map(({ path }) => (
              <p key={path}>{path}</p>
            ))}
          </Callout>
        )}
        {failed.length > 0 && (
          <Callout role="alert" tone="caution" title={t("add.failed")} className="my-0 text-[13px]">
            {failed.map(({ path, reason }) => (
              <p key={path}>
                {path}
                <br />
                {t(reason!)}
              </p>
            ))}
          </Callout>
        )}
        <AlertDialogFooter>
          <Button
            type="button"
            variant="outline"
            disabled={busy}
            className="mr-auto"
            onClick={() => void whileBusy(pick)}
          >
            <FolderOpen className="h-4 w-4" />
            {t("add.pick")}
          </Button>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          {found.length > 0 && (
            <Button
              type="button"
              disabled={busy || chosen.length === 0}
              onClick={() => void whileBusy(() => add(chosen.map((item) => item.path)))}
            >
              {t("add.confirm")}
            </Button>
          )}
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
