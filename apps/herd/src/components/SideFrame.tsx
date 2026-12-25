import { useRef, type ReactNode } from "react";
import { Card } from "@speclink/ui";

import type { SideDoc } from "../detail";
import { useWebLinks } from "../links";
import { SendSelection, type GiveText } from "./SendSelection";

/** 終端機右邊一欄的外框：`header` 是標題列，下面依序是內容。 */
export function SideFrame({ label, header, children }: { label: string; header: ReactNode; children: ReactNode }) {
  return (
    <Card
      role="region"
      aria-label={label}
      data-side-detail
      size="nested"
      className="flex min-w-0 flex-1 flex-col overflow-hidden"
    >
      <div
        data-tauri-drag-region="deep"
        className="flex h-10 shrink-0 select-none items-center gap-2 border-b border-border px-3"
      >
        {header}
      </div>
      {children}
    </Card>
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
