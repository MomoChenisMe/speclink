import { useId, useState } from "react";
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
  const id = useId();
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
      <AlertDialogContent className="max-h-[calc(100vh-2rem)] w-[520px] p-[22px]">
        <AlertDialogHeader>
          <AlertDialogTitle className="text-lg font-semibold">{t("add.title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("add.desc")}</AlertDialogDescription>
        </AlertDialogHeader>
        <Button
          type="button"
          variant="outline"
          size="toolbar"
          disabled={busy}
          className="shrink-0 self-start"
          onClick={() => void whileBusy(pick)}
        >
          <FolderOpen className="h-4 w-4" />
          {t("add.pick")}
        </Button>
        {found.length === 0 ? (
          <p className="text-[13px] text-muted-foreground">{t(reading ? "column.reading" : "add.noneFound")}</p>
        ) : (
          <div className="flex min-h-0 flex-col gap-2">
            <h3 id={id} className="text-xs font-semibold text-muted-foreground">
              {t("add.found")}
            </h3>
            <ul aria-labelledby={id} className="flex min-h-16 flex-col gap-2 overflow-y-auto">
              {found.map((item, index) => {
                const { path, name } = item;
                const [about, note] = [`${id}-about-${index}`, `${id}-note-${index}`];
                return (
                  <li key={path}>
                    <CheckRow
                      label={name}
                      describedBy={`${about} ${note}`}
                      checked={checked.includes(path)}
                      disabled={busy}
                      onChange={(on) =>
                        setChecked((paths) => (on ? [...paths, path] : paths.filter((other) => other !== path)))
                      }
                      className="rounded-[10px] border border-border px-4 py-2.5"
                    >
                      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                        <span className="truncate font-semibold">{name}</span>
                        <span id={about} title={path} className="flex text-xs text-muted-foreground">
                          <span className="truncate">{item.shortPath}</span>
                          <span className="shrink-0 whitespace-pre">
                            {" · "}
                            {t(item.speclink ? "add.hasSpeclink" : "add.noSpeclink")}
                          </span>
                        </span>
                      </span>
                      <span id={note} className="shrink-0 text-xs text-muted-foreground">
                        {whyFound(item, t)}
                      </span>
                    </CheckRow>
                  </li>
                );
              })}
            </ul>
          </div>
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
          <AlertDialogCancel variant="outline" size="toolbar">
            {t("common.cancel")}
          </AlertDialogCancel>
          {found.length > 0 && (
            <Button
              type="button"
              size="toolbar"
              disabled={busy || chosen.length === 0}
              onClick={() => void whileBusy(() => add(chosen.map((item) => item.path)))}
            >
              {chosen.length === 0 ? t("add.confirm") : t("add.confirmCount").replace("{n}", String(chosen.length))}
            </Button>
          )}
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

/** 為什麼列出這個專案：只說第一個成立的。 */
function whyFound({ agents, terminals }: Found, t: (key: string) => string) {
  if (agents > 0) return t("add.agents").replace("{n}", String(agents));
  if (terminals > 0) return t("add.terminals").replace("{n}", String(terminals));
  return t("add.desktop");
}
