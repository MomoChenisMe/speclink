//! 設定讀寫橋接：`.speclink.yaml`（tools）與 `openspec/config.yaml`（政策欄位）
//! 的載入快照與雙重驗證寫入（design D5）。純函式部分在 speclink-core（config.rs
//! 的 update_*_text）；檔案讀寫、寫前後驗證與技能同步在本層。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;
use speclink_core::config::{
    AppConfig, Conversation, ToolEntry, WorkflowConfig, LOCALE_CODES, SPEC_LOCALE_CODES,
};
use speclink_core::skills::Tool;
use speclink_core::workspace::Workspace;

// Tauri 殼經本 crate 取用政策欄位與 context 三態型別，不直接依賴 speclink-core。
pub use speclink_core::config::{
    ContentEdit, ContextEdit, ReviewConfig, SubagentModelConfig, WorkflowPolicyFields,
};

/// 設定頁載入快照：兩檔各自的欄位現值與可選的解析錯誤。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsSnapshot {
    /// 規格資料夾的專案根相對路徑（`speclink`、舊佈局 `openspec` 或明寫的 spec_dir）——
    /// 設定頁檔案註記與分類欄組名由它組成（desktop-spec-dir-migration D4）。
    pub spec_dir: String,
    pub app: AppSettings,
    pub workflow: WorkflowSettings,
}

/// `.speclink.yaml` 面：內建工具選集與自訂描述子的存在標記。
/// `parse_error` 有值＝檔案存在但解析失敗——前端停用該檔表單並拒寫。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub tools: Vec<String>,
    pub custom_tools: Vec<String>,
    pub parse_error: Option<String>,
}

/// `openspec/config.yaml` 面：呈現檔案內的原始欄位值（非四層 resolve 後的
/// 有效政策——GUI 編輯的對象是這份檔案）。未設定的欄位呈預設值狀態。
/// `context`／`rules` 為「專案說明」「產出規則」的現值；`schema_artifacts`
/// 為活躍 schema 的 artifact id（引擎顯示序），是產出規則分節的固定鍵來源
/// ——解析失敗時給空（表單停用，不在壞檔上呈現猜測的分節）。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowSettings {
    pub locale: Option<String>,
    pub spec_locale: Option<String>,
    pub tdd: bool,
    pub audit: bool,
    pub worktree: bool,
    /// 對話用語：設定檔的原始字串（值域外的也照原樣帶出，由前端標無效）；未寫為 None。
    /// 不套用 SPECLINK_CONVERSATION——設定頁編輯的是檔案。
    pub conversation: Option<String>,
    pub context: Option<String>,
    pub rules: BTreeMap<String, Vec<String>>,
    /// 「審查規則」頁的現值；未寫 review 時為預設（extend 與三個空清單）。
    pub review: ReviewConfig,
    /// 審查技能 smell baseline 的 12 個名稱，由引擎單一提供——前端只顯示、不另存。
    pub review_baseline_smells: Vec<String>,
    /// 「子代理模型」頁的現值；未寫 subagent_model 時為三個空 map。
    pub subagent_model: SubagentModelConfig,
    /// 引擎的內建子代理模型清單（工具名稱 → 名稱），由引擎單一提供——前端只顯示、不另存。
    pub builtin_subagent_models: BTreeMap<String, Vec<String>>,
    pub schema_artifacts: Vec<String>,
    /// 活躍 schema 名稱（config 的 schema 鍵；缺席時預設 spec-driven）——
    /// 產出流程節下拉的現值。壞檔時給空字串（不呈現猜測值）。
    pub schema_name: String,
    /// false ＝ remote 快照遇非內建 schema 名稱（遠端自訂尚不支援）；其餘情境
    /// 一律 true（desktop-schema-panel design D3）。
    pub schema_known: bool,
    pub parse_error: Option<String>,
}

/// 讀取設定頁快照。三態各自獨立：檔案缺席＝預設值狀態（無 parse_error）；
/// 可解析＝實際欄位值；解析失敗＝parse_error 單行訊息。載入經引擎下沉後的
/// typed 函式（`AppConfig::load`／`WorkflowConfig::from_text` 已 fail-closed，
/// 本層不再自行嚴格解析繞道）。
pub fn read_settings_at(root: &Path) -> Result<SettingsSnapshot, String> {
    let (ws, app) = match Workspace::discover(root) {
        Ok(None) => return Err(format!("not a speclink project: {}", root.display())),
        Ok(Some(ws)) => {
            let app = match AppConfig::load(&ws.app_config()) {
                Ok(cfg) => {
                    let mut tools = Vec::new();
                    let mut custom_tools = Vec::new();
                    for entry in &cfg.tools {
                        match entry {
                            ToolEntry::Builtin(name) => {
                                if let Some(t) = Tool::parse(name) {
                                    let canonical = t.name().to_string();
                                    if !tools.contains(&canonical) {
                                        tools.push(canonical);
                                    }
                                }
                            }
                            ToolEntry::Descriptor(d) => custom_tools
                                .push(d.name.clone().unwrap_or_else(|| "(unnamed)".to_string())),
                        }
                    }
                    AppSettings { tools, custom_tools, parse_error: None }
                }
                Err(e) => AppSettings {
                    tools: Vec::new(),
                    custom_tools: Vec::new(),
                    parse_error: Some(single_line(&e.reason)),
                },
            };
            (ws, app)
        }
        // 壞 .speclink.yaml：discover fail-closed。設定頁沿用既有 UI——app 面
        // 浮出 parse_error（表單停用），workflow 面以預設佈局照常呈現。
        Err(e) => (
            Workspace {
                root: root.to_path_buf(),
                spec_dir_name: speclink_core::workspace::resolve_spec_dir(root, None).0,
            },
            AppSettings {
                tools: Vec::new(),
                custom_tools: Vec::new(),
                parse_error: Some(single_line(&e.reason)),
            },
        ),
    };
    let workflow = workflow_settings_from_text(
        read_opt(&workflow_config_path(&ws)).as_deref(),
        Some(&ws),
    );
    Ok(SettingsSnapshot { spec_dir: ws.spec_dir_name, app, workflow })
}

/// 從 server `/config` 或本機檔案原文建立 workflow 設定快照。此入口不讀檔、
/// 不依賴 checkout，讓 local/remote 共用完全相同的欄位預設與 parse-error 語意。
pub fn read_workflow_settings_from_text(text: Option<&str>) -> WorkflowSettings {
    workflow_settings_from_text(text, None)
}

fn workflow_settings_from_text(
    text: Option<&str>,
    workspace: Option<&Workspace>,
) -> WorkflowSettings {
    match WorkflowConfig::from_text(text) {
        // 缺席與可解析同一 arm：缺檔的 typed 載入即預設值狀態。
        Ok(cfg) => {
            let (schema_artifacts, schema_known) = schema_resolution(workspace, &cfg);
            WorkflowSettings {
                locale: cfg.locale.clone(),
                spec_locale: cfg.spec_locale.clone(),
                tdd: cfg.tdd.unwrap_or(false),
                audit: cfg.audit.unwrap_or(false),
                worktree: cfg.worktree.unwrap_or(false),
                conversation: cfg.conversation.clone(),
                context: cfg.context.clone(),
                rules: cfg.rules.clone(),
                review: cfg.review(),
                review_baseline_smells: review_baseline_smells(),
                subagent_model: cfg.subagent_model(),
                builtin_subagent_models: builtin_subagent_models(),
                schema_artifacts,
                schema_name: cfg.schema_name(),
                schema_known,
                parse_error: None,
            }
        }
        Err(e) => WorkflowSettings {
            locale: None,
            spec_locale: None,
            tdd: false,
            audit: false,
            worktree: false,
            conversation: None,
            context: None,
            rules: Default::default(),
            review: ReviewConfig::default(),
            review_baseline_smells: review_baseline_smells(),
            subagent_model: SubagentModelConfig::default(),
            builtin_subagent_models: builtin_subagent_models(),
            // 壞檔無從得知活躍 schema——不呈現猜測的分節（表單一併停用）。
            schema_artifacts: Vec::new(),
            schema_name: String::new(),
            schema_known: true,
            parse_error: Some(single_line(&e.reason)),
        },
    }
}

fn review_baseline_smells() -> Vec<String> {
    speclink_core::skills::REVIEW_BASELINE_SMELLS.iter().map(|name| name.to_string()).collect()
}

fn builtin_subagent_models() -> BTreeMap<String, Vec<String>> {
    speclink_core::config::BUILTIN_SUBAGENT_MODELS
        .iter()
        .map(|(tool, names)| (tool.to_string(), names.iter().map(|name| name.to_string()).collect()))
        .collect()
}

/// 活躍 schema 的解析結果：artifact id 圖（引擎顯示序＝`status::display_order`
/// 的拓撲序，與 status 輸出一致）＋ schemaKnown。解析失敗或找不到時圖給空——
/// 與壞檔同語意：不在未知 schema 上呈現猜測的固定鍵。
///
/// local（workspace Some）維持三層解析；remote（None）僅對內建——user 層目錄
/// 不參與，client 本機的同名 schema 對 remote 快照零影響（design D3：修掉以
/// 本機 user 層解析 server 專案 schema 名稱的怪癖）。remote 遇非內建名稱即
/// schemaKnown false（遠端自訂尚不支援），不是錯誤。
fn schema_resolution(ws: Option<&Workspace>, cfg: &WorkflowConfig) -> (Vec<String>, bool) {
    let user_dir = ws.map(|_| speclink_host::context::global_config_dir());
    match speclink_core::schema::resolve_with(ws, user_dir.as_deref(), &cfg.schema_name()) {
        Some(Ok(schema)) => (
            speclink_core::status::display_order(&schema)
                .into_iter()
                .map(|a| a.id.clone())
                .collect(),
            true,
        ),
        Some(Err(_)) => (Vec::new(), true),
        None => (Vec::new(), ws.is_some()),
    }
}

/// 產出流程清單的一項（desktop-schema-panel design D1）：名稱、來源層級、
/// artifact 圖（引擎顯示序，與產出規則分節固定鍵同源）與各 artifact 全文。
/// `error` 有值＝該 schema 解析失敗——壞項標記錯誤而不拖垮整份快照，內容欄位
/// 一律空（不呈現猜測值，沿 parse-error 語意）。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaEntry {
    pub name: String,
    /// "package"（內建）| "project" | "user"
    pub source: String,
    pub artifact_ids: Vec<String>,
    pub artifacts: Vec<SchemaArtifactDetail>,
    /// schema 目錄的絕對路徑（開啟所在資料夾的把手）；內建在 binary 內為 None。
    /// user 層路徑由本層以 global_config_dir 解析，前端不自行拼路徑（design D6）。
    pub path: Option<String>,
    pub error: Option<String>,
}

/// 一個 artifact 的唯讀詳情：description／instruction／template 全文。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaArtifactDetail {
    pub id: String,
    pub description: String,
    pub instruction: Option<String>,
    pub template: Option<String>,
}

/// local 入口：discover 專案根後三層（內建→專案→user）組裝產出流程快照。
pub fn read_schemas_at(root: &Path) -> Result<Vec<SchemaEntry>, String> {
    let ws = discover(root)?;
    Ok(schemas_snapshot(Some(&ws), Some(&speclink_host::context::global_config_dir())))
}

/// remote 面資料來源：只有內嵌內建，不讀任何磁碟層（design D3 的限縮）。
pub fn builtin_schemas() -> Vec<SchemaEntry> {
    schemas_snapshot(None, None)
}

/// 快照組裝本體：內建先、專案層次之、user 層最後（各層目錄名排序，與引擎
/// `list_all` 同序）。逐目錄走引擎 `load_dir` 解析——同名跨層各自成項、內容
/// 各自正確（`resolve_with` 只回第一命中，對被 shadow 的層會答錯內容）。
fn schemas_snapshot(ws: Option<&Workspace>, user_dir: Option<&Path>) -> Vec<SchemaEntry> {
    let mut out: Vec<SchemaEntry> = speclink_core::schema::builtin_names()
        .filter_map(speclink_core::schema::builtin)
        .map(|schema| schema_entry(&schema))
        .collect();
    for (dir, src) in speclink_core::schema::schema_dirs(ws, user_dir) {
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .map(|it| {
                it.flatten()
                    .filter(|e| e.path().join("schema.yaml").is_file())
                    .map(|e| e.file_name().to_string_lossy().to_string())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        for name in names {
            let schema_dir = dir.join(&name);
            let path = Some(schema_dir.to_string_lossy().into_owned());
            out.push(match speclink_core::schema::load_dir(&schema_dir, &name, src) {
                Ok(schema) => SchemaEntry { path, ..schema_entry(&schema) },
                Err(e) => SchemaEntry {
                    name,
                    source: src.to_string(),
                    artifact_ids: Vec::new(),
                    artifacts: Vec::new(),
                    path,
                    error: Some(single_line(&e)),
                },
            });
        }
    }
    out
}

/// 切換專案 schema（design D2 的 local 寫入）：schema 鍵經引擎 byte-preserving
/// setter 改寫（其餘內容逐位元組保留、壞檔拒寫），寫檔後回讀驗證鍵值——沿本層
/// 雙重驗證慣例，任一步失敗回單行 Err、磁碟檔案維持原內容。
pub fn write_workflow_schema_at(root: &Path, name: &str) -> Result<(), String> {
    let ws = discover(root)?;
    let file = format!("{}/config.yaml", ws.spec_dir_name);
    let path = workflow_config_path(&ws);
    let original = read_opt(&path);
    let new_text = speclink_core::config::set_workflow_schema_text(original.as_deref(), name)
        .map_err(|e| single_line(&e.to_string()))?;
    speclink_core::util::write_file(&path, &new_text)
        .map_err(|e| format!("{file}: write failed: {e}"))?;
    let reread = read_opt(&path)
        .ok_or_else(|| format!("{file}: verify after write failed: file unreadable"))?;
    let cfg = WorkflowConfig::from_text(Some(&reread))
        .map_err(|e| format!("{file}: verify after write failed: {}", single_line(&e.reason)))?;
    if cfg.schema_name() == name {
        Ok(())
    } else {
        Err(format!("{file}: verify after write failed: rewritten values do not match the request"))
    }
}

/// 建立新的自訂 schema 骨架（design D5；引擎既有 init_schema 函式）：artifact
/// 佈局與描述用引擎預設，名稱驗證（kebab-case）與已存在檢查都在引擎、錯誤
/// 原樣上拋。內容客製交外部編輯器，desktop 不做編輯器。
pub fn init_schema_at(root: &Path, name: &str) -> Result<(), String> {
    let ws = discover(root)?;
    speclink_core::schema::init_schema(&ws, name, None, None, false).map(|_| ())
}

/// 刪除專案層的自訂 schema（design D7）：目標由名稱固定解析為專案
/// openspec/schemas/<name>——不收任意路徑（也因此 user 層與內建不受理）；
/// 名稱先過本層的字元門（kebab-case 字元集的超集檢查，錯誤訊息與引擎同款），
/// `..` 之類的路徑片段到不了 remove_dir_all。config 的 schema 鍵正指著它
/// （使用中）拒刪；目錄不存在拒刪。
///
/// 錯誤訊息語言：使用者決策型訊息用繁中（沿 refuse_teardown_with_active_worktrees
/// 的先例）；機械驗證格式（write/verify failed）維持同檔英文慣例。
pub fn delete_schema_at(root: &Path, name: &str) -> Result<(), String> {
    let ws = discover(root)?;
    // 字元門足以擋掉 `..`、`/` 等路徑片段（kebab-case 的超集檢查；完整規則
    // 屬引擎，這裡只守「名稱不是路徑」的安全不變量）。
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        return Err(format!(
            "Invalid schema name '{name}': must be lowercase kebab-case (e.g. my-flow)"
        ));
    }
    let active = WorkflowConfig::from_text(read_opt(&workflow_config_path(&ws)).as_deref())
        .map(|cfg| cfg.schema_name())
        .map_err(|e| single_line(&e.reason))?;
    if active == name {
        return Err(format!(
            "'{name}' 是使用中的產出流程（config.yaml 的 schema 鍵正指著它）——請先切換到其他項目再刪除"
        ));
    }
    let target = ws.spec_dir().join("schemas").join(name);
    if !target.join("schema.yaml").is_file() {
        return Err(format!("專案層沒有名為 '{name}' 的產出流程"));
    }
    std::fs::remove_dir_all(&target).map_err(|e| format!("刪除 '{name}' 失敗：{e}"))
}

/// fork 選中的 schema 到專案 openspec/schemas/（design D2；引擎既有 fork 函式，
/// 目標已存在等錯誤原樣上拋）。複本名固定為引擎預設 `<source>-custom`——UI 不收
/// 自訂名（review R2）。回傳新 schema 名稱。
pub fn fork_schema_at(root: &Path, source: &str) -> Result<String, String> {
    let ws = discover(root)?;
    speclink_core::schema::fork(
        &ws,
        Some(&speclink_host::context::global_config_dir()),
        source,
        None,
        false,
    )
}

fn schema_entry(schema: &speclink_core::schema::Schema) -> SchemaEntry {
    let ordered = speclink_core::status::display_order(schema);
    SchemaEntry {
        name: schema.name.clone(),
        source: schema.source.clone(),
        artifact_ids: ordered.iter().map(|a| a.id.clone()).collect(),
        artifacts: ordered
            .iter()
            .map(|a| SchemaArtifactDetail {
                id: a.id.clone(),
                description: a.description.clone(),
                instruction: a.instruction.clone(),
                template: a.template.clone(),
            })
            .collect(),
        path: None,
        error: None,
    }
}

/// 純文字政策欄位改寫。代換 locale/spec_locale/tdd/audit/worktree/conversation，
/// 其他鍵的 parsed value 保持不變；設回預設值時移除鍵。使用者沒改的列沿用原文的值
/// （`keep_unchanged_rows`）。輸出在回傳前再經 typed 驗證。
fn rewrite_workflow_fields_text(
    original: &str,
    fields: &WorkflowPolicyFields,
) -> Result<String, String> {
    rewrite_workflow_fields_text_for(original, &keep_unchanged_rows(original, fields), "config.yaml")
}

/// 遠端專案的政策欄位改寫（server `/config` 原文 → 新文字）。遠端的設定頁沒有 worktree
/// 開關，所以 worktree 沿用原文的值、不看 `fields.worktree`（design D7）；其餘同本機。
pub fn rewrite_remote_workflow_fields_text(
    original: &str,
    fields: &WorkflowPolicyFields,
) -> Result<String, String> {
    let worktree = WorkflowConfig::from_text(Some(original))
        .ok()
        .and_then(|c| c.worktree)
        .unwrap_or(false);
    rewrite_workflow_fields_text(original, &WorkflowPolicyFields { worktree, ..fields.clone() })
}

/// 設定頁選不到值域外的值（下拉只以停用項顯示它），所以送來的 locale、spec_locale 或
/// conversation 在值域外，就表示「這一列沒有改」：換成設定檔當下的值（design D7）。別人在
/// 頁面載入後改掉的值因此留著，也不會被當成這次的改動而被引擎的值域檢查拒絕。原文解析
/// 不了時原樣回傳——改寫本身會在下一步 loud 中止。
fn keep_unchanged_rows(original: &str, fields: &WorkflowPolicyFields) -> WorkflowPolicyFields {
    let Ok(current) = WorkflowConfig::from_text(Some(original)) else {
        return fields.clone();
    };
    let settle = |sent: &Option<String>, held: &Option<String>, codes: &[&str]| match sent {
        Some(value) if !codes.contains(&value.as_str()) => held.clone(),
        _ => sent.clone(),
    };
    WorkflowPolicyFields {
        locale: settle(&fields.locale, &current.locale, &LOCALE_CODES),
        spec_locale: settle(&fields.spec_locale, &current.spec_locale, &SPEC_LOCALE_CODES),
        conversation: settle(&fields.conversation, &current.conversation, &Conversation::VALUES),
        ..fields.clone()
    }
}

fn rewrite_workflow_fields_text_for(
    original: &str,
    fields: &WorkflowPolicyFields,
    file: &str,
) -> Result<String, String> {
    let new_text = speclink_core::config::update_workflow_config_text(
        original,
        fields,
        &ContentEdit::default(),
    )
    .map_err(|e| single_line(&e.to_string()))?;
    verify_workflow_text(&new_text, fields, file, "rewrite verification")?;
    Ok(new_text)
}

/// 寫入 `openspec/config.yaml` 的政策欄位（design D5 雙重驗證）：core 純函式
/// 改寫（寫前解析原文失敗即中止）→ 驗證新文字可解析且目標欄位值正確 →
/// 寫檔 → 回讀再驗。任一步失敗回指明檔案與階段的單行 Err，磁碟檔案維持原內容
/// ——絕不留下不可解析的設定檔。
///
/// `fields` 是設定頁可編輯欄位的完整目標狀態（非 patch）：呼叫端必須先以
/// `read_settings_at` 取得現值再改寫，否則留在預設的欄位會被清掉。
///
/// worktree 牽動技能足跡，故與 CLI 的 `workflow-config set` 同序（design D2）：
/// 開→關先查活躍 worktree（有則整體不動），寫入成功後同步足跡。
pub fn write_workflow_fields_at(
    root: &Path,
    fields: &speclink_core::config::WorkflowPolicyFields,
) -> Result<(), String> {
    let ws = discover(root)?;
    let file = format!("{}/config.yaml", ws.spec_dir_name);
    let path = workflow_config_path(&ws);
    let original = read_opt(&path).unwrap_or_default();
    let fields = &keep_unchanged_rows(&original, fields);
    let new_text = rewrite_workflow_fields_text_for(&original, fields, &file)?;
    let worktree_was_on = WorkflowConfig::from_text(Some(&original))
        .ok()
        .and_then(|c| c.worktree)
        .unwrap_or(false);
    if worktree_was_on && !fields.worktree {
        refuse_teardown_with_active_worktrees(&ws)?;
    }
    speclink_core::util::write_file(&path, &new_text)
        .map_err(|e| format!("{file}: write failed: {e}"))?;
    let reread = read_opt(&path)
        .ok_or_else(|| format!("{file}: verify after write failed: file unreadable"))?;
    verify_workflow_text(&reread, fields, &file, "verify after write")?;
    // 只同步技能檔、不遷移規格資料夾（desktop-spec-dir-migration D6）。
    if worktree_was_on != fields.worktree {
        speclink_core::init::sync_skills(&ws.root).map_err(|e| {
            format!(
                "{file} written, but the skill footprint did not sync: {} — fix the cause above, then re-run `speclink update` to rebuild it",
                single_line(&e.to_string())
            )
        })?;
    }
    Ok(())
}

/// 關閉 worktree 政策會連 merge 技能一起收走，掛著的 worktree 就沒有收尾工具了。
/// 與 CLI 走同一個 host 判定，訊息列出每個 worktree 的 change 名、分支與路徑。
/// git 不可用時判定回空清單（fail-open），不擋。
fn refuse_teardown_with_active_worktrees(ws: &Workspace) -> Result<(), String> {
    let store = speclink_fs::FsStore::new(&ws.root, &ws.spec_dir_name);
    let blockers = speclink_host::worktree::teardown_blockers(ws, &store);
    if blockers.is_empty() {
        return Ok(());
    }
    let list: Vec<String> = blockers
        .iter()
        .map(|b| format!("{} ({}) at {}", b.change, b.branch, b.path.display()))
        .collect();
    Err(format!(
        "worktree 仍在使用中，關閉後將移除收尾用的 merge 技能：{}。請先對每個 worktree 執行 speclink-worktree-merge 收尾，再關閉此開關。",
        list.join("；")
    ))
}

/// 寫入 `openspec/config.yaml` 的「專案說明」與「產出規則」（design D4：與政策
/// 欄位同一套雙重驗證流程）：解析原文取政策現值（壞檔 loud 中止、檔案未動）→
/// core 純函式改寫（政策欄位回填現值、不受內容寫入波及）→ 驗證新文字 → 寫檔 →
/// 回讀再驗。任一步失敗回指明檔案與階段的單行 Err，磁碟檔案維持原內容。
///
/// `rules` 為 `None` 不動 rules；`Some` 為整份代換（節序即寫入序，條目 trim、
/// 空條目滌除、空節移除、全空移除 rules 鍵——清理語意在 core 純函式落實）。
/// `review` 同理：`None` 不動，`Some` 為整塊代換（移除語意與 CLI 的
/// `workflow-config review` 一致，同樣在 core 落實）。
pub fn write_workflow_content_at(root: &Path, edit: &ContentEdit) -> Result<(), String> {
    let ws = discover(root)?;
    let file = format!("{}/config.yaml", ws.spec_dir_name);
    let path = workflow_config_path(&ws);
    let original = read_opt(&path).unwrap_or_default();
    let new_text = rewrite_workflow_content_text_for(&original, edit, &file)?;
    let expected = WorkflowConfig::from_text(Some(&new_text)).map_err(|e| {
        format!("{file}: pre-write verification failed: {}", single_line(&e.reason))
    })?;
    let fields = expected.policy_fields();
    speclink_core::util::write_file(&path, &new_text)
        .map_err(|e| format!("{file}: write failed: {e}"))?;
    let reread = read_opt(&path)
        .ok_or_else(|| format!("{file}: verify after write failed: file unreadable"))?;
    verify_workflow_content_text(&reread, &ContentExpectation::of(&expected), &fields, &file, "verify after write")
}

/// 純文字 context/rules/review/subagent_model targeted-key 改寫 seam。政策欄位從原文讀出再原樣
/// 回填，讓 remote 與 local 共用同一份未觸及鍵與清空移除語意。
pub fn rewrite_workflow_content_text(original: &str, edit: &ContentEdit) -> Result<String, String> {
    rewrite_workflow_content_text_for(original, edit, "config.yaml")
}

fn rewrite_workflow_content_text_for(
    original: &str,
    edit: &ContentEdit,
    file: &str,
) -> Result<String, String> {
    let ContentEdit { context, rules, review, subagent_model } = edit;
    let current = WorkflowConfig::from_text(Some(original)).map_err(|e| {
        format!("{file}: rewrite verification failed: {}", single_line(&e.reason))
    })?;
    let fields = current.policy_fields();
    let want = ContentExpectation {
        context: match context {
            ContextEdit::Keep => current.context.clone(),
            ContextEdit::Set(value) if !value.trim().is_empty() => Some(value.clone()),
            ContextEdit::Set(_) | ContextEdit::Remove => None,
        },
        rules: match rules {
            None => current.rules.clone(),
            Some(sections) => sections
                .iter()
                .filter_map(|(key, entries)| {
                    let cleaned = cleaned_entries(entries);
                    (!cleaned.is_empty()).then(|| (key.clone(), cleaned))
                })
                .collect(),
        },
        review: match review {
            None => current.review(),
            Some(r) => ReviewConfig {
                baseline: r.baseline,
                critical: cleaned_entries(&r.critical),
                warning: cleaned_entries(&r.warning),
                suggestion: cleaned_entries(&r.suggestion),
            },
        },
        subagent_model: match subagent_model {
            None => current.subagent_model(),
            Some(s) => cleaned_subagent_model(s),
        },
    };
    let new_text =
        speclink_core::config::update_workflow_config_text(original, &fields, edit)
            .map_err(|e| single_line(&e.to_string()))?;
    verify_workflow_content_text(&new_text, &want, &fields, file, "rewrite verification")?;
    Ok(new_text)
}

/// 一次內容寫入後四塊內容的期望值（政策欄位另由 `WorkflowPolicyFields` 帶）。
struct ContentExpectation {
    context: Option<String>,
    rules: BTreeMap<String, Vec<String>>,
    review: ReviewConfig,
    subagent_model: SubagentModelConfig,
}

impl ContentExpectation {
    /// 一份已解析的設定裡的四塊內容（寫後回讀以寫前解析出的這份為準）。
    fn of(cfg: &WorkflowConfig) -> ContentExpectation {
        ContentExpectation {
            context: cfg.context.clone(),
            rules: cfg.rules.clone(),
            review: cfg.review(),
            subagent_model: cfg.subagent_model(),
        }
    }
}

/// 條目 trim、空條目滌除——與 core 寫入接縫相同的清理，作為驗證的期望值。
fn cleaned_entries(entries: &[String]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| entry.trim().to_string())
        .filter(|entry| !entry.is_empty())
        .collect()
}

/// 驗證的期望值：讓 `SubagentModelConfig` 自己的嚴格解析做清理（模型值去頭尾空白、空值與空
/// 清單丟棄、清單條目去空白）——讀回檔案時走的也是這套規則，本層不另寫一份。
fn cleaned_subagent_model(s: &SubagentModelConfig) -> SubagentModelConfig {
    serde_json::to_value(s)
        .and_then(serde_json::from_value)
        .expect("a SubagentModelConfig round-trips through its own parse")
}

/// 驗證一份 config.yaml 文字可解析，且四塊內容與政策欄位皆為期望值。
fn verify_workflow_content_text(
    text: &str,
    want: &ContentExpectation,
    fields: &WorkflowPolicyFields,
    file: &str,
    stage: &str,
) -> Result<(), String> {
    let cfg: WorkflowConfig = serde_yaml::from_str(text)
        .map_err(|e| format!("{file}: {stage} failed: {}", single_line(&e.to_string())))?;
    if cfg.context == want.context
        && cfg.rules == want.rules
        && cfg.review() == want.review
        && cfg.subagent_model() == want.subagent_model
        && cfg.policy_fields() == *fields
    {
        Ok(())
    } else {
        Err(format!("{file}: {stage} failed: rewritten values do not match the request"))
    }
}

/// 驗證一份 config.yaml 文字可解析且政策欄位值與請求一致。
fn verify_workflow_text(
    text: &str,
    fields: &speclink_core::config::WorkflowPolicyFields,
    file: &str,
    stage: &str,
) -> Result<(), String> {
    let cfg: WorkflowConfig = serde_yaml::from_str(text)
        .map_err(|e| format!("{file}: {stage} failed: {}", single_line(&e.to_string())))?;
    if cfg.policy_fields() == *fields {
        Ok(())
    } else {
        Err(format!("{file}: {stage} failed: rewritten values do not match the request"))
    }
}

/// 寫入 `.speclink.yaml` 的內建工具選集並同步受管產物。編排全在
/// `speclink_core::init::reconcile_builtin_tools`——設定頁、CLI init 與 checkout 綁定
/// 共用同一入口，因此三者對相同選集產生相同結果。未知工具名、空選集與無法解析的
/// 原檔都在任何寫入之前被拒。
pub fn write_tools_at(root: &Path, tools: &[String]) -> Result<(), String> {
    let ws = discover(root)?;
    let selected =
        speclink_core::init::parse_tool_names(tools).map_err(|e| single_line(&e.to_string()))?;
    speclink_core::init::reconcile_builtin_tools(&ws.root, &selected)
        .map_err(|e| single_line(&e.to_string()))?;
    Ok(())
}

fn discover(root: &Path) -> Result<Workspace, String> {
    Workspace::discover(root)
        .map_err(|e| single_line(&e.to_string()))?
        .ok_or_else(|| format!("not a speclink project: {}", root.display()))
}

fn workflow_config_path(ws: &Workspace) -> PathBuf {
    ws.spec_dir().join("config.yaml")
}

/// 檔案缺席回 None；讀取失敗以外的內容原文回傳。
fn read_opt(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// serde_yaml 錯誤訊息壓成單行（多行時取首行），符合 Err 單行訊息契約。
fn single_line(msg: &str) -> String {
    msg.lines().next().unwrap_or(msg).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testfixture::FixtureRoot;

    // --- read_settings_at：三態讀取（檔案缺席／可解析／解析失敗） ---

    #[test]
    fn read_settings_absent_files_report_defaults_without_parse_error() {
        // FixtureRoot 只建 speclink/changes——兩份設定檔皆缺席＝預設值狀態。
        let fx = FixtureRoot::new("settings-absent");
        let s = read_settings_at(fx.root()).expect("read ok");
        assert_eq!(s.app.tools, Vec::<String>::new());
        assert_eq!(s.app.custom_tools, Vec::<String>::new());
        assert_eq!(s.app.parse_error, None);
        assert_eq!(s.workflow.locale, None);
        assert_eq!(s.workflow.spec_locale, None);
        assert!(!s.workflow.tdd);
        assert!(!s.workflow.audit);
        assert_eq!(s.workflow.parse_error, None);
    }

    #[test]
    fn read_settings_reports_the_spec_folder_relative_to_the_root() {
        // spec「畫面依實際規格資料夾與資料檔名顯示」：設定頁的檔案註記與分類欄組名由它組成。
        let fx = FixtureRoot::legacy("settings-spec-dir");
        fx.write(".speclink.yaml", "tools: [claude]\n");
        let value = serde_json::to_value(read_settings_at(fx.root()).expect("read ok")).unwrap();
        assert_eq!(value["specDir"], "openspec", "舊佈局");
        fx.write(".speclink.yaml", "spec_dir: docs/specs\n");
        std::fs::create_dir_all(fx.root().join("docs/specs")).unwrap();
        assert_eq!(read_settings_at(fx.root()).unwrap().spec_dir, "docs/specs", "明寫 spec_dir");
        // 壞 .speclink.yaml：依實際佈局推斷，不寫死 openspec。
        fx.write(".speclink.yaml", "tools: [\n");
        std::fs::rename(fx.root().join("openspec"), fx.root().join("speclink")).unwrap();
        assert_eq!(read_settings_at(fx.root()).unwrap().spec_dir, "speclink", "壞設定");
    }

    #[test]
    fn read_settings_parses_actual_values_and_flags_custom_descriptors() {
        let fx = FixtureRoot::new("settings-values");
        fx.write(
            ".speclink.yaml",
            "tools:\n  - claude\n  - name: xyz-harness\n    skills_dir: .xyz/skills\n    instructions_file: XYZ.md\n",
        );
        fx.write(
            "speclink/config.yaml",
            "schema: spec-driven\nlocale: tw\nspec_locale: auto\ntdd: true\naudit: true\n",
        );
        let s = read_settings_at(fx.root()).expect("read ok");
        assert_eq!(s.app.tools, vec!["claude".to_string()]);
        assert_eq!(s.app.custom_tools, vec!["xyz-harness".to_string()]);
        assert_eq!(s.app.parse_error, None);
        assert_eq!(s.workflow.locale.as_deref(), Some("tw"));
        assert_eq!(s.workflow.spec_locale.as_deref(), Some("auto"));
        assert!(s.workflow.tdd);
        assert!(s.workflow.audit);
        assert_eq!(s.workflow.parse_error, None);
    }

    #[test]
    fn read_settings_surfaces_parse_errors_instead_of_silent_defaults() {
        // 對比引擎的靜默 fallback：GUI 載入必須把解析失敗浮出（spec 需求
        // 「設定寫入具解析驗證且失敗浮出」的載入面）。兩檔各自獨立。
        let fx = FixtureRoot::new("settings-badwf");
        fx.write(".speclink.yaml", "tools:\n  - claude\n");
        fx.write("speclink/config.yaml", "rules: [unclosed\n");
        let s = read_settings_at(fx.root()).expect("read ok");
        assert_eq!(s.app.parse_error, None);
        let msg = s.workflow.parse_error.expect("workflow parse error surfaced");
        assert!(!msg.is_empty() && !msg.contains('\n'), "single line: {msg:?}");

        let fx = FixtureRoot::new("settings-badapp");
        fx.write(".speclink.yaml", "tools: [unclosed\n");
        fx.write("speclink/config.yaml", "locale: tw\n");
        let s = read_settings_at(fx.root()).expect("read ok");
        let msg = s.app.parse_error.expect("app parse error surfaced");
        assert!(!msg.is_empty() && !msg.contains('\n'), "single line: {msg:?}");
        assert_eq!(s.workflow.parse_error, None);
        assert_eq!(s.workflow.locale.as_deref(), Some("tw"));
    }

    #[test]
    fn read_settings_outside_a_project_is_an_error() {
        let dir = std::env::temp_dir();
        assert!(read_settings_at(&dir).is_err());
    }

    #[test]
    fn read_workflow_settings_from_text_parses_every_remote_editable_field() {
        let settings = read_workflow_settings_from_text(Some(
            "schema: spec-driven\nlocale: tw\nspec_locale: auto\ntdd: true\naudit: true\ncontext: 專案說明\nrules:\n  tasks:\n    - 完成後驗證\n",
        ));
        assert_eq!(settings.locale.as_deref(), Some("tw"));
        assert_eq!(settings.spec_locale.as_deref(), Some("auto"));
        assert!(settings.tdd);
        assert!(settings.audit);
        assert_eq!(settings.context.as_deref(), Some("專案說明"));
        assert_eq!(settings.rules["tasks"], ["完成後驗證"]);
        assert_eq!(settings.schema_artifacts, SPEC_DRIVEN_IDS);
        assert_eq!(settings.parse_error, None);
    }

    // spec「產出政策的對話用語選項」Example「載入的對照」與無效值：本機與遠端的快照都照設定檔
    // 原樣帶出 conversation（未寫為 null、值域外的字串不改寫），鍵名是 conversation。
    // spec Scenario「環境變數不影響下拉」靠這條路保證：快照直接取 WorkflowConfig::from_text 的
    // 檔案值，不經引擎的 resolve_policy，而 SPECLINK_CONVERSATION 只在 resolve_policy 套用。
    // 這裡不另外設環境變數來測：測試平行跑，改行程的環境變數會干擾別的測試。
    #[test]
    fn settings_snapshots_carry_the_conversation_value_as_written() {
        use serde_json::json;
        for (tag, line, want) in [
            ("unset", "", json!(null)),
            ("plain", "conversation: plain\n", json!("plain")),
            ("technical", "conversation: technical\n", json!("technical")),
            ("casual", "conversation: casual\n", json!("casual")),
        ] {
            let text = format!("schema: spec-driven\n{line}");
            let fx = FixtureRoot::new(&format!("settings-conversation-{tag}"));
            fx.write("speclink/config.yaml", &text);
            let local = serde_json::to_value(read_settings_at(fx.root()).expect("read ok")).unwrap();
            assert_eq!(local["workflow"]["conversation"], want, "local {tag}");
            let remote = serde_json::to_value(read_workflow_settings_from_text(Some(&text))).unwrap();
            assert_eq!(remote["conversation"], want, "remote {tag}");
        }
    }

    // spec Example「政策欄位寫入效果」row 1。
    #[test]
    fn text_rewrite_adds_tdd_true_when_the_key_is_absent() {
        let fields = WorkflowPolicyFields { tdd: true, ..Default::default() };
        let output = rewrite_workflow_fields_text("schema: spec-driven\n", &fields)
            .expect("rewrite");
        let parsed = WorkflowConfig::from_text(Some(&output)).expect("parse output");
        assert_eq!(parsed.tdd, Some(true));
    }

    // spec Example「政策欄位寫入效果」row 2。
    #[test]
    fn text_rewrite_removes_tdd_when_reset_to_the_default() {
        let output = rewrite_workflow_fields_text(
            "schema: spec-driven\ntdd: true\n",
            &WorkflowPolicyFields::default(),
        )
        .expect("rewrite");
        let mapping: serde_yaml::Mapping = serde_yaml::from_str(&output).expect("mapping");
        assert!(!mapping.contains_key("tdd"), "default false removes the key: {output}");
    }

    // spec Example「政策欄位寫入效果」row 3。
    #[test]
    fn text_rewrite_adds_spec_locale_and_preserves_locale_and_rules_values() {
        let original = "locale: tw\nrules:\n  proposal:\n    - keep\n";
        let fields = WorkflowPolicyFields {
            locale: Some("tw".into()),
            spec_locale: Some("auto".into()),
            ..Default::default()
        };
        let output = rewrite_workflow_fields_text(original, &fields).expect("rewrite");
        let before = WorkflowConfig::from_text(Some(original)).expect("parse before");
        let after = WorkflowConfig::from_text(Some(&output)).expect("parse after");
        assert_eq!(after.spec_locale.as_deref(), Some("auto"));
        assert_eq!(after.locale, before.locale);
        assert_eq!(after.rules, before.rules);
    }

    #[test]
    fn text_rewrite_writes_the_worktree_value_the_page_sent() {
        // 本機的設定頁有 worktree 開關，送來的值就是目標狀態（不再從原檔回填；遠端沒有開關，
        // 見 remote_text_rewrite_keeps_the_worktree_key_of_the_document）：
        // 開→關要真的把鍵拿掉，否則畫面上關了、檔案裡還開著。
        let off = rewrite_workflow_fields_text(
            "schema: spec-driven\nworktree: true\n",
            &WorkflowPolicyFields { tdd: true, ..Default::default() },
        )
        .expect("rewrite");
        let parsed = WorkflowConfig::from_text(Some(&off)).expect("parse output");
        assert_eq!(parsed.worktree, None, "關閉時鍵應被移除（false＝預設）：{off}");
        assert_eq!(parsed.tdd, Some(true));

        let on = rewrite_workflow_fields_text(
            "schema: spec-driven\n",
            &WorkflowPolicyFields { worktree: true, ..Default::default() },
        )
        .expect("rewrite");
        let parsed = WorkflowConfig::from_text(Some(&on)).expect("parse output");
        assert_eq!(parsed.worktree, Some(true), "開啟時鍵應寫入：{on}");
    }

    // spec「產出政策的對話用語選項」Example「存檔的對照」：畫面送來的 conversation 就是目標狀態，
    // 選「白話」送空值＝移除鍵（檔案原本明寫 plain 也移除）。遠端存檔走這個文字改寫，本機存檔走
    // write_workflow_fields_at，兩條路各跑一次同一組對照。
    const CONTENT_LINES: &str = "context: |\n  keep me\nrules:\n  proposal:\n    - keep rule\n";

    /// (tag, 操作前的 conversation 行, 畫面送出的 conversation, tdd)
    const CONVERSATION_SAVE_ROWS: [(&str, &str, Option<&str>, bool); 4] = [
        ("add-technical", "", Some("technical"), false),
        ("plain-removes", "conversation: technical\n", None, false),
        ("explicit-plain-removed", "conversation: plain\n", None, true),
        ("technical-kept", "conversation: technical\n", Some("technical"), true),
    ];

    fn assert_conversation_saved(tag: &str, before: &str, sent: Option<&str>, tdd: bool, output: &str) {
        let mapping: serde_yaml::Mapping = serde_yaml::from_str(output).expect("mapping");
        let held = |key: &str| mapping.get(key).cloned();
        assert_eq!(held("conversation").as_ref().and_then(serde_yaml::Value::as_str), sent, "{tag}: {output}");
        assert_eq!(held("tdd").as_ref().and_then(serde_yaml::Value::as_bool), tdd.then_some(true), "{tag}: {output}");
        assert!(output.contains(CONTENT_LINES), "{tag}: rules 與 context 應逐字元不變：{output}");
        if sent.is_some() && !before.is_empty() {
            assert!(output.contains(before), "{tag}: 沒改的 conversation 行應逐字元不變：{output}");
        }
    }

    #[test]
    fn text_rewrite_writes_the_conversation_the_page_sent() {
        for (tag, before, sent, tdd) in CONVERSATION_SAVE_ROWS {
            let original = format!("schema: spec-driven\n{before}{CONTENT_LINES}");
            let fields = WorkflowPolicyFields { tdd, conversation: sent.map(Into::into), ..Default::default() };
            let output = rewrite_workflow_fields_text(&original, &fields).unwrap_or_else(|e| panic!("{tag}: {e}"));
            assert_conversation_saved(tag, before, sent, tdd, &output);
        }
    }

    #[test]
    fn content_text_rewrite_keeps_the_conversation_value() {
        let output = rewrite_workflow_content_text(
            "schema: spec-driven\nconversation: technical\n",
            &ContentEdit { context: ContextEdit::Set("new context".into()), ..Default::default() },
        )
        .expect("rewrite");
        let parsed = WorkflowConfig::from_text(Some(&output)).expect("parse output");
        assert_eq!(parsed.conversation.as_deref(), Some("technical"), "{output}");
    }

    // spec「無效的儲存值顯性呈現且不被改寫」：沒改選這一列就存檔時，畫面送回它持有的原值；
    // keep_unchanged_rows 把值域外的值換成設定檔當下的值，存檔照常成功、那一行不動。內容存檔
    // 本來就回填政策欄位的現值，結果一樣。
    #[test]
    fn text_rewrite_keeps_an_out_of_set_conversation_the_page_sends_back() {
        for (line, value) in [("conversation: casual", "casual"), ("conversation: \"a: b\"", "a: b")] {
            let original = format!("schema: spec-driven\n{line}\nlocale: tw\n");
            let output = rewrite_workflow_fields_text(
                &original,
                &WorkflowPolicyFields {
                    locale: Some("tw".into()),
                    tdd: true,
                    conversation: Some(value.into()),
                    ..Default::default()
                },
            )
            .unwrap_or_else(|e| panic!("{line}: {e}"));
            assert_eq!(output, format!("schema: spec-driven\n\ntdd: true\n\n{line}\nlocale: tw\n"));
            let parsed = WorkflowConfig::from_text(Some(&output)).expect("parse output");
            assert_eq!(parsed.conversation.as_deref(), Some(value));
        }
    }

    // spec「改選合法值即修復」：無效值改選「技術」存檔，以所選的值覆蓋。
    #[test]
    fn text_rewrite_replaces_an_out_of_set_conversation_with_the_chosen_value() {
        let output = rewrite_workflow_fields_text(
            "schema: spec-driven\nconversation: casual\n",
            &WorkflowPolicyFields { conversation: Some("technical".into()), ..Default::default() },
        )
        .expect("rewrite");
        let parsed = WorkflowConfig::from_text(Some(&output)).expect("parse output");
        assert_eq!(parsed.conversation.as_deref(), Some("technical"), "{output}");
    }

    // 值帶控制字元（`|` 區塊帶的換行、tab）時，畫面送回原值，存檔也成功，值讀回來不變。
    #[test]
    fn text_rewrite_keeps_a_conversation_with_control_characters() {
        for (line, value) in [("conversation: |\n  casual", "casual\n"), ("conversation: \"a\\tb\"", "a\tb")] {
            let original = format!("schema: spec-driven\n{line}\nlocale: tw\n");
            let output = rewrite_workflow_fields_text(
                &original,
                &WorkflowPolicyFields {
                    locale: Some("tw".into()),
                    tdd: true,
                    conversation: Some(value.into()),
                    ..Default::default()
                },
            )
            .unwrap_or_else(|e| panic!("{line}: {e}"));
            let parsed = WorkflowConfig::from_text(Some(&output)).expect("parse output");
            assert_eq!(parsed.conversation.as_deref(), Some(value), "{output}");
            assert_eq!(parsed.tdd, Some(true), "{output}");
        }
    }

    #[test]
    fn content_text_rewrite_keeps_an_out_of_set_conversation() {
        let output = rewrite_workflow_content_text(
            "schema: spec-driven\nconversation: casual\n",
            &ContentEdit { context: ContextEdit::Set("new context".into()), ..Default::default() },
        )
        .expect("rewrite");
        let parsed = WorkflowConfig::from_text(Some(&output)).expect("parse output");
        assert_eq!(parsed.conversation.as_deref(), Some("casual"), "{output}");
        assert_eq!(parsed.context.as_deref(), Some("new context"));
    }

    #[test]
    fn content_text_rewrite_preserves_policy_and_the_untouched_rules_value() {
        let original = "schema: spec-driven\nlocale: tw\ntdd: true\ncontext: old\nrules:\n  tasks:\n    - keep me\n";
        let output = rewrite_workflow_content_text(
            original,
            &ContentEdit { context: ContextEdit::Set("new context".into()), ..Default::default() },
        )
        .expect("rewrite");
        let before = WorkflowConfig::from_text(Some(original)).expect("parse before");
        let after = WorkflowConfig::from_text(Some(&output)).expect("parse after");
        assert_eq!(after.context.as_deref(), Some("new context"));
        assert_eq!(after.rules, before.rules);
        assert_eq!(after.locale, before.locale);
        assert_eq!(after.tdd, before.tdd);
    }

    // --- 寫入：雙重驗證與失敗浮出（spec 需求「設定寫入具解析驗證且失敗浮出」） ---

    use speclink_core::config::WorkflowPolicyFields;
    use std::path::Path;

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
    }

    fn set_readonly(path: &Path, ro: bool) {
        let mut perms = std::fs::metadata(path).unwrap().permissions();
        perms.set_readonly(ro);
        std::fs::set_permissions(path, perms).unwrap();
    }

    /// 讓寫檔階段必定失敗。unix 上原子寫的暫存檔看目錄權限、退回的直寫看檔案
    /// 權限——兩者都鎖才逼得出失敗；Windows 的 rename 覆蓋唯讀檔與直寫唯讀檔
    /// 都會被拒，鎖檔案即可。
    fn block_writes(path: &Path, blocked: bool) {
        #[cfg(unix)]
        set_readonly(path.parent().unwrap(), blocked);
        set_readonly(path, blocked);
    }

    #[test]
    fn write_workflow_fields_replaces_targets_and_keeps_untouched_keys() {
        // spec Scenario「寫入政策欄位且未觸及鍵原樣保留」。
        let fx = FixtureRoot::new("wf-write");
        let doc = "schema: spec-driven\ncontext: |\n  keep me\nrules:\n  proposal:\n    - keep rule\n";
        fx.write("speclink/config.yaml", doc);
        let fields = WorkflowPolicyFields { tdd: true, ..Default::default() };
        write_workflow_fields_at(fx.root(), &fields).expect("write ok");
        // 手術改寫：tdd 插於 schema 之下、前後恰一空行，其餘行逐位元保留（不再整檔重排）。
        assert_eq!(
            read(&fx.root().join("speclink/config.yaml")),
            "schema: spec-driven\n\ntdd: true\n\ncontext: |\n  keep me\nrules:\n  proposal:\n    - keep rule\n"
        );
    }

    #[test]
    fn write_workflow_fields_writes_the_conversation_the_page_sent() {
        for (tag, before, sent, tdd) in CONVERSATION_SAVE_ROWS {
            let fx = FixtureRoot::new(&format!("wf-conversation-{tag}"));
            fx.write("speclink/config.yaml", &format!("schema: spec-driven\n{before}{CONTENT_LINES}"));
            let fields = WorkflowPolicyFields { tdd, conversation: sent.map(Into::into), ..Default::default() };
            write_workflow_fields_at(fx.root(), &fields).unwrap_or_else(|e| panic!("{tag}: {e}"));
            assert_conversation_saved(tag, before, sent, tdd, &read(&fx.root().join("speclink/config.yaml")));
            assert!(!fx.root().join(".claude").exists(), "{tag}: 存檔不應同步技能檔");
        }
    }

    #[test]
    fn switching_to_technical_and_back_to_plain_restores_the_file() {
        // spec「切到技術再切回白話後設定檔回到原狀」：經整組政策寫入，先寫 technical 再寫空值，
        // 檔案逐位元回到原文——新增時補的空行，移除時收回來。
        let original = "schema: spec-driven\n\n# Workflow policy (optional)\n# conversation: technical\n\n# Project context (optional)\n";
        let fx = FixtureRoot::new("wf-conversation-round-trip");
        fx.write("speclink/config.yaml", original);
        let path = fx.root().join("speclink/config.yaml");
        let technical = WorkflowPolicyFields { conversation: Some("technical".into()), ..Default::default() };
        write_workflow_fields_at(fx.root(), &technical).expect("technical saves");
        assert!(read(&path).contains("\nconversation: technical\n"), "got: {}", read(&path));
        write_workflow_fields_at(fx.root(), &WorkflowPolicyFields::default()).expect("plain saves");
        assert_eq!(read(&path), original);
    }

    #[test]
    fn write_workflow_fields_keeps_an_out_of_set_conversation_the_page_sends_back() {
        // spec「無效的儲存值顯性呈現且不被改寫」：本機存檔遇到畫面送回的值域外字串也成功，那一行不動。
        let fx = FixtureRoot::new("wf-conversation-out-of-set");
        fx.write("speclink/config.yaml", "schema: spec-driven\nlocale: tw\nconversation: casual\n");
        let fields = WorkflowPolicyFields {
            locale: Some("tw".into()),
            audit: true,
            conversation: Some("casual".into()),
            ..Default::default()
        };
        write_workflow_fields_at(fx.root(), &fields).expect("write ok");
        assert_eq!(
            read(&fx.root().join("speclink/config.yaml")),
            "schema: spec-driven\n\naudit: true\n\nlocale: tw\nconversation: casual\n"
        );
    }

    // spec「沒改選無效值時存檔不動這一列」「沒改選未知值時存檔不動該鍵」的 Example「沒改選時沿用
    // 寫入當下的值」：畫面選不到值域外的值，送來的值域外字串就是「這一列沒有改」，寫入沿用設定檔
    // 當下的值——別人改過的值留著、被移除的鍵不會回來，也不因這一列被拒。
    #[test]
    fn write_workflow_fields_keeps_the_file_value_of_a_row_the_page_did_not_change() {
        let sent = |set: fn(&mut WorkflowPolicyFields)| {
            let mut fields = WorkflowPolicyFields { tdd: true, ..Default::default() };
            set(&mut fields);
            fields
        };
        // (tag, 設定檔在寫入當下的那一行；空字串＝沒有這個鍵, 畫面送來的整組欄位)
        let rows = [
            ("conversation-same", "conversation: casual\n", sent(|f| f.conversation = Some("casual".into()))),
            ("conversation-changed", "conversation: technical\n", sent(|f| f.conversation = Some("casual".into()))),
            ("conversation-removed", "", sent(|f| f.conversation = Some("casual".into()))),
            ("locale-same", "locale: 繁體中文\n", sent(|f| f.locale = Some("繁體中文".into()))),
            ("locale-changed", "locale: ja\n", sent(|f| f.locale = Some("繁體中文".into()))),
            ("spec-locale-removed", "", sent(|f| f.spec_locale = Some("zh".into()))),
        ];
        for (tag, line, fields) in rows {
            let fx = FixtureRoot::new(&format!("wf-unchanged-row-{tag}"));
            fx.write("speclink/config.yaml", &format!("schema: spec-driven\n{line}"));
            write_workflow_fields_at(fx.root(), &fields).unwrap_or_else(|e| panic!("{tag}: {e}"));
            let gap = if line.is_empty() { "" } else { "\n" };
            assert_eq!(
                read(&fx.root().join("speclink/config.yaml")),
                format!("schema: spec-driven\n\ntdd: true\n{gap}{line}"),
                "{tag}"
            );
        }
    }

    // spec「產出政策的 worktree 開關」Scenario「remote 工作區存檔不動 worktree 鍵」：遠端的設定頁
    // 沒有這個開關，寫入沿用文件當下的值，不看送來的值。沒改選的無效值在遠端入口同樣沿用當下的值。
    #[test]
    fn remote_text_rewrite_keeps_the_worktree_key_of_the_document() {
        let tdd_on = WorkflowPolicyFields { tdd: true, ..Default::default() };
        let kept = rewrite_remote_workflow_fields_text("schema: spec-driven\nworktree: true\n", &tdd_on)
            .expect("rewrite");
        assert_eq!(kept, "schema: spec-driven\n\ntdd: true\n\nworktree: true\n");

        let sent_on = WorkflowPolicyFields { tdd: true, worktree: true, ..Default::default() };
        let absent = rewrite_remote_workflow_fields_text("schema: spec-driven\n", &sent_on).expect("rewrite");
        assert_eq!(absent, "schema: spec-driven\n\ntdd: true\n");

        // Scenario「remote 工作區存檔收掉明寫的 worktree: false」：沿用的是值。明寫的 false 照
        // 「設回預設值即移除鍵」收掉，和 tdd、audit 一樣；生效的值仍是關閉。
        let explicit_off =
            rewrite_remote_workflow_fields_text("schema: spec-driven\nworktree: false\n", &sent_on)
                .expect("rewrite");
        assert_eq!(explicit_off, "schema: spec-driven\n\ntdd: true\n");

        let casual = WorkflowPolicyFields { tdd: true, conversation: Some("casual".into()), ..Default::default() };
        let other = rewrite_remote_workflow_fields_text("schema: spec-driven\nconversation: technical\n", &casual)
            .expect("rewrite");
        assert_eq!(other, "schema: spec-driven\n\ntdd: true\n\nconversation: technical\n");
    }

    #[test]
    fn write_workflow_fields_leaves_no_temp_residue() {
        // spec Scenario「設定寫入走同一原子入口」的觀察面：寫入成功後目錄無暫存
        // 殘留、內容為完整全文（收編一旦回歸普通 fs::write 前者仍綠，但殘留斷言
        // 釘住原子入口的成功路徑契約）。
        let fx = FixtureRoot::new("wf-write-atomic-face");
        fx.write("speclink/config.yaml", "schema: spec-driven\n");
        let fields = WorkflowPolicyFields { tdd: true, ..Default::default() };
        write_workflow_fields_at(fx.root(), &fields).expect("write ok");
        let residue: Vec<String> = std::fs::read_dir(fx.root().join("speclink"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(residue.is_empty(), "temp residue left behind: {residue:?}");
        let text = read(&fx.root().join("speclink/config.yaml"));
        assert!(
            text.contains("schema: spec-driven") && text.contains("tdd: true"),
            "content is the complete new document: {text}"
        );
    }

    #[test]
    fn write_refuses_to_turn_worktree_off_while_one_is_active() {
        // spec Scenario「關閉遇活躍 worktree 浮出擋下」：訊息列出 change 名、分支
        // 與路徑並指出收尾方式，config 檔逐位元不變。
        // fixture 的 attach_worktree 會寫入 worktree: true 的 config 並回報 git
        // 拼法的路徑——訊息裡的路徑同樣來自 git，期望與其同源才對得上。
        let fx = FixtureRoot::new("wf-write-wt-block");
        fx.add_change("add-auth", "");
        let wt = fx.attach_worktree("add-auth");
        let before = read(&fx.root().join("speclink/config.yaml"));

        let err = write_workflow_fields_at(fx.root(), &WorkflowPolicyFields::default())
            .expect_err("有活躍 worktree 時必須拒絕");

        assert!(err.contains("add-auth"), "須列 change 名: {err}");
        assert!(err.contains("speclink/add-auth"), "須列分支: {err}");
        assert!(err.contains(wt.path().to_str().unwrap()), "須列路徑: {err}");
        assert!(err.contains("worktree-merge"), "須指出收尾方式: {err}");
        assert_eq!(read(&fx.root().join("speclink/config.yaml")), before, "檔案不得變動");
    }

    #[test]
    fn toggling_worktree_on_a_legacy_layout_never_moves_the_spec_folder() {
        // spec「技能足跡同步不遷移規格資料夾」Scenario「桌面切換 worktree 不遷移」：遷移只走
        // 技能檔提示的「更新」（會暫停監看、說明改名）。
        let fx = FixtureRoot::legacy("wf-write-wt-legacy");
        fx.write(".speclink.yaml", "tools: [claude]\n");
        fx.write("openspec/changes/demo/.openspec.yaml", "schema: spec-driven\n");
        let fields = WorkflowPolicyFields { worktree: true, ..WorkflowPolicyFields::default() };
        write_workflow_fields_at(fx.root(), &fields).expect("write ok");
        assert!(fx.root().join("openspec/changes/demo/.openspec.yaml").is_file(), "openspec/ 原封不動");
        assert!(!fx.root().join("speclink").exists());
        for skill in ["speclink-apply-with-worktree", "speclink-worktree-merge"] {
            assert!(fx.root().join(".claude/skills").join(skill).join("SKILL.md").is_file(), "{skill}");
        }
    }

    #[test]
    fn write_turns_worktree_off_when_none_is_active() {
        // 無活躍 worktree（此 fixture 連 git repo 都不是）＝ fail-open，照常寫入。
        let fx = FixtureRoot::new("wf-write-wt-free");
        fx.write("speclink/config.yaml", "schema: spec-driven\nworktree: true\n");
        write_workflow_fields_at(fx.root(), &WorkflowPolicyFields::default()).expect("write ok");
        let text = read(&fx.root().join("speclink/config.yaml"));
        let parsed = WorkflowConfig::from_text(Some(&text)).expect("parse");
        assert_eq!(parsed.worktree, None, "關閉後鍵應被移除: {text}");
    }

    #[test]
    fn write_workflow_fields_creates_config_when_absent() {
        let fx = FixtureRoot::new("wf-write-fresh");
        let fields = WorkflowPolicyFields { locale: Some("tw".into()), ..Default::default() };
        write_workflow_fields_at(fx.root(), &fields).expect("write ok");
        let text = read(&fx.root().join("speclink/config.yaml"));
        let new: WorkflowConfig = serde_yaml::from_str(&text).expect("output parses");
        assert_eq!(new.locale.as_deref(), Some("tw"));
    }

    #[test]
    fn write_workflow_fields_refuses_unparseable_original_and_leaves_file_intact() {
        // spec Scenario「解析失敗的檔案拒絕寫入」＋「寫入驗證失敗檔案不變」的寫前面。
        let fx = FixtureRoot::new("wf-write-bad");
        let bad = "rules: [unclosed\n";
        fx.write("speclink/config.yaml", bad);
        let err = write_workflow_fields_at(fx.root(), &WorkflowPolicyFields::default())
            .expect_err("must refuse");
        assert!(err.contains("config.yaml"), "must name the file: {err}");
        assert!(!err.contains('\n'), "single line: {err:?}");
        assert_eq!(read(&fx.root().join("speclink/config.yaml")), bad, "file must be untouched");
    }

    #[test]
    fn write_workflow_fields_surfaces_write_failure_with_file_and_stage() {
        // 擋下寫入觸發寫檔階段失敗：Err 指明檔案與階段、內容逐字元不變。
        let fx = FixtureRoot::new("wf-write-ro");
        let doc = "locale: tw\n";
        fx.write("speclink/config.yaml", doc);
        let path = fx.root().join("speclink/config.yaml");
        block_writes(&path, true);
        let err = write_workflow_fields_at(fx.root(), &WorkflowPolicyFields::default())
            .expect_err("must fail");
        block_writes(&path, false);
        assert!(err.contains("config.yaml"), "must name the file: {err}");
        assert!(err.contains("write"), "must name the stage: {err}");
        assert!(!err.contains('\n'), "single line: {err:?}");
        assert_eq!(read(&path), doc, "file must be untouched");
    }

    #[test]
    fn write_tools_syncs_skills_for_newly_selected_codex() {
        // spec Scenario「tools 變更後技能同步」：加選 codex 生成 .agents/skills/
        // 而無 AGENTS.md。從 init 過的 claude 專案出發。
        let fx = FixtureRoot::new("tools-write-add");
        std::fs::remove_dir_all(fx.root().join("speclink")).unwrap();
        crate::project::init_project_at(fx.root(), &["claude".into()]).expect("init ok");
        write_tools_at(fx.root(), &["claude".into(), "codex".into()]).expect("write ok");
        let app = read(&fx.root().join(".speclink.yaml"));
        assert!(app.contains("claude") && app.contains("codex"), "tools recorded: {app}");
        assert!(!fx.root().join("AGENTS.md").exists(), "指令檔不得生成");
        assert!(fx.root().join(".agents").join("skills").is_dir());
    }

    #[test]
    fn write_tools_adds_then_prunes_copilot_skills() {
        // spec Scenario「加選與取消 copilot 後技能同步」：加選生成 .github/skills/，
        // 取消後 speclink- 目錄全數移除，.github/ 下其他檔案不動。
        let fx = FixtureRoot::new("tools-write-copilot");
        std::fs::remove_dir_all(fx.root().join("speclink")).unwrap();
        crate::project::init_project_at(fx.root(), &["claude".into()]).expect("init ok");
        let workflow = fx.root().join(".github").join("workflows").join("ci.yml");
        std::fs::create_dir_all(workflow.parent().unwrap()).unwrap();
        std::fs::write(&workflow, "on: push\n").unwrap();
        let skills = fx.root().join(".github").join("skills");

        write_tools_at(fx.root(), &["claude".into(), "copilot".into()]).expect("add ok");
        let app = read(&fx.root().join(".speclink.yaml"));
        assert!(
            app.contains("claude") && app.contains("copilot"),
            "tools recorded: {app}"
        );
        assert!(skills.join("speclink-propose").join("SKILL.md").is_file());

        write_tools_at(fx.root(), &["claude".into()]).expect("remove ok");
        let app = read(&fx.root().join(".speclink.yaml"));
        assert!(!app.contains("copilot"), "tools recorded: {app}");
        assert!(!skills.exists(), "變空的 .github/skills/ 須移除");
        assert_eq!(read(&workflow), "on: push\n", ".github/ 下其他檔案不得變動");
    }

    #[test]
    fn write_tools_adds_then_prunes_pi_skills() {
        // spec Scenario「加選與取消 pi 後技能同步」：tools 為 [codex] 時加選 pi 生成
        // .pi/skills/，取消後 speclink- 目錄全數移除，.agents/skills/ 的 Codex 技能仍在。
        let fx = FixtureRoot::new("tools-write-pi");
        std::fs::remove_dir_all(fx.root().join("speclink")).unwrap();
        crate::project::init_project_at(fx.root(), &["codex".into()]).expect("init ok");
        let pi_skills = fx.root().join(".pi").join("skills");
        let codex_propose = fx.root().join(".agents").join("skills").join("speclink-propose").join("SKILL.md");
        let codex_before = read(&codex_propose);

        write_tools_at(fx.root(), &["codex".into(), "pi".into()]).expect("add ok");
        let app = read(&fx.root().join(".speclink.yaml"));
        assert!(app.contains("- codex\n- pi"), "tools recorded: {app}");
        assert!(pi_skills.join("speclink-propose").join("SKILL.md").is_file());

        write_tools_at(fx.root(), &["codex".into()]).expect("remove ok");
        let app = read(&fx.root().join(".speclink.yaml"));
        assert!(app.contains("- codex") && !app.contains("- pi"), "tools recorded: {app}");
        assert!(!pi_skills.exists(), ".pi/skills/ 下的 speclink- 目錄須全數移除");
        assert_eq!(read(&codex_propose), codex_before, ".agents/skills/ 不得變動");
    }

    #[test]
    fn write_tools_strips_a_legacy_instruction_marker() {
        // spec Scenario「tools 變更後技能同步」的遺留面（design D2）：同步時把舊版
        // 引擎注入的區塊剝掉，使用者自己的段落原樣保留。
        let fx = FixtureRoot::new("tools-write-strip");
        std::fs::remove_dir_all(fx.root().join("speclink")).unwrap();
        crate::project::init_project_at(fx.root(), &["claude".into()]).expect("init ok");
        std::fs::write(
            fx.root().join("CLAUDE.md"),
            "<!-- SPECLINK:START v1.0.0 -->\n\n舊路由表。\n\n<!-- SPECLINK:END -->\n我自己的段落\n",
        )
        .unwrap();

        write_tools_at(fx.root(), &["claude".into(), "codex".into()]).expect("write ok");

        let md = read(&fx.root().join("CLAUDE.md"));
        assert!(!md.contains("<!-- SPECLINK:START"), "遺留區塊須被剝除：{md}");
        assert_eq!(md, "我自己的段落\n", "使用者段落須原樣保留");
    }

    #[test]
    fn write_tools_prunes_deselected_tool_leftovers() {
        let fx = FixtureRoot::new("tools-write-prune");
        std::fs::remove_dir_all(fx.root().join("speclink")).unwrap();
        crate::project::init_project_at(fx.root(), &["claude".into(), "codex".into()])
            .expect("init ok");
        assert!(fx.root().join(".agents").join("skills").is_dir(), "precondition");
        write_tools_at(fx.root(), &["claude".into()]).expect("write ok");
        let app = read(&fx.root().join(".speclink.yaml"));
        assert!(app.contains("claude") && !app.contains("codex"), "tools recorded: {app}");
        // prune：speclink-* 技能目錄移除、遺留 marker 區塊自 AGENTS.md 剝除。
        let agents_skills = fx.root().join(".agents").join("skills");
        if agents_skills.is_dir() {
            let leftover: Vec<_> = std::fs::read_dir(&agents_skills)
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_string_lossy().starts_with("speclink-"))
                .collect();
            assert!(leftover.is_empty(), "speclink-* skills must be pruned: {leftover:?}");
        }
        if let Ok(agents_md) = std::fs::read_to_string(fx.root().join("AGENTS.md")) {
            assert!(!agents_md.contains("<!-- SPECLINK:START"), "marker must be stripped");
        }
    }

    #[test]
    fn write_tools_refuses_unparseable_original_and_leaves_file_intact() {
        let fx = FixtureRoot::new("tools-write-bad");
        let bad = "tools: [unclosed\n";
        fx.write(".speclink.yaml", bad);
        let err = write_tools_at(fx.root(), &["claude".into()]).expect_err("must refuse");
        assert!(err.contains(".speclink.yaml"), "must name the file: {err}");
        assert!(!err.contains('\n'), "single line: {err:?}");
        assert_eq!(read(&fx.root().join(".speclink.yaml")), bad, "file must be untouched");
    }

    #[test]
    fn write_tools_rejects_unknown_tool_name_before_touching_disk() {
        let fx = FixtureRoot::new("tools-write-unknown");
        let doc = "tools:\n  - claude\n";
        fx.write(".speclink.yaml", doc);
        let err = write_tools_at(fx.root(), &["claude".into(), "vscode".into()])
            .expect_err("must reject");
        assert!(err.contains("vscode"), "must name the offender: {err}");
        assert_eq!(read(&fx.root().join(".speclink.yaml")), doc, "file must be untouched");
    }

    // --- context／rules／schemaArtifacts 讀取擴充（design D3） ---

    const SPEC_DRIVEN_IDS: [&str; 4] = ["proposal", "design", "specs", "tasks"];
    const NO_SPEC_CHANGE_IDS: [&str; 3] = ["proposal", "design", "tasks"];

    // --- 產出流程快照組裝（desktop-schema-panel design D1） ---

    /// 最小合法自訂 schema：單一 artifact、模板檔在 templates/plan.md。
    const CUSTOM_SCHEMA_YAML: &str = "name: my-flow\nversion: 1\nartifacts:\n  - id: plan\n    generates: plan.md\n    description: 計畫文件\n    template: plan.md\n    instruction: 先寫計畫\n";

    fn discovered(fx: &FixtureRoot) -> Workspace {
        Workspace::discover(fx.root()).expect("discover ok").expect("is a project")
    }

    #[test]
    fn schemas_snapshot_lists_builtin_with_full_artifact_details() {
        // spec Scenario「詳情唯讀呈現內容」的資料面：內建 spec-driven 與 no-spec-change
        // 依序在前，每個 artifact 帶 description／instruction／template 全文。
        let fx = FixtureRoot::new("schemas-builtin");
        let ws = discovered(&fx);
        let snap = schemas_snapshot(Some(&ws), None);
        let builtins: [(&str, &[&str]); 2] =
            [("spec-driven", &SPEC_DRIVEN_IDS), ("no-spec-change", &NO_SPEC_CHANGE_IDS)];
        let names: Vec<&str> = snap.iter().take(2).map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["spec-driven", "no-spec-change"], "內建依序在前");
        for (entry, (name, ids)) in snap.iter().zip(builtins) {
            assert_eq!(entry.name, name);
            assert_eq!(entry.source, "package");
            assert_eq!(entry.artifact_ids, ids, "{name}: artifact 圖為引擎顯示序");
            assert_eq!(entry.error, None);
            for id in ids {
                let a = entry.artifacts.iter().find(|a| a.id == *id).expect("artifact present");
                assert!(!a.description.is_empty(), "{name}/{id} description 全文");
                assert!(
                    a.instruction.as_deref().is_some_and(|s| !s.is_empty()),
                    "{name}/{id} instruction 全文"
                );
                assert!(
                    a.template.as_deref().is_some_and(|s| !s.is_empty()),
                    "{name}/{id} template 全文"
                );
            }
        }
    }

    #[test]
    fn schemas_snapshot_lists_project_and_user_layers_with_sources() {
        // spec Scenario「清單列出可解析的 schema」＋ Example「清單一列的形狀」的
        // 來源層級欄位：內建之外，專案層與 user 層各自帶正確 source。
        let fx = FixtureRoot::new("schemas-layers");
        let ws = discovered(&fx);
        fx.write("speclink/schemas/my-flow/schema.yaml", CUSTOM_SCHEMA_YAML);
        fx.write("speclink/schemas/my-flow/templates/plan.md", "# 計畫模板\n");
        fx.write(
            "userdir/schemas/their-flow/schema.yaml",
            &CUSTOM_SCHEMA_YAML.replace("my-flow", "their-flow"),
        );
        fx.write("userdir/schemas/their-flow/templates/plan.md", "# user 層模板\n");
        let snap = schemas_snapshot(Some(&ws), Some(&fx.root().join("userdir")));
        let names: Vec<(&str, &str)> =
            snap.iter().map(|s| (s.name.as_str(), s.source.as_str())).collect();
        assert_eq!(
            names,
            [
                ("spec-driven", "package"),
                ("no-spec-change", "package"),
                ("my-flow", "project"),
                ("their-flow", "user"),
            ],
            "內建先、專案層次之、user 層最後"
        );
        let custom = &snap[2];
        assert_eq!(custom.artifact_ids, ["plan"]);
        let plan = &custom.artifacts[0];
        assert_eq!(plan.description, "計畫文件");
        assert_eq!(plan.instruction.as_deref(), Some("先寫計畫"));
        assert_eq!(plan.template.as_deref(), Some("# 計畫模板\n"));
    }

    #[test]
    fn schemas_snapshot_marks_a_broken_schema_without_dropping_the_list() {
        // design D1：壞 schema 逐項標記錯誤，不拖垮整份快照。
        let fx = FixtureRoot::new("schemas-broken");
        let ws = discovered(&fx);
        fx.write("speclink/schemas/bad-flow/schema.yaml", "artifacts: [unclosed\n");
        fx.write("speclink/schemas/my-flow/schema.yaml", CUSTOM_SCHEMA_YAML);
        fx.write("speclink/schemas/my-flow/templates/plan.md", "# 計畫模板\n");
        let snap = schemas_snapshot(Some(&ws), None);
        let bad = snap.iter().find(|s| s.name == "bad-flow").expect("broken entry listed");
        let msg = bad.error.as_deref().expect("error marked");
        assert!(!msg.is_empty() && !msg.contains('\n'), "single line: {msg:?}");
        assert!(bad.artifacts.is_empty(), "壞項不呈現猜測的內容");
        let good = snap.iter().find(|s| s.name == "my-flow").expect("good entry survives");
        assert_eq!(good.error, None);
        assert_eq!(good.artifact_ids, ["plan"]);
    }

    #[test]
    fn read_schemas_at_walks_the_local_layers_and_rejects_non_projects() {
        // local 入口：discover 專案根、三層解析；非專案為 loud error。
        let fx = FixtureRoot::new("schemas-entry");
        let snap = read_schemas_at(fx.root()).expect("read ok");
        assert_eq!(snap[0].name, "spec-driven");
        assert!(read_schemas_at(&std::env::temp_dir()).is_err());
    }

    #[test]
    fn builtin_schemas_lists_only_the_embedded_builtins() {
        // remote 面資料來源（design D3 前置）：只有內嵌內建，不讀任何磁碟層。
        let snap = builtin_schemas();
        let rows: Vec<(&str, &str, Vec<String>)> = snap
            .iter()
            .map(|s| (s.name.as_str(), s.source.as_str(), s.artifact_ids.clone()))
            .collect();
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            rows,
            [
                ("spec-driven", "package", ids(&SPEC_DRIVEN_IDS)),
                ("no-spec-change", "package", ids(&NO_SPEC_CHANGE_IDS)),
            ]
        );
    }

    #[test]
    fn schemas_snapshot_carries_the_disk_path_for_file_backed_layers() {
        // spec「產出流程的編輯入口」資料面：專案層與 user 層項目帶目錄絕對路徑
        //（開啟所在資料夾的把手），內建無磁碟檔案為 None。
        let fx = FixtureRoot::new("schemas-path");
        let ws = discovered(&fx);
        fx.write("speclink/schemas/my-flow/schema.yaml", CUSTOM_SCHEMA_YAML);
        fx.write("speclink/schemas/my-flow/templates/plan.md", "# 計畫模板\n");
        fx.write(
            "userdir/schemas/their-flow/schema.yaml",
            &CUSTOM_SCHEMA_YAML.replace("my-flow", "their-flow"),
        );
        fx.write("userdir/schemas/their-flow/templates/plan.md", "# user 層模板\n");
        let user_dir = fx.root().join("userdir");
        let snap = schemas_snapshot(Some(&ws), Some(&user_dir));
        assert_eq!(snap[0].path, None, "內建在 binary 內、無磁碟路徑");
        let project = snap.iter().find(|s| s.name == "my-flow").expect("project entry");
        assert_eq!(
            project.path.as_deref(),
            fx.root().join("speclink").join("schemas").join("my-flow").to_str(),
            "專案層帶目錄絕對路徑"
        );
        let user = snap.iter().find(|s| s.name == "their-flow").expect("user entry");
        assert_eq!(
            user.path.as_deref(),
            user_dir.join("schemas").join("their-flow").to_str(),
            "user 層路徑由快照組裝端解析"
        );
        // camelCase serialize（橋接 payload 慣例）。
        let json = serde_json::to_value(&snap).expect("serialize");
        assert!(json[0].get("path").is_some());
    }

    // --- remote 模式的內建限縮與誤解析修正（desktop-schema-panel design D3） ---

    #[test]
    fn remote_snapshot_resolves_builtin_by_the_embedded_definition() {
        // spec Example「remote 解析結果表」row 1／row 2：內建名以內嵌定義解析。
        // row 2 的「本機 user 層同名不參與」由結構保證（remote 入口不收、也不
        // 推導任何 user 層目錄）；此處以引擎層對照證明「若參與，結果會不同」。
        let fx = FixtureRoot::new("remote-schema-shadow");
        fx.write(
            "userdir/schemas/spec-driven/schema.yaml",
            &CUSTOM_SCHEMA_YAML.replace("my-flow", "spec-driven"),
        );
        fx.write("userdir/schemas/spec-driven/templates/plan.md", "# shadow\n");
        let user_dir = fx.root().join("userdir");
        let shadowed =
            speclink_core::schema::resolve_with(None, Some(&user_dir), "spec-driven")
                .expect("found")
                .expect("parses");
        assert_eq!(shadowed.artifact_ids(), ["plan"], "user 層定義若參與，artifact 圖不同");

        let s = read_workflow_settings_from_text(Some("schema: spec-driven\n"));
        assert_eq!(s.schema_artifacts, SPEC_DRIVEN_IDS, "內嵌定義解析，本機定義不參與");
        assert!(s.schema_known);
    }

    #[test]
    fn remote_snapshot_resolves_no_spec_change_by_the_embedded_definition() {
        // spec Example「remote 解析結果表」no-spec-change 列：以內嵌定義解析，artifact 圖為
        // proposal、design、tasks。「本機 user 層同名不參與」同 spec-driven 列由結構保證
        //（remote 入口不收、也不推導任何 user 層目錄）；此處以引擎層對照證明「若參與，結果會不同」。
        let fx = FixtureRoot::new("remote-schema-nsc");
        fx.write(
            "userdir/schemas/no-spec-change/schema.yaml",
            &CUSTOM_SCHEMA_YAML.replace("my-flow", "no-spec-change"),
        );
        fx.write("userdir/schemas/no-spec-change/templates/plan.md", "# shadow\n");
        let user_dir = fx.root().join("userdir");
        let shadowed =
            speclink_core::schema::resolve_with(None, Some(&user_dir), "no-spec-change")
                .expect("found")
                .expect("parses");
        assert_eq!(shadowed.artifact_ids(), ["plan"], "user 層定義若參與，artifact 圖不同");

        let s = read_workflow_settings_from_text(Some("schema: no-spec-change\n"));
        assert_eq!(s.schema_artifacts, NO_SPEC_CHANGE_IDS, "內嵌定義解析，本機定義不參與");
        assert!(s.schema_known);
    }

    #[test]
    fn remote_snapshot_reports_non_builtin_as_unknown() {
        // spec Example「remote 解析結果表」my-flow 列：非內建不解析——schemaKnown
        // false、產出規則分節不呈現猜測的固定鍵。
        let s = read_workflow_settings_from_text(Some("schema: my-flow\n"));
        assert_eq!(s.schema_artifacts, Vec::<String>::new());
        assert!(!s.schema_known, "非內建＝遠端自訂尚不支援");
        assert_eq!(s.parse_error, None, "非內建不是解析錯誤，是顯性狀態");
    }

    #[test]
    fn local_snapshot_keeps_three_layer_resolution() {
        // design D3：限縮只作用於 remote 入口——local（workspace Some）三層不變。
        let fx = FixtureRoot::new("local-schema-layers");
        fx.write("speclink/config.yaml", "schema: my-flow\n");
        fx.write("speclink/schemas/my-flow/schema.yaml", CUSTOM_SCHEMA_YAML);
        fx.write("speclink/schemas/my-flow/templates/plan.md", "# 計畫模板\n");
        let s = read_settings_at(fx.root()).expect("read ok");
        assert_eq!(s.workflow.schema_artifacts, ["plan"], "專案層自訂 schema 照常解析");
        assert!(s.workflow.schema_known);
    }

    // --- 切換寫入與 fork（desktop-schema-panel design D2 的 local 面） ---

    #[test]
    fn write_workflow_schema_updates_the_key_and_preserves_every_other_byte() {
        // spec Scenario「切換寫入且其餘內容保留」：僅 schema 鍵行變動。
        let fx = FixtureRoot::new("schema-write");
        fx.write(
            "speclink/config.yaml",
            "schema: spec-driven\n# 註解保留\nlocale: tw\n",
        );
        write_workflow_schema_at(fx.root(), "my-flow").expect("write ok");
        assert_eq!(
            read(&fx.root().join("speclink/config.yaml")),
            "schema: my-flow\n# 註解保留\nlocale: tw\n"
        );
    }

    #[test]
    fn write_workflow_schema_refuses_a_broken_file_and_leaves_it_intact() {
        // spec Scenario「壞檔拒寫顯性失敗」：檔案一個位元組不變。
        let fx = FixtureRoot::new("schema-write-bad");
        let bad = "rules: [unclosed\n";
        fx.write("speclink/config.yaml", bad);
        let err = write_workflow_schema_at(fx.root(), "my-flow").expect_err("must refuse");
        assert!(!err.is_empty() && !err.contains('\n'), "single line: {err:?}");
        assert_eq!(read(&fx.root().join("speclink/config.yaml")), bad, "file untouched");
    }

    #[test]
    fn fork_schema_copies_into_the_project_layer() {
        // spec Scenario「fork 產出專案層複本」：speclink/schemas/spec-driven-custom/
        // 建立（schema.yaml 與 templates），快照清單反映新專案層項目。
        // 複本名固定為引擎預設 <source>-custom——UI 不收自訂名（review R2：
        // 生產路徑恆為預設，砍掉未被要求的參數）。
        let fx = FixtureRoot::new("schema-fork");
        let name = fork_schema_at(fx.root(), "spec-driven").expect("fork ok");
        assert_eq!(name, "spec-driven-custom");
        let dir = fx.root().join("speclink/schemas/spec-driven-custom");
        assert!(dir.join("schema.yaml").is_file());
        assert!(dir.join("templates").is_dir());
        let snap = read_schemas_at(fx.root()).expect("read ok");
        let forked = snap.iter().find(|s| s.name == "spec-driven-custom").expect("listed");
        assert_eq!(forked.source, "project");
        assert_eq!(forked.artifact_ids, SPEC_DRIVEN_IDS);
    }

    // --- 建立骨架（desktop-schema-panel design D5；spec「產出流程的建立」） ---

    #[test]
    fn init_schema_creates_the_default_skeleton_and_the_snapshot_reflects_it() {
        // spec Example「建立輸入與結果」row 1：my-flow → 骨架建立、清單新增專案層項目。
        let fx = FixtureRoot::new("schema-init");
        init_schema_at(fx.root(), "my-flow").expect("init ok");
        let dir = fx.root().join("speclink/schemas/my-flow");
        assert!(dir.join("schema.yaml").is_file());
        assert!(dir.join("templates").is_dir());
        let snap = read_schemas_at(fx.root()).expect("read ok");
        let created = snap.iter().find(|s| s.name == "my-flow").expect("listed");
        assert_eq!(created.source, "project");
        assert_eq!(created.error, None, "引擎骨架必須自我通過解析");
        assert!(!created.artifact_ids.is_empty(), "預設佈局帶 artifact 圖");
    }

    #[test]
    fn init_schema_rejects_an_invalid_name_and_leaves_the_disk_untouched() {
        // spec Example「建立輸入與結果」row 2＋Scenario「不合法名稱顯性失敗」。
        let fx = FixtureRoot::new("schema-init-badname");
        let err = init_schema_at(fx.root(), "My Flow").expect_err("must refuse");
        assert!(err.contains("kebab-case"), "engine message surfaced: {err}");
        assert!(!fx.root().join("speclink/schemas").exists(), "磁碟不變");
    }

    #[test]
    fn init_schema_surfaces_the_engine_error_when_the_target_exists() {
        // spec Example「建立輸入與結果」row 3：同名再建拒絕、既有骨架不變。
        let fx = FixtureRoot::new("schema-init-dup");
        init_schema_at(fx.root(), "my-flow").expect("first init ok");
        let before = read(&fx.root().join("speclink/schemas/my-flow/schema.yaml"));
        let err = init_schema_at(fx.root(), "my-flow").expect_err("must refuse");
        assert!(err.contains("already exists"), "engine message surfaced: {err}");
        assert_eq!(
            read(&fx.root().join("speclink/schemas/my-flow/schema.yaml")),
            before,
            "既有骨架不得被覆寫"
        );
    }

    // --- 刪除（desktop-schema-panel design D7；spec「產出流程的刪除」） ---

    #[test]
    fn delete_schema_removes_a_project_layer_schema_and_the_snapshot_reflects_it() {
        // spec Scenario「刪除經確認後移除專案層目錄」的 core 面。
        let fx = FixtureRoot::new("schema-delete");
        fx.write("speclink/config.yaml", "schema: spec-driven\n");
        fx.write("speclink/schemas/my-flow/schema.yaml", CUSTOM_SCHEMA_YAML);
        fx.write("speclink/schemas/my-flow/templates/plan.md", "# 計畫模板\n");
        delete_schema_at(fx.root(), "my-flow").expect("delete ok");
        assert!(!fx.root().join("speclink/schemas/my-flow").exists(), "整個目錄移除");
        let snap = read_schemas_at(fx.root()).expect("read ok");
        assert!(snap.iter().all(|s| s.name != "my-flow"), "清單不再列出");
    }

    #[test]
    fn delete_schema_refuses_the_active_schema_and_leaves_it_intact() {
        // spec Scenario「使用中的 schema 拒刪」：錯誤浮出、目錄原封不動。
        let fx = FixtureRoot::new("schema-delete-active");
        fx.write("speclink/config.yaml", "schema: my-flow\n");
        fx.write("speclink/schemas/my-flow/schema.yaml", CUSTOM_SCHEMA_YAML);
        fx.write("speclink/schemas/my-flow/templates/plan.md", "# 計畫模板\n");
        let err = delete_schema_at(fx.root(), "my-flow").expect_err("must refuse");
        assert!(!err.is_empty() && !err.contains('\n'), "single line: {err:?}");
        assert!(fx.root().join("speclink/schemas/my-flow/schema.yaml").is_file(), "目錄不變");
    }

    #[test]
    fn delete_schema_refuses_a_missing_directory() {
        let fx = FixtureRoot::new("schema-delete-missing");
        fx.write("speclink/config.yaml", "schema: spec-driven\n");
        assert!(delete_schema_at(fx.root(), "no-such-flow").is_err());
    }

    #[test]
    fn fork_schema_surfaces_the_engine_error_when_the_target_exists() {
        // 契約失敗形：fork 目標已存在時浮出引擎的既有錯誤訊息。
        let fx = FixtureRoot::new("schema-fork-dup");
        fork_schema_at(fx.root(), "spec-driven").expect("first fork ok");
        let err = fork_schema_at(fx.root(), "spec-driven").expect_err("must refuse");
        assert!(err.contains("already exists"), "engine message surfaced: {err}");
    }

    #[test]
    fn delete_schema_rejects_an_invalid_name_before_touching_the_disk() {
        // review S7：name 不經 kebab-case 驗證時 `..` 可讓 remove_dir_all 逃出
        // 專案目錄——與 init／fork 同一道名稱門。
        let fx = FixtureRoot::new("schema-delete-badname");
        fx.write("speclink/config.yaml", "schema: spec-driven\n");
        fx.write("outside/schema.yaml", "decoy\n");
        let err = delete_schema_at(fx.root(), "../../outside").expect_err("must refuse");
        assert!(err.contains("kebab-case"), "name gate surfaced: {err}");
        assert!(fx.root().join("outside/schema.yaml").is_file(), "專案外目錄不得被觸碰");
    }

    #[test]
    fn schema_entry_serializes_camel_case() {
        // 橋接 payload 一律 camelCase（沿 SettingsSnapshot 慣例）。
        let snap = builtin_schemas();
        let json = serde_json::to_value(&snap).expect("serialize");
        assert!(json[0].get("artifactIds").is_some(), "camelCase key");
        assert!(json[0]["artifacts"][0].get("description").is_some());
    }

    fn sections(pairs: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
            .collect()
    }

    #[test]
    fn read_settings_includes_context_rules_and_schema_artifacts() {
        let fx = FixtureRoot::new("settings-content");
        fx.write(
            "speclink/config.yaml",
            "schema: spec-driven\ncontext: |\n  第一行\n  第二行\nrules:\n  tasks:\n    - 先寫失敗測試\n    - 更新文件\n  proposal:\n    - 提案必須列出影響的 crates\n",
        );
        let s = read_settings_at(fx.root()).expect("read ok");
        assert_eq!(s.workflow.context.as_deref(), Some("第一行\n第二行\n"));
        assert_eq!(
            s.workflow.rules.get("tasks").map(Vec::as_slice),
            Some(["先寫失敗測試".to_string(), "更新文件".to_string()].as_slice()),
            "entry order preserved"
        );
        assert_eq!(
            s.workflow.rules.get("proposal").map(Vec::as_slice),
            Some(["提案必須列出影響的 crates".to_string()].as_slice())
        );
        assert_eq!(s.workflow.schema_artifacts, SPEC_DRIVEN_IDS);
        // 橋接 payload 一律 camelCase。
        let json = serde_json::to_value(&s).expect("serialize");
        assert!(json["workflow"].get("schemaArtifacts").is_some(), "camelCase key");
        assert!(json["workflow"].get("context").is_some());
        assert!(json["workflow"].get("rules").is_some());
    }

    #[test]
    fn read_settings_absent_workflow_reports_unset_content_with_default_schema_artifacts() {
        // 檔案缺席＝未設定狀態；活躍 schema 為預設 spec-driven，固定鍵分節仍可呈現。
        let fx = FixtureRoot::new("settings-content-absent");
        let s = read_settings_at(fx.root()).expect("read ok");
        assert_eq!(s.workflow.context, None);
        assert!(s.workflow.rules.is_empty());
        assert_eq!(s.workflow.schema_artifacts, SPEC_DRIVEN_IDS);
    }

    #[test]
    fn read_settings_parse_error_empties_content_fields() {
        // 解析失敗浮出 parseError；內容欄位不得以猜測值呈現（表單將整份停用）。
        let fx = FixtureRoot::new("settings-content-bad");
        fx.write("speclink/config.yaml", "rules: [unclosed\n");
        let s = read_settings_at(fx.root()).expect("read ok");
        assert!(s.workflow.parse_error.is_some());
        assert_eq!(s.workflow.context, None);
        assert!(s.workflow.rules.is_empty());
        assert!(s.workflow.schema_artifacts.is_empty(), "no schema known for a broken file");
    }

    // --- context／rules 寫入（design D4 雙重驗證沿用） ---

    #[test]
    fn write_workflow_content_sets_context_and_rules_and_keeps_policy() {
        // spec Scenario「編輯專案說明並儲存」＋政策欄位不受內容寫入波及。
        let fx = FixtureRoot::new("wf-content-write");
        let doc = "schema: spec-driven\nlocale: tw\ntdd: true\nrules:\n  proposal:\n    - 舊規則\n";
        fx.write("speclink/config.yaml", doc);
        let rules = sections(&[("proposal", &["舊規則"]), ("tasks", &["@完成後執行全部測試"])]);
        write_workflow_content_at(
            fx.root(),
            &ContentEdit { context: ContextEdit::Set("新的專案說明\n跨兩行\n".into()), rules: Some(&rules), ..Default::default() },
        )
        .expect("write ok");
        let text = read(&fx.root().join("speclink/config.yaml"));
        let new: WorkflowConfig = serde_yaml::from_str(&text).expect("output parses");
        assert_eq!(new.context.as_deref(), Some("新的專案說明\n跨兩行\n"));
        assert_eq!(
            new.rules.get("tasks").map(Vec::as_slice),
            Some(["@完成後執行全部測試".to_string()].as_slice()),
            "reserved-char entry round-trips"
        );
        assert_eq!(new.locale.as_deref(), Some("tw"), "policy keys untouched");
        assert_eq!(new.tdd, Some(true));
        assert_eq!(new.schema.as_deref(), Some("spec-driven"));
    }

    #[test]
    fn write_workflow_content_clearing_removes_keys() {
        // spec Scenario「清空即移除鍵」。
        let fx = FixtureRoot::new("wf-content-clear");
        fx.write(
            "speclink/config.yaml",
            "schema: spec-driven\ncontext: 舊說明\nrules:\n  tasks:\n    - t1\n",
        );
        write_workflow_content_at(fx.root(), &ContentEdit { context: ContextEdit::Set("   ".into()), rules: Some(&sections(&[("tasks", &[])])), ..Default::default() })
            .expect("write ok");
        let text = read(&fx.root().join("speclink/config.yaml"));
        let m: serde_yaml::Mapping = serde_yaml::from_str(&text).expect("mapping");
        assert!(!m.contains_key("context"), "blank context removes the key: {text}");
        assert!(!m.contains_key("rules"), "all-empty rules removes the key: {text}");
        assert!(m.contains_key("schema"));
    }

    #[test]
    fn write_workflow_content_refuses_unparseable_original_and_leaves_file_intact() {
        let fx = FixtureRoot::new("wf-content-bad");
        let bad = "rules: [unclosed\n";
        fx.write("speclink/config.yaml", bad);
        let err = write_workflow_content_at(fx.root(), &ContentEdit { context: ContextEdit::Set("x".into()), ..Default::default() })
            .expect_err("must refuse");
        assert!(err.contains("config.yaml"), "must name the file: {err}");
        assert!(!err.contains('\n'), "single line: {err:?}");
        assert_eq!(read(&fx.root().join("speclink/config.yaml")), bad, "file must be untouched");
    }

    #[test]
    fn write_workflow_content_surfaces_write_failure_with_file_and_stage() {
        let fx = FixtureRoot::new("wf-content-ro");
        let doc = "context: old\n";
        fx.write("speclink/config.yaml", doc);
        let path = fx.root().join("speclink/config.yaml");
        block_writes(&path, true);
        let err = write_workflow_content_at(fx.root(), &ContentEdit { context: ContextEdit::Set("new".into()), ..Default::default() })
            .expect_err("must fail");
        block_writes(&path, false);
        assert!(err.contains("config.yaml"), "must name the file: {err}");
        assert!(err.contains("write"), "must name the stage: {err}");
        assert!(!err.contains('\n'), "single line: {err:?}");
        assert_eq!(read(&path), doc, "file must be untouched");
    }
    // --- 審查規則（review-rules-config）：快照帶出 review 與 12 條名稱、只寫 review ---

    use speclink_core::config::{ReviewBaseline, ReviewConfig};

    fn review_of(baseline: ReviewBaseline, lists: [&[&str]; 3]) -> ReviewConfig {
        let list = |items: &[&str]| items.iter().map(|s| s.to_string()).collect();
        ReviewConfig {
            baseline,
            critical: list(lists[0]),
            warning: list(lists[1]),
            suggestion: list(lists[2]),
        }
    }

    #[test]
    fn read_settings_carries_review_and_the_engine_smell_names() {
        let fx = FixtureRoot::new("settings-review");
        fx.write("speclink/config.yaml", "review:\n  baseline: replace\n  critical:\n    - 不得寫死金鑰\n");
        let s = read_settings_at(fx.root()).expect("read ok");
        assert_eq!(s.workflow.review, review_of(ReviewBaseline::Replace, [&["不得寫死金鑰"], &[], &[]]));
        assert_eq!(s.workflow.review_baseline_smells, speclink_core::skills::REVIEW_BASELINE_SMELLS);
        let json = serde_json::to_value(&s.workflow).expect("serializes");
        assert_eq!(
            json["review"],
            serde_json::json!({"baseline": "replace", "critical": ["不得寫死金鑰"], "warning": [], "suggestion": []})
        );
        let names = json["reviewBaselineSmells"].as_array().expect("camelCase array");
        assert_eq!(names.len(), 12);
        assert_eq!(names[0], "Mysterious Name");
        // 未寫 review（含遠端的 from-text 入口）＝預設值，12 條照樣帶出。
        let w = read_workflow_settings_from_text(Some("schema: spec-driven\n"));
        assert_eq!(w.review, ReviewConfig::default());
        assert_eq!(w.review_baseline_smells.len(), 12);
    }

    #[test]
    fn read_settings_review_typo_surfaces_a_parse_error_naming_the_key() {
        // spec Scenario「解析失敗時停用編輯」：解析說明含 critcal。
        let fx = FixtureRoot::new("settings-review-typo");
        fx.write("speclink/config.yaml", "review:\n  critcal:\n    - x\n");
        let s = read_settings_at(fx.root()).expect("read ok");
        let msg = s.workflow.parse_error.expect("parse error surfaced");
        assert!(msg.contains("critcal") && !msg.contains('\n'), "single line naming the key: {msg:?}");
        assert_eq!(s.workflow.review, ReviewConfig::default(), "no guessed values on a broken file");
    }

    #[test]
    fn write_workflow_content_writes_only_review_and_keeps_every_other_key() {
        // spec Scenario「編輯並儲存僅寫 review」：context、rules 與政策欄位逐字元不變。
        let fx = FixtureRoot::new("wf-review-write");
        let prefix = "schema: spec-driven\nlocale: tw\ntdd: true\ncontext: |\n  說明\nrules:\n  tasks:\n    - t1\n";
        fx.write("speclink/config.yaml", &format!("{prefix}review:\n  warning:\n    - 舊規則\n"));
        let want = review_of(ReviewBaseline::Extend, [&[], &["舊規則", "新增的公開 API 要有對應的測試"], &[]]);
        write_workflow_content_at(fx.root(), &ContentEdit { review: Some(&want), ..Default::default() }).expect("write ok");
        let text = read(&fx.root().join("speclink/config.yaml"));
        assert!(text.starts_with(prefix), "everything outside review is byte-identical: {text}");
        let cfg = WorkflowConfig::from_text(Some(&text)).expect("output parses");
        assert_eq!(cfg.review(), want);
    }

    #[test]
    fn write_workflow_content_review_removal_matches_the_spec_example_table() {
        // spec Example「移除語意」——逐列對應。
        let rows: [(&str, ReviewConfig, Option<&str>); 3] = [
            (
                "review:\n  critical:\n    - c\n  warning:\n    - w\n",
                review_of(ReviewBaseline::Extend, [&["c"], &[], &[]]),
                Some("review:\n  critical:\n  - c\n"),
            ),
            (
                "review:\n  baseline: replace\n  critical:\n    - c\n",
                review_of(ReviewBaseline::Extend, [&["c"], &[], &[]]),
                Some("review:\n  critical:\n  - c\n"),
            ),
            ("review:\n  suggestion:\n    - s\n", ReviewConfig::default(), None),
        ];
        for (i, (before, want, block)) in rows.into_iter().enumerate() {
            let fx = FixtureRoot::new(&format!("wf-review-remove-{i}"));
            fx.write("speclink/config.yaml", &format!("schema: spec-driven\n{before}"));
            write_workflow_content_at(fx.root(), &ContentEdit { review: Some(&want), ..Default::default() }).expect("write ok");
            let text = read(&fx.root().join("speclink/config.yaml"));
            match block {
                Some(block) => assert_eq!(text, format!("schema: spec-driven\n{block}"), "row {i}"),
                None => assert_eq!(text, "schema: spec-driven\n", "row {i}: review key removed"),
            }
        }
    }

    #[test]
    fn content_text_rewrite_with_no_review_edit_leaves_the_review_block() {
        let original = "schema: spec-driven\ncontext: old\nreview:\n  baseline: replace # kept\n";
        let output = rewrite_workflow_content_text(original, &ContentEdit { context: ContextEdit::Set("new".into()), ..Default::default() })
            .expect("rewrite");
        assert!(output.ends_with("review:\n  baseline: replace # kept\n"), "{output}");
    }

    // --- 子代理模型（desktop-subagent-model-page）：快照帶出 subagent_model 與內建清單、只寫 subagent_model ---

    use speclink_core::config::ToolName;

    fn subagent_of(
        review: &[(&str, &str)],
        verify: &[(&str, &str)],
        choices: &[(&str, &[&str])],
    ) -> SubagentModelConfig {
        let cells = |pairs: &[(&str, &str)]| {
            pairs.iter().map(|(tool, model)| (ToolName::parse(tool).unwrap(), model.to_string())).collect()
        };
        SubagentModelConfig {
            review: cells(review),
            verify: cells(verify),
            choices: choices
                .iter()
                .map(|(tool, names)| (ToolName::parse(tool).unwrap(), names.iter().map(|n| n.to_string()).collect()))
                .collect(),
        }
    }

    #[test]
    fn read_settings_carries_subagent_model_and_the_engine_builtin_lists() {
        // spec Scenario「唯讀呈現」的 config；JSON 形狀見設計「快照帶出子代理模型與內建清單」。
        let fx = FixtureRoot::new("settings-subagent");
        fx.write(
            "speclink/config.yaml",
            "subagent_model:\n  review:\n    claude: opus\n    codex: gpt-6.1-sol\n  verify:\n    claude: sonnet\n  choices:\n    codex: [gpt-6.1-sol, gpt-6-astra]\n",
        );
        let s = read_settings_at(fx.root()).expect("read ok");
        assert_eq!(
            s.workflow.subagent_model,
            subagent_of(
                &[("claude", "opus"), ("codex", "gpt-6.1-sol")],
                &[("claude", "sonnet")],
                &[("codex", &["gpt-6.1-sol", "gpt-6-astra"])],
            )
        );
        let json = serde_json::to_value(&s.workflow).expect("serializes");
        assert_eq!(
            json["subagentModel"],
            serde_json::json!({
                "review": {"claude": "opus", "codex": "gpt-6.1-sol"},
                "verify": {"claude": "sonnet"},
                "choices": {"codex": ["gpt-6.1-sol", "gpt-6-astra"]},
            })
        );
        assert_eq!(
            json["builtinSubagentModels"],
            serde_json::json!({"claude": ["sonnet", "opus", "haiku", "fable"]})
        );
        // 缺席（含遠端的 from-text 入口）＝三個鍵恆在、各為空物件，內建清單照樣帶出。
        let absent = serde_json::to_value(read_workflow_settings_from_text(Some("schema: spec-driven\n")))
            .expect("serializes");
        assert_eq!(absent["subagentModel"], serde_json::json!({"review": {}, "verify": {}, "choices": {}}));
        assert_eq!(absent["builtinSubagentModels"], json["builtinSubagentModels"]);
    }

    #[test]
    fn read_settings_subagent_model_typo_surfaces_a_parse_error_naming_the_key() {
        // spec Scenario「解析失敗時停用編輯」：解析說明含 reveiw。
        let fx = FixtureRoot::new("settings-subagent-typo");
        fx.write("speclink/config.yaml", "subagent_model:\n  reveiw:\n    claude: opus\n");
        let s = read_settings_at(fx.root()).expect("read ok");
        let msg = s.workflow.parse_error.expect("parse error surfaced");
        assert!(msg.contains("reveiw") && !msg.contains('\n'), "single line naming the key: {msg:?}");
        assert_eq!(s.workflow.subagent_model, SubagentModelConfig::default(), "no guessed values on a broken file");
        assert_eq!(s.workflow.builtin_subagent_models.len(), 1, "the engine lists do not depend on the file");
    }

    #[test]
    fn write_workflow_content_writes_only_subagent_model_and_keeps_every_other_key() {
        // spec Scenario「編輯並儲存僅寫 subagent_model」：context、rules、review 與政策欄位逐字元不變。
        let fx = FixtureRoot::new("wf-subagent-write");
        let prefix = "schema: spec-driven\nlocale: tw\ntdd: true\ncontext: |\n  說明\nrules:\n  tasks:\n    - t1\nreview:\n  warning:\n    - 舊規則\n";
        fx.write("speclink/config.yaml", &format!("{prefix}subagent_model:\n  verify:\n    claude: sonnet\n"));
        let want = subagent_of(&[], &[("claude", "sonnet"), ("codex", "gpt-6-astra")], &[]);
        write_workflow_content_at(fx.root(), &ContentEdit { subagent_model: Some(&want), ..Default::default() })
            .expect("write ok");
        let text = read(&fx.root().join("speclink/config.yaml"));
        assert!(text.starts_with(prefix), "everything outside subagent_model is byte-identical: {text}");
        let cfg = WorkflowConfig::from_text(Some(&text)).expect("output parses");
        assert_eq!(cfg.subagent_model(), want);
    }

    #[test]
    fn content_text_rewrite_with_no_subagent_edit_leaves_the_block_and_its_comments() {
        let original = "schema: spec-driven\ncontext: old\nsubagent_model:\n  review:\n    claude: opus # kept\n";
        let output = rewrite_workflow_content_text(
            original,
            &ContentEdit { context: ContextEdit::Set("new".into()), subagent_model: None, ..Default::default() },
        )
        .expect("rewrite");
        assert!(output.ends_with("subagent_model:\n  review:\n    claude: opus # kept\n"), "{output}");
    }

    #[test]
    fn subagent_model_payload_from_the_frontend_takes_the_strict_parse() {
        // Tauri 殼的 subagentModel 參數走同一個反序列化：非 kebab-case 的工具名稱、拼錯的子鍵與
        // 非字串的值在進入 desktop core 之前就被拒收（audit：型別混淆、注入路徑）。
        let parse = |value: serde_json::Value| serde_json::from_value::<SubagentModelConfig>(value);
        let ok = parse(serde_json::json!({"review": {"claude": "opus"}, "verify": {}, "choices": {"my-agent": ["a"]}}))
            .expect("a valid payload parses");
        assert_eq!(ok, subagent_of(&[("claude", "opus")], &[], &[("my-agent", &["a"])]));
        for bad in [
            serde_json::json!({"review": {"Claude Code": "opus"}}),
            serde_json::json!({"review": {"../x": "opus"}}),
            serde_json::json!({"reveiw": {}}),
            serde_json::json!({"review": {"claude": 1}}),
            serde_json::json!({"choices": {"codex": "gpt-6.1-sol"}}),
        ] {
            assert!(parse(bad.clone()).is_err(), "must be refused: {bad}");
        }
    }

    #[test]
    fn content_text_rewrite_with_a_subagent_edit_writes_the_cleaned_block() {
        // 遠端與本機共用的純文字改寫：模型值去空白、空值丟棄，清單去空白與空條目、空清單丟棄。
        let original = "schema: spec-driven\nsubagent_model:\n  review:\n    claude: opus # gone\n";
        let edit = subagent_of(
            &[("claude", " haiku "), ("codex", "  ")],
            &[("copilot", "gpt-5.6")],
            &[("codex", &[" gpt-6.1-sol ", "", "  "]), ("cursor", &["  "])],
        );
        let output = rewrite_workflow_content_text(original, &ContentEdit { subagent_model: Some(&edit), ..Default::default() })
            .expect("rewrite");
        let cfg = WorkflowConfig::from_text(Some(&output)).expect("output parses");
        assert_eq!(
            cfg.subagent_model(),
            subagent_of(&[("claude", "haiku")], &[("copilot", "gpt-5.6")], &[("codex", &["gpt-6.1-sol"])])
        );
        assert!(!output.contains("# gone"), "the whole block is replaced: {output}");
    }
}
