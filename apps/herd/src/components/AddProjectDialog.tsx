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
  useI18n,
} from "@speclink/ui";

import { addProjects, ALREADY_LISTED, herd, type Found, type Refused } from "../herdState";
import { CheckRow } from "./CheckRow";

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
  const [problems, setProblems] = useState<Refused[]>([]);
  // 終端機結束後專案會從找到的清單消失，只加入還看得到的。
  const chosen = found.filter((item) => checked.includes(item.path));

  const alreadyListed = problems.filter((problem) => problem.reason === ALREADY_LISTED);
  const failed = problems.filter((problem) => problem.reason !== ALREADY_LISTED);

  const add = async (paths: string[]) => {
    const left = await addProjects(paths);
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
                <CheckRow
                  label={name}
                  checked={checked.includes(path)}
                  disabled={busy}
                  onChange={(on) =>
                    setChecked((paths) => (on ? [...paths, path] : paths.filter((other) => other !== path)))
                  }
                >
                  <span className="flex min-w-0 flex-1 flex-col">
                    <span className="truncate">{name}</span>
                    <span title={path} className="truncate text-xs text-muted-foreground">
                      {path}
                    </span>
                  </span>
                  <span className="shrink-0 text-xs text-muted-foreground">
                    {t("add.terminals").replace("{n}", String(terminals))}
                  </span>
                </CheckRow>
              </li>
            ))}
          </ul>
        )}
        {alreadyListed.length > 0 && (
          <Callout role="alert" tone="note" title={t(ALREADY_LISTED)} className="my-0 text-[13px]">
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
                {t(reason)}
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
