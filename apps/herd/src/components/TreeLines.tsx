import { MAX_LEVELS, type Place } from "../terminalTree";

/** 一層縮排的寬度；要放得下從上一層圖示的中線接到這一層圖示的橫線。 */
export const INDENT = 18;
/** 還沒縮排時，圖示的中線離列的左緣多遠。 */
const ICON_CENTER = 24;
/** 轉角的圓角。同一層往下延續的直線從這裡接，兩條才不會重疊：線是半透明的，重疊的地方會比較深。 */
const RADIUS = 6;

export interface TreeLinesProps extends Place {
  /** 圖示的中線離列的上緣多遠。 */
  center: number;
  /** 底下開了其他終端機：從自己的圖示下方接出直線。 */
  expandable?: boolean;
}

/**
 * 左欄一列左邊的連接線，連到開它的那一列。所在的列要有 `relative`，而且已經依 `lines` 的長度縮排。
 * 線會經過選取與滑過的底色，一般框線的顏色在上面看不見，所以用半透明的字色。
 */
export function TreeLines({ lines, center, expandable = false }: TreeLinesProps) {
  const own = lines.length - 1;
  /** 每一層的直線在開它的那個圖示的中線上；這一列已經縮排，外層的往左數。 */
  const left = (level: number) => ICON_CENTER + (level - lines.length) * INDENT;
  return (
    <span aria-hidden="true" className="pointer-events-none absolute inset-0">
      {own >= 0 && (
        <span
          className="absolute -top-px w-2 border-b border-l border-foreground/20"
          style={{ left: left(own), height: center + 1, borderBottomLeftRadius: RADIUS }}
        />
      )}
      {lines.map(
        (goesOn, level) =>
          goesOn && (
            <span
              key={level}
              className="absolute bottom-0 w-px bg-foreground/20"
              // 列與列之間有 1px 的空隙，往上多畫 1px 蓋住。
              style={{ left: left(level), top: level === own ? center - RADIUS : -1 }}
            />
          ),
      )}
      {expandable && lines.length < MAX_LEVELS && (
        <span className="absolute bottom-0 w-px bg-foreground/20" style={{ left: left(lines.length), top: center + 10 }} />
      )}
    </span>
  );
}
