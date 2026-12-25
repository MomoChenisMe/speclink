// 各家 agent 自己的標誌，取自 @lobehub/icons-static-svg 1.107.0（MIT）。
import { Bot, SquareTerminal } from "lucide-react";
import { useI18n } from "@speclink/ui";

import type { Agent, Tool } from "./herdState";
import antigravity from "./icons/antigravity.svg";
import claude from "./icons/claude.svg";
import codex from "./icons/codex.svg";
import { ToolIcon } from "./toolIcons";

/** 彩色的標誌以圖檔顯示：漸層與遮罩靠檔案裡的 `id` 互相參照，寫進頁面的話，同一種 agent 有好幾個時會互相影響。 */
const LOGOS: Partial<Record<Agent, string>> = { claude, codex, antigravity };

interface AgentIconProps {
  agent: Agent;
  /** 放在選單裡：終端機與認不得的 agent 沒有自己的標誌，和其他項目的線條圖示同色。 */
  inherit?: boolean;
  /** 一般終端機在執行的程式；沒有時是終端機的圖示。 */
  tool?: Tool;
}

/** agent 的圖示，無障礙名稱是它的產品名。標誌的顏色固定，不跟著所在的按鈕或選取的列改變。 */
export function AgentIcon({ agent, inherit, tool }: AgentIconProps) {
  const { t } = useI18n();
  const name = t(`agent.${agent}`);
  const size = "h-4 w-4 shrink-0";
  const logo = LOGOS[agent];
  // 圖片預設可以拖曳，拖它會被當成拖東西進來。
  if (logo) return <img src={logo} alt={name} draggable={false} className={size} />;
  if (agent === "pi") {
    // 原圖沒有留白，方塊看起來比別家的大；加上和 Pi 官方標誌檔相同比例的留白。
    return (
      <svg role="img" aria-label={name} className={`${size} text-foreground`} viewBox="-6.75 -6.75 37.5 37.5" fill="currentColor" fillRule="evenodd">
        <path clipRule="evenodd" d="M1 1h16.5v11H12v5.5H6.5V23H1V1zm5.5 5.5V12H12V6.5H6.5z" />
        <path d="M17.5 12H23v11h-5.5V12z" />
      </svg>
    );
  }
  if (tool) return <ToolIcon tool={tool} />;
  const Icon = agent === "terminal" ? SquareTerminal : Bot;
  return <Icon role="img" aria-label={name} className={inherit ? size : `${size} text-muted-foreground`} />;
}
