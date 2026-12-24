// 專案設定的資料與讀寫介面：六頁只認得這裡，實際的讀寫由各個 app 提供。
import type { ReviewRules } from "../adapter";

/** schema 的來源層級（引擎的 resolution 層命名：內建／專案層／user 層）。 */
export type SchemaSource = "package" | "project" | "user";

/** 產出流程清單一項（read_schemas 的 payload；desktop-schema-panel D1/D2）：
 * error 有值＝該 schema 解析失敗，內容欄位一律空。 */
export interface SchemaEntry {
  name: string;
  source: SchemaSource;
  /** artifact 圖（引擎顯示序，與產出規則分節固定鍵同源）。 */
  artifactIds: string[];
  artifacts: SchemaArtifactDetail[];
  /** schema 目錄絕對路徑（開啟所在資料夾的把手）；內建為 null。 */
  path: string | null;
  error: string | null;
}

/** 一個 artifact 的唯讀詳情全文。 */
export interface SchemaArtifactDetail {
  id: string;
  description: string;
  instruction: string | null;
  template: string | null;
}

/** config.yaml 的 subagent_model 區塊：兩站各工具的模型與各工具的自訂清單（鍵為工具名稱）。 */
export interface SubagentModelConfig {
  review: Record<string, string>;
  verify: Record<string, string>;
  choices: Record<string, string[]>;
}

/** read_settings 的快照 payload（欄位值＋各檔可選的 parseError）。 */
export interface SettingsSnapshot {
  /** 規格資料夾的專案根相對路徑（speclink、舊佈局 openspec 或明寫的 spec_dir）；遠端快照不帶。 */
  specDir?: string;
  app: { tools: string[]; customTools: string[]; parseError: string | null };
  workflow: {
    locale: string | null;
    specLocale: string | null;
    tdd: boolean;
    audit: boolean;
    /** worktree 政策現值。遠端快照帶的是 server 文件的值，但遠端的設定頁沒有這個開關。 */
    worktree: boolean;
    /** 對話用語：設定檔的原始字串（plain／technical，值域外的也原樣帶出）；null＝未設定。 */
    conversation: string | null;
    /** 專案說明現值（config.yaml 的 context；null＝未設定）。 */
    context: string | null;
    /** 產出規則現值（依 artifact id 分組；條目順序即檔案順序）。 */
    rules: Record<string, string[]>;
    /** 審查規則現值（config.yaml 的 review）。 */
    review: ReviewRules;
    /** 預設清單的 12 個 smell 名稱——引擎單一提供，前端只顯示、不另存。 */
    reviewBaselineSmells: string[];
    /** 子代理模型現值（config.yaml 的 subagent_model；缺席時三個空物件）。 */
    subagentModel: SubagentModelConfig;
    /** 引擎的內建子代理模型清單（工具名稱 → 名稱；只有 claude）——前端只顯示、不另存。 */
    builtinSubagentModels: Record<string, string[]>;
    /** 活躍 schema 的 artifact id（引擎顯示序）——產出規則分節的固定鍵。 */
    schemaArtifacts: string[];
    /** 活躍 schema 名稱（config 的 schema 鍵；缺席預設 spec-driven、壞檔空字串）。 */
    schemaName: string;
    /** false＝remote 快照遇非內建 schema 名稱（遠端自訂尚不支援）；其餘恆 true。 */
    schemaKnown: boolean;
    parseError: string | null;
    /** remote policy 的 scope revision；local 快照不帶此欄。 */
    revision?: number;
  };
}

/** write_workflow_config 的完整目標狀態（null/false＝設回預設即移除鍵）。 */
export interface WorkflowFields {
  locale: string | null;
  specLocale: string | null;
  tdd: boolean;
  audit: boolean;
  /** 並行 apply 的 worktree 流程。遠端寫入不看這個值：desktop-core 沿用 server 文件當下的值。 */
  worktree: boolean;
  /** 對話用語："technical" 或 null（白話＝未設定，移除鍵）。沒改選的無效值原樣送回，
   * desktop-core 寫入時改用設定檔當下的值（locale、specLocale 同）。 */
  conversation: string | null;
}

/** 設定面（design 決策 3）：由宿主提供，專案已經綁在裡面，
 * 方法不收路徑。 */
export interface ProjectSettingsProvider {
  kind: "local" | "remote";
  /** remote 取自 handshake；local 固定為 true。server 仍是最終防線。 */
  policyWrite: boolean;
  readSettings(): Promise<SettingsSnapshot>;
  /** 檔案改變時通知，包含自己寫入的；回傳停止。沒有提供時，打開期間不會跟著檔案更新。 */
  watch?(onChange: () => void): () => void;
  writeAppTools(tools: string[]): Promise<void>;
  /** remote 成功回新 revision；local 維持 void。 */
  writeWorkflowConfig(fields: WorkflowFields): Promise<number | void>;
  writeWorkflowContext(context: string): Promise<number | void>;
  writeWorkflowRules(rules: Array<[string, string[]]>): Promise<number | void>;
  /** 審查規則整塊代換（只寫 review 鍵）；remote 成功回新 revision、local 維持 void。 */
  writeWorkflowReview(review: ReviewRules): Promise<number | void>;
  /** 子代理模型整塊代換（只寫 subagent_model 鍵）；remote 成功回新 revision、local 維持 void。 */
  writeWorkflowSubagentModel(config: SubagentModelConfig): Promise<number | void>;
  /** 產出流程清單（desktop-schema-panel D2）：local 三層、remote 僅內嵌內建。 */
  readSchemas(): Promise<SchemaEntry[]>;
  /** 切換專案 schema；remote 成功回新 revision、local 維持 void。 */
  writeWorkflowSchema(name: string): Promise<number | void>;
  /** fork 到專案層（複本名固定為引擎預設 <source>-custom），回新 schema 名稱；
   * remote 不支援（rejected Promise）。 */
  forkSchema(source: string): Promise<string>;
  /** 建立自訂 schema 骨架（D5；引擎預設佈局）；remote 不支援（rejected Promise）。 */
  createSchema(name: string): Promise<void>;
  /** 在檔案管理器顯示 schema 目錄（D6；path 來自快照）；remote 不支援。 */
  revealSchema(path: string): Promise<void>;
  /** 刪除專案層自訂 schema（D7；使用中拒刪）；remote 不支援。 */
  deleteSchema(name: string): Promise<void>;
}
