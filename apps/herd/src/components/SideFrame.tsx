import { useRef, type ReactNode } from "react";
import { Maximize2 } from "lucide-react";
import { Button, cn, useI18n } from "@speclink/ui";

import type { SideDoc } from "../detail";
import { useWebLinks } from "../links";
import { SendSelection, type GiveText } from "./SendSelection";

export interface SideFrameProps {
  label: string;
  header: ReactNode;
  /** 標題列下面畫一條線；下面接著文件清單時不畫，兩排看起來才是一組。 */
  divided: boolean;
  children: ReactNode;
}

/** 終端機右邊一欄的外框，貼齊視窗的上下與右邊：`header` 是標題列，下面依序是內容。 */
export function SideFrame({ label, header, divided, children }: SideFrameProps) {
  return (
    <section aria-label={label} data-side-detail className="flex min-w-0 flex-1 flex-col border-l border-border bg-card">
      <div
        data-tauri-drag-region="deep"
        className={cn("flex h-[46px] shrink-0 select-none items-center gap-2 pl-5 pr-2.5", divided && "border-b border-border")}
      >
        {header}
      </div>
      {children}
    </section>
  );
}

/** 標題列上的「放大」。沒有連線時也能按，由外面說明為什麼沒有離開終端機。 */
export function ExpandButton({ onExpand }: { onExpand: () => void }) {
  const { t } = useI18n();
  return (
    <Button type="button" variant="subtle" size="icon-sm" aria-label={t("side.expand")} title={t("side.expand")} onClick={onExpand}>
      <Maximize2 aria-hidden="true" className="h-4 w-4" />
    </Button>
  );
}

export interface SideContentProps {
  /** 正在看的那一份；沒有東西可以選時是 null。 */
  about: SideDoc | null;
  project: string;
  /** 終端機裡的 agent，選到的文字交給它。 */
  address: string;
  onGive: GiveText;
  children: ReactNode;
}

/** 外框裡的一份文件：網址由瀏覽器打開，選到的文字可以交給 agent。 */
export function SideContent({ about, project, address, onGive, children }: SideContentProps) {
  const area = useRef<HTMLDivElement>(null);
  const links = useWebLinks();
  return (
    <div ref={area} className="relative min-h-0 flex-1" {...links}>
      {children}
      {about && (
        <SendSelection key={`${about.kind} ${about.name}`} area={area} about={about} project={project} address={address} onGive={onGive} />
      )}
    </div>
  );
}
