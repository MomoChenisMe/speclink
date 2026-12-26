#!/usr/bin/env node
// 文件截圖的場景佈置（user-documentation spec「使用者文件以截圖呈現實際介面」、
// design D1／D2）。本腳本不按快門——版面與時機交給人判斷，腳本只負責兩件人做
// 容易出錯的事：把使用者的 desktop 狀態安全地移開再放回，以及造出一個內容固定
// 的示範 workspace。
//
// 用法：
//   node scripts/docs/docs-screenshots.mjs --dry-run   只印出會搬什麼、會造什麼，不動任何檔案
//   node scripts/docs/docs-screenshots.mjs --setup     備份 → 佈置 → 等你拍完按 Enter → 還原
//   node scripts/docs/docs-screenshots.mjs --restore   單獨還原（--setup 中途當掉時的救援入口）
//
// desktop 沒有資料目錄隔離：分頁與連線都存在使用者層級的狀態目錄，dev 與安裝版
// 共用。要拍到乾淨的全新狀態只能整個移開再放回，因此還原在 Ctrl+C 下也必須執行。
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import readline from 'node:readline';
import { fileURLToPath, pathToFileURL } from 'node:url';

import { checkoutCliPath } from '../dev/cli.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');

/// tauri.conf.json 的 identifier；macOS 的兩處狀態落點都以它命名。
export const APP_IDENTIFIER = 'app.speclink.desktop';

/// 拍攝期間必須整個移開的使用者狀態。兩處分屬不同層，缺一不可：
/// - appConfigDir：connections.json（Server 連線清單）
/// - WebView 資料目錄：localStorage（speclink.projectTabs＝workspace 分頁、介面偏好）
///   分頁不在 appConfigDir——那裡的 tabs.json 是七月的殘留、現行程式碼已不再讀寫，
///   只搬 appConfigDir 的話截圖仍會帶著使用者真實的 workspace 名稱。
export function stateDirsFor({ home, platform }) {
  if (platform !== 'darwin') {
    throw new Error(`截圖場景腳本目前只支援 macOS，目前平台為 ${platform}`);
  }
  return [
    {
      key: 'app-config',
      label: '設定目錄（Server 連線清單）',
      path: path.posix.join(home, 'Library', 'Application Support', APP_IDENTIFIER),
    },
    {
      key: 'webview-data',
      label: 'WebView 資料目錄（workspace 分頁、介面偏好）',
      path: path.posix.join(home, 'Library', 'WebKit', APP_IDENTIFIER),
    },
  ];
}

/// 腳本自建的兩個工作路徑。備份刻意放在 home 而非暫存區——暫存區可能被系統清掉
/// 或在重開機後消失，而備份沒還原就等於使用者的分頁與連線設定消失。
export function pathsFor({ home, tmpdir }) {
  return {
    backupRoot: path.posix.join(home, '.speclink-docs-screenshots-backup'),
    // 目錄名會出現在分頁與視窗標題上，所以用中性的示範專案名。
    workspace: path.posix.join(tmpdir, 'acme-web'),
  };
}

/// 備份清單的落點（--restore 靠它知道哪些目錄「原本就不存在」）。
export function manifestPathIn(backupRoot) {
  return path.posix.join(backupRoot, 'manifest.json');
}

/// 每個狀態目錄對應一個以 key 命名的備份落點——兩處的目錄名相同，用 basename
/// 會互相覆蓋。
export function backupPlanFor({ stateDirs, backupRoot, exists }) {
  return stateDirs.map((dir) => ({
    key: dir.key,
    label: dir.label,
    source: dir.path,
    backup: path.posix.join(backupRoot, dir.key),
    existed: exists(dir.path),
  }));
}

/// 還原步驟：拍攝期間 app 會自行重建狀態目錄，所以兩種情況都要先刪掉現場的目錄，
/// 差別只在後面搬不搬得回來。原本不存在的不帶備份路徑——沒有東西可搬回。
export function restoreStepsFor(entries) {
  return entries.map((entry) =>
    entry.existed
      ? { key: entry.key, source: entry.source, backup: entry.backup, action: 'restore' }
      : { key: entry.key, source: entry.source, action: 'discard' },
  );
}

/// pgrep 的 exit code 語意：0＝有符合、1＝沒有符合、其餘＝pgrep 本身失敗。
/// 失敗絕不可當成「沒在跑」——那會讓備份在 app 執行中開始，還原結果被 app 退出時
/// 寫回的記憶體狀態覆蓋掉。
export function appIsRunning(result) {
  if (result.error) {
    throw new Error(`無法確認 desktop app 是否執行中（pgrep：${result.error.message}）`);
  }
  if (result.status === 0) return true;
  if (result.status === 1) return false;
  const how = result.status === null ? `signal ${result.signal}` : `exit ${result.status}`;
  throw new Error(`無法確認 desktop app 是否執行中（pgrep 以 ${how} 結束）`);
}

/// 備份：拒絕條件全部在任何搬移之前判定，被拒絕的路徑上一個檔案都不會動。
export function prepareBackup({ platform, home, backupRoot, isRunning, ops }) {
  const stateDirs = stateDirsFor({ home, platform });

  if (isRunning) {
    throw new Error(
      'Speclink desktop 正在執行——請先完全結束 app 再重跑（不代為結束 app：你可能正在裡面工作）',
    );
  }

  // 備份路徑還在，代表上一次拍攝沒有還原完成。覆蓋它就等於把使用者真正的設定
  // 換成拍攝期間的空白狀態，這是本腳本最不能犯的錯。
  if (ops.exists(backupRoot)) {
    throw new Error(
      `備份路徑已存在：${backupRoot}\n上一次拍攝沒有還原完成。先執行 --restore 把它搬回原位，再重跑 --setup。`,
    );
  }

  const plan = backupPlanFor({ stateDirs, backupRoot, exists: ops.exists });
  ops.mkdir(backupRoot);
  for (const entry of plan) {
    if (entry.existed) ops.rename(entry.source, entry.backup);
  }
  ops.writeFile(manifestPathIn(backupRoot), `${JSON.stringify({ entries: plan }, null, 2)}\n`);
  return plan;
}

/// 待拍清單（readme-open-source-refresh design「截圖依語言分目錄、檔名相同」）。
/// 每個檔名在 SHOT_LOCALES 的每個語言目錄各拍一張：英文文件引用 en/、繁中文件引用 zh-TW/。
export const SHOT_LIST = [
  { file: 'desktop-board.png', what: '看板四欄都有卡片' },
  { file: 'desktop-change-detail.png', what: '變更詳情頁（文件樹、內容、資訊三欄）' },
  { file: 'desktop-discussion.png', what: '討論詳情頁' },
  { file: 'desktop-spec.png', what: '規格詳情頁' },
  { file: 'desktop-archived.png', what: '已封存列表' },
  { file: 'desktop-manual.png', what: '手冊頁' },
  { file: 'desktop-settings.png', what: '設定模式' },
  { file: 'server-setup.png', what: 'server 初始設定第二步（建立專案與儲存庫）' },
  { file: 'server-overview.png', what: '後台總覽（含「開始使用」區塊）' },
  { file: 'server-members.png', what: '使用者詳情頁的成員資格' },
  { file: 'server-project.png', what: '專案詳情頁（儲存庫與成員）' },
  { file: 'desktop-tray.png', what: '系統匣面板（只擷取面板視窗，不含選單列）' },
  { file: 'claude-code-panel.png', what: 'Claude Code 技能列與側邊面板的看板分頁' },
  { file: 'claude-code-quality.png', what: 'Claude Code 側邊面板的品質分頁（列出示範審查工單）' },
  { file: 'claude-code-hash-menu.png', what: 'Claude Code 輸入框打 # 跳出的變更選單' },
  { file: 'herdr-panel.png', what: 'Herdr 視窗：左邊的階段徽章與 Agents 清單、右邊的 Speclink 面板，要看得到章的圖示和 ⋯ 展開的技能（用隔離視窗和假 agent 拍）' },
  { file: 'herdr-skill-picker.png', what: 'Herdr 的技能跳窗（只裁跳窗）' },
];

/// 截圖的介面語言，也是 SHOT_DIR 底下的子目錄名。
export const SHOT_LOCALES = ['en', 'zh-TW'];

/// 截圖存放位置（相對 repo root）。
export const SHOT_DIR = 'docs/assets/screenshots';

const TEAM_INVITES = {
  name: 'add-team-invites',
  state: 'proposed',
  capability: 'team-invites',
  description: 'Let team leads invite members by email',
  completedTasks: 0,
  artifacts: {
    proposal: `## Why

Adding someone to a shared store means asking a maintainer to run a CLI command. Team leads cannot grow their own team, so onboarding stalls on whoever holds the terminal.

## What Changes

- Send an invitation email carrying a single-use join link
- Let the lead pick the member role before the invitation goes out
- Expire unaccepted invitations so stale links cannot be redeemed

## Capabilities

### New Capabilities

- \`team-invites\`: Invite members by email and let them join without a maintainer

### Modified Capabilities

（None）

## Impact

- **Code**: server membership routes, settings UI
- **Behavior**: an invited member reaches the store without touching the CLI
`,
    design: `## Context

Membership is written directly by maintainers today. The store already knows every role, so the missing piece is a way to hand out a scoped, expiring token that a newcomer can redeem themselves.

## Goals / Non-Goals

**Goals:**
- One invitation link redeems exactly once
- The role is fixed when the invitation is issued, not when it is accepted
- An unaccepted invitation stops working on its own

**Non-Goals:**
- Bulk import from an external directory
- Self-service signup without an invitation

## Decisions

### Single-use tokens over shareable links

A shareable link cannot tell two people apart, so the audit trail loses who joined with which grant. Single-use tokens keep one row per member.

## Risks / Trade-offs

- A lost invitation email needs a reissue rather than a resend; accepted as the cost of single use.
`,
    tasks: `## 1. Invitation lifecycle

- [ ] 1.1 Issue an invitation with a fixed role and an expiry
- [ ] 1.2 Redeem an invitation exactly once
- [ ] 1.3 Reject expired and already-redeemed tokens

## 2. Surfaces

- [ ] 2.1 Add the invite form to the members screen
- [ ] 2.2 Show pending invitations with their expiry
`,
    spec: `## Purpose

Invite members to a shared store by email so a team lead can grow the team without a maintainer running CLI commands, with every grant traceable to a single redeemed invitation.

## ADDED Requirements

### Requirement: Invitation issuing

The system SHALL issue an invitation bound to one email address, one role and one expiry moment.

#### Scenario: Role is fixed at issue time
- **WHEN** a team lead issues an invitation with the editor role
- **THEN** the redeemed membership SHALL carry the editor role regardless of when it is accepted

### Requirement: Single redemption

The system SHALL allow each invitation to be redeemed at most once.

#### Scenario: Second redemption is refused
- **WHEN** an already-redeemed invitation link is opened again
- **THEN** the system SHALL refuse the redemption and SHALL NOT create a second membership
`,
  },
};

const SEARCH_RANKING = {
  name: 'improve-search-ranking',
  state: 'in-progress',
  capability: 'search-ranking',
  description: 'Rank search results by relevance instead of file order',
  completedTasks: 2,
  artifacts: {
    proposal: `## Why

Search walks files in directory order, so the match you want is rarely the first one you see. On a store with a few hundred specs, people scroll instead of read.

## What Changes

- Score matches by field weight, with titles above body text
- Break ties by recency so live work floats above archived work
- Show why a result matched

## Capabilities

### New Capabilities

- \`search-ranking\`: Order search results by relevance rather than by file order

### Modified Capabilities

（None）

## Impact

- **Code**: search index, results list
- **Behavior**: the first result is the one people actually open
`,
    design: `## Context

The index already stores every field separately, so ranking needs no new data — only a scoring pass between the match and the result list.

## Goals / Non-Goals

**Goals:**
- A title match outranks a body match for the same term
- Two equally scored results order by most recently touched
- The reason for a match is visible in the result row

**Non-Goals:**
- Fuzzy or phonetic matching
- Learning from click behaviour

## Decisions

### Static field weights over a learned model

Weights are readable and arguable in review; a learned model would need click data the product does not collect.

## Risks / Trade-offs

- Weights need retuning when new fields join the index; the ranking test suite pins the current expectations.
`,
    tasks: `## 1. Scoring

- [ ] 1.1 Score matches per field with static weights
- [ ] 1.2 Break score ties by last-touched time
- [ ] 1.3 Pin the ordering with a ranking test suite

## 2. Result list

- [ ] 2.1 Show the matched field on each result row
- [ ] 2.2 Keep keyboard navigation on the ranked order
`,
    spec: `## Purpose

Order search results by how well they match rather than by where the file sits on disk, so the most relevant spec, change or discussion is the first one a reader sees.

## ADDED Requirements

### Requirement: Relevance ordering

The system SHALL order search results by a relevance score computed from per-field weights.

#### Scenario: Title match outranks body match
- **WHEN** one document matches a term in its title and another matches the same term in its body
- **THEN** the title match SHALL appear above the body match

### Requirement: Stable tie-breaking

The system SHALL order equally scored results by the most recently touched document first.

#### Scenario: Equal scores order by recency
- **WHEN** two results carry the same relevance score
- **THEN** the more recently touched document SHALL appear first
`,
  },
};

const KEYBOARD_SHORTCUTS = {
  name: 'add-keyboard-shortcuts',
  state: 'ready',
  capability: 'keyboard-shortcuts',
  description: 'Reach the most used actions without the mouse',
  completedTasks: null,
  artifacts: {
    proposal: `## Why

Power users switch between the board, search and the editor dozens of times an hour. Every switch is a trip to the mouse.

## What Changes

- Add shortcuts for search, new item and switching views
- Show the shortcut next to each menu entry
- List every shortcut on one help sheet

## Capabilities

### New Capabilities

- \`keyboard-shortcuts\`: Reach the most used actions from the keyboard

### Modified Capabilities

（None）

## Impact

- **Code**: menu definitions, help sheet
- **Behavior**: the common actions work without the mouse
`,
    design: `## Context

The menu already names every action, so shortcuts can hang off the same action table instead of a second registry.

## Goals / Non-Goals

**Goals:**
- One table defines the action, its label and its shortcut
- The help sheet is generated from that table

**Non-Goals:**
- User-defined key bindings

## Decisions

### One action table

Labels and shortcuts that live in two places drift; one table keeps the menu and the help sheet in step.

## Risks / Trade-offs

- A shortcut can collide with a browser default; the table test rejects known collisions.
`,
    tasks: `## 1. Actions

- [ ] 1.1 Add shortcuts to the action table
- [ ] 1.2 Reject shortcuts that collide with browser defaults

## 2. Surfaces

- [ ] 2.1 Show the shortcut next to each menu entry
- [ ] 2.2 Generate the help sheet from the action table
`,
    spec: `## Purpose

Let readers reach the most used actions from the keyboard, with every shortcut discoverable from the menu and from one help sheet.

## ADDED Requirements

### Requirement: Shortcuts for common actions

The system SHALL provide keyboard shortcuts for search, new item and view switching.

#### Scenario: Search from anywhere
- **WHEN** a reader presses the search shortcut on any screen
- **THEN** the search field SHALL receive focus

### Requirement: Discoverable shortcuts

The system SHALL show each shortcut next to its menu entry and on the help sheet.

#### Scenario: Help sheet lists every shortcut
- **WHEN** a reader opens the help sheet
- **THEN** every action with a shortcut SHALL be listed with its key combination
`,
  },
};

const DARK_MODE = {
  name: 'add-dark-mode',
  state: 'archived',
  capability: 'dark-mode',
  description: 'Follow the system appearance and offer a manual override',
  completedTasks: null,
  artifacts: {
    proposal: `## Why

The app is bright white at every hour. People working in a dark room either squint or leave the app off screen.

## What Changes

- Follow the operating system appearance by default
- Offer a manual light or dark override in settings
- Keep the chosen appearance across restarts

## Capabilities

### New Capabilities

- \`dark-mode\`: Follow the system appearance with a manual override

### Modified Capabilities

（None）

## Impact

- **Code**: theme tokens, settings screen
- **Behavior**: the window matches the system appearance on first launch
`,
    design: `## Context

Colours are already expressed as tokens, so a second palette is a token swap rather than a restyle of every component.

## Goals / Non-Goals

**Goals:**
- First launch matches the system appearance with no configuration
- A manual override wins over the system setting until it is cleared
- Switching appearance does not reload the window

**Non-Goals:**
- User-authored themes
- Per-workspace appearance

## Decisions

### Token swap over a parallel stylesheet

Two stylesheets drift apart the moment a component ships a one-off colour; one token set keeps both appearances honest.

## Risks / Trade-offs

- Contrast has to be checked twice, once per appearance; covered by the token contrast test.
`,
    tasks: `## 1. Palette

- [ ] 1.1 Add the dark values to the colour token set
- [ ] 1.2 Check contrast in both appearances

## 2. Selection

- [ ] 2.1 Follow the system appearance on first launch
- [ ] 2.2 Persist the manual override across restarts
`,
    spec: `## Purpose

Render the desktop app in the appearance the reader expects: matching the operating system by default and honouring a manual light or dark choice, with the choice surviving a restart.

## ADDED Requirements

### Requirement: System appearance by default

The system SHALL adopt the operating system appearance when no manual override is set.

#### Scenario: First launch in a dark system
- **WHEN** the app launches with no stored appearance preference on a system set to dark
- **THEN** the window SHALL render in the dark appearance

### Requirement: Manual override wins

The system SHALL honour a manual appearance choice over the operating system setting until the choice is cleared.

#### Scenario: Override survives a restart
- **WHEN** a reader picks the light appearance and restarts the app
- **THEN** the window SHALL render in the light appearance even if the system is set to dark
`,
  },
};

const AUDIT_LOG = {
  name: 'add-audit-log',
  state: 'archived',
  capability: 'audit-log',
  description: 'Record who changed what and when',
  completedTasks: null,
  artifacts: {
    proposal: `## Why

When a setting changes unexpectedly, nobody can tell who changed it or when. Support tickets end in guesses.

## What Changes

- Record every settings and membership change with its actor and time
- Let admins filter the log by actor and by date
- Keep entries for 90 days

## Capabilities

### New Capabilities

- \`audit-log\`: Record who changed what and when, and let admins search it

### Modified Capabilities

（None）

## Impact

- **Code**: settings and membership writes, admin screen
- **Behavior**: every change leaves an entry an admin can find
`,
    design: `## Context

Settings and membership writes already go through one service, so the log can be written in the same transaction as the change it describes.

## Goals / Non-Goals

**Goals:**
- No change lands without its log entry
- Admins find an entry by actor or date in one step

**Non-Goals:**
- Logging read access

## Decisions

### Same transaction as the change

A log written after the fact can miss an entry when the process stops in between; one transaction cannot.

## Risks / Trade-offs

- The log grows with every change; entries older than 90 days are removed nightly.
`,
    tasks: `## 1. Recording

- [ ] 1.1 Write a log entry in the same transaction as each change
- [ ] 1.2 Remove entries older than 90 days

## 2. Admin screen

- [ ] 2.1 List entries newest first
- [ ] 2.2 Filter entries by actor and by date
`,
    spec: `## Purpose

Record every settings and membership change with its actor and time, and let admins find any entry from the last 90 days by actor or by date.

## ADDED Requirements

### Requirement: Every change is recorded

The system SHALL write a log entry with the actor, the time and the changed item in the same transaction as each settings or membership change.

#### Scenario: Change and entry land together
- **WHEN** an admin changes a member role
- **THEN** the log SHALL contain one entry naming the admin, the member and the new role

### Requirement: Admins can search the log

The system SHALL let admins filter log entries by actor and by date range.

#### Scenario: Filter by actor
- **WHEN** an admin filters the log by one actor
- **THEN** the system SHALL list only that actor's entries, newest first
`,
  },
};

/// 示範變更：看板四欄各至少一張卡，另有兩個已封存（規格頁才有兩份正式規格）。
/// 內容全部由本腳本產生，不引用任何真實資料。
export const DEMO_CHANGES = [TEAM_INVITES, SEARCH_RANKING, KEYBOARD_SHORTCUTS, DARK_MODE, AUDIT_LOG];

/// 已就緒變更上的一張未結審查工單（docs-tray-and-mod-screenshots design D2）。不蓋章，
/// 讓桌面詳情頁與 Claude Code 外掛的品質分頁都有內容。finding 為虛構，路徑只能是
/// 示範檔——審查範圍由 evidence 推出，add-round 拒收範圍外的路徑。
export const DEMO_REVIEW = {
  change: KEYBOARD_SHORTCUTS.name,
  file: {
    path: 'src/actions.ts',
    body: `// One table defines each action, its menu label and its shortcut.
export const actions = [
  { id: 'search', label: 'Search', shortcut: 'Mod+K' },
  { id: 'new-item', label: 'New item', shortcut: 'Mod+N' },
  { id: 'switch-view', label: 'Switch view', shortcut: 'Mod+1' },
];
`,
  },
  findings: [
    {
      severity: 'WARNING',
      path: 'src/actions.ts',
      text: 'Correctness: Mod+N opens a new browser window, and the collision check does not list it, so the shortcut never reaches the app.',
    },
    {
      severity: 'SUGGESTION',
      path: 'src/actions.ts',
      text: 'Standards: Export the action ids as a union type so a menu entry cannot name an action that does not exist.',
    },
  ],
};

/// 示範討論：已結論，讓討論頁不是空的。
export const DEMO_DISCUSSION = {
  slug: 'background-exports',
  topic: 'Should large exports run in the background?',
  status: 'concluded',
  context: 'Exporting a large store freezes the window until it finishes, so people assume the app has crashed and force-quit it.\n',
  rounds: [
    'Option A: run the export as a background job and report progress in a toast.\nOption B: keep it blocking but refuse exports above a size cap.\n\nOption B is cheaper, but the cap has to be guessed and the people it blocks are exactly the ones who need the export most.\n',
    'The import path already runs on the job queue, so Option A reuses it instead of adding a second mechanism.\nA 1,000-item threshold keeps small exports instant; above it the job takes over.\n',
  ],
  // 結論照 discuss 技能現行的寫法：Decision 一句起頭、其後一點一行，再接 Rationale 與 Rejected alternatives。
  conclusion: `**Decision**: Run large exports as a background job and report progress in a toast.
- Exports above 1,000 items move to the job queue; smaller exports stay instant.
- The toast shows progress and links to the file when it is ready.
- The import path reuses the same toast later.
**Rationale**: A size cap only moves the pain onto the largest stores, and those stores need the export most. A background job keeps the window responsive for everyone, and the job queue already exists for imports.
**Rejected alternatives**:
- Refuse exports above a size cap — the cap has to be guessed, and it blocks the largest stores
- Keep the export blocking with a spinner — the window still freezes, so people still force-quit
`,
};

/// 示範用的 git 身分：示範 workspace 內的 .meta.yaml 會記下 created_by，
/// 沿用使用者的全域 git 設定就會把真名與 email 拍進截圖裡。
const DEMO_IDENTITY = { name: 'Speclink Demo', email: 'demo@speclink.invalid' };

/// 示範手冊：符合 manual-pages 契約的最小一份（index、about 與取材自已封存規格的內容頁）。
/// generated 在寫檔當下才填——要晚於封存寫下的規格時戳，手冊頁才不會被標成可能過期。
export const DEMO_MANUAL = [
  {
    file: 'index.md',
    title: 'Acme Web manual',
    section: 'Getting started',
    order: 10,
    keywords: ['overview', 'getting started'],
    sources: [],
    body: `# Acme Web manual

Acme Web is the browser app the team ships to customers. This manual describes what it does today, page by page.

Three ideas carry the whole app:

- **Workspace**: the place where a team keeps its data and settings.
- **Appearance**: the app follows your system theme unless you pick one.
- **Audit log**: every settings and membership change leaves an entry.

Start with [Appearance and dark mode](appearance.md). Admins go to [Audit log](audit-log.md).`,
  },
  {
    file: 'appearance.md',
    title: 'Appearance and dark mode',
    section: 'Using the app',
    order: 20,
    keywords: ['dark mode', 'theme', 'appearance'],
    sources: ['dark-mode'],
    body: `# Appearance and dark mode

The app matches your operating system appearance the first time it opens. You do not need to set anything.

## Pick an appearance yourself

1. Open **Settings**.
2. Under **Appearance**, choose **Light** or **Dark**.
3. The window switches at once. It does not reload.

Your choice stays after a restart. Choose **System** to follow the operating system again.

> [!TIP]
> If the colours look wrong after a system change, check that **System** is selected.`,
  },
  {
    file: 'audit-log.md',
    title: 'Audit log',
    section: 'Administration',
    order: 30,
    keywords: ['audit', 'history', 'admin'],
    sources: ['audit-log'],
    body: `# Audit log

The audit log answers one question: who changed what, and when.

- Every settings change and every membership change writes one entry.
- An entry names the person, the time and the item that changed.
- Entries stay for 90 days.

## Find an entry

1. Open **Admin** → **Audit log**.
2. Filter by person, by date, or both.
3. The newest entries show first.

> [!NOTE]
> The log records changes only. Opening a page does not write an entry.`,
  },
  {
    file: 'about.md',
    title: 'About this manual',
    section: 'Reference',
    order: 90,
    keywords: ['sources', 'scope'],
    sources: [],
    body: `# About this manual

## Scope

Every page comes from the specs in \`speclink/specs/\`. The manual does not read the code.

## Contradictions in the specs

None found.

## Known limits

- The manual has no screenshots. When the app and the manual differ, trust the app.`,
  },
];

/// 一頁手冊的完整檔案內容：六欄 frontmatter、內文、頁尾出處行。
export function renderManualPage(page, generated) {
  const list = (items) => `[${items.join(', ')}]`;
  const sources =
    page.sources.length > 0
      ? page.sources.map((source) => `\`${source}\``).join('、')
      : 'this page introduces the manual; each page lists its own sources.';
  return [
    '---',
    `title: ${page.title}`,
    `section: ${page.section}`,
    `order: ${page.order}`,
    `keywords: ${list(page.keywords)}`,
    `sources: ${list(page.sources)}`,
    `generated: ${generated}`,
    '---',
    '',
    page.body.trim(),
    '',
    `**出處**：${sources}`,
    '',
  ].join('\n');
}

/// 帶本機時區偏移的 RFC 3339 秒級時戳（manual-pages 契約的 generated 格式）。
function localTimestamp(date = new Date()) {
  const pad = (n) => String(n).padStart(2, '0');
  const offset = -date.getTimezoneOffset();
  const sign = offset >= 0 ? '+' : '-';
  const hours = pad(Math.floor(Math.abs(offset) / 60));
  const minutes = pad(Math.abs(offset) % 60);
  return (
    `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}` +
    `T${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}${sign}${hours}:${minutes}`
  );
}

export function dryRunReport({ plan, workspace }) {
  const lines = ['[dry-run] 不會搬移、建立或刪除任何檔案。', '', '將備份的狀態目錄：'];
  for (const entry of plan) {
    const note = entry.existed ? '' : '（目前不存在，還原階段改為刪除拍攝期間產生的目錄）';
    lines.push(`  - ${entry.label}${note}`);
    lines.push(`      來源：${entry.source}`);
    lines.push(`      落點：${entry.backup}`);
  }
  lines.push('', `將建立的示範 workspace：${workspace}`, '', '示範內容：');
  for (const change of DEMO_CHANGES) {
    lines.push(`  - [${STATE_LABEL[change.state]}] ${change.name} — ${change.description}`);
  }
  lines.push(`  - [已結論的討論] ${DEMO_DISCUSSION.topic}`);
  const severities = DEMO_REVIEW.findings.map((f) => f.severity).join('、');
  lines.push(`  - [審查工單] ${DEMO_REVIEW.change} — 第一輪 ${severities}，不蓋章`);
  for (const page of DEMO_MANUAL) {
    lines.push(`  - [手冊頁] ${page.title}（${page.file}）`);
  }
  lines.push('', `待拍清單（每個檔名在 ${SHOT_LOCALES.map((l) => `${SHOT_DIR}/${l}/`).join(' 與 ')} 各一張）：`);
  for (const shot of SHOT_LIST) {
    lines.push(`  - ${shot.file} — ${shot.what}`);
  }
  return lines;
}

const STATE_LABEL = { proposed: '提案中', 'in-progress': '進行中', ready: '已就緒', archived: '已封存' };

// ---------------------------------------------------------------------------
// 以下為實際執行路徑（測試以注入的假 ops 覆蓋上方的純函式，不進入這一段）
// ---------------------------------------------------------------------------

const realOps = {
  exists: existsSync,
  mkdir: (target) => mkdirSync(target, { recursive: true }),
  rename: renameSync,
  writeFile: (target, body) => writeFileSync(target, body),
};

function detectAppRunning() {
  // 涵蓋安裝版與 dev 兩種執行形態：兩者的執行檔名相同，只有路徑不同。
  return appIsRunning(spawnSync('pgrep', ['-x', 'speclink-desktop']));
}

function run(command, args, options = {}) {
  const result = spawnSync(command, args, { stdio: 'inherit', ...options });
  if (result.error) {
    throw new Error(`${command} ${args.join(' ')} 無法執行：${result.error.message}`);
  }
  if (result.status !== 0) {
    const how = result.status === null ? `signal ${result.signal}` : result.status;
    throw new Error(`${command} ${args.join(' ')} 以非零結束（${how}）`);
  }
}

// 示範資料的變更是編出來的，不標到執行這支腳本的 Herdr 終端機上。
const cliEnv = () => ({ ...process.env, SPECLINK_TERMINAL_REPORT: 'false' });

function cli(workspace, args, options = {}) {
  const binary = checkoutCliPath();
  if (!existsSync(binary)) {
    throw new Error(`找不到 checkout 的 CLI：${binary}——先執行 cargo build -p speclink-cli`);
  }
  run(binary, args, { cwd: workspace, env: cliEnv(), ...options });
}

function cliJson(workspace, args) {
  const binary = checkoutCliPath();
  const result = spawnSync(binary, args, { cwd: workspace, env: cliEnv(), encoding: 'utf8' });
  if (result.error || result.status !== 0) {
    throw new Error(`speclink ${args.join(' ')} 失敗：${result.error?.message ?? result.stderr}`);
  }
  return JSON.parse(result.stdout);
}

/// 造出示範 workspace。全新目錄——既有內容一律先清掉，避免上一次拍攝的殘留混進畫面。
/// 對外開放是為了能單獨驗證示範內容，不必連帶搬動使用者的狀態目錄。
export function createDemoWorkspace(workspace) {
  rmSync(workspace, { recursive: true, force: true });
  mkdirSync(workspace, { recursive: true });

  run('git', ['init', '-q', '.'], { cwd: workspace });
  // local 設定蓋過全域：created_by 會被寫進每個 .meta.yaml。
  run('git', ['config', 'user.name', DEMO_IDENTITY.name], { cwd: workspace });
  run('git', ['config', 'user.email', DEMO_IDENTITY.email], { cwd: workspace });

  cli(workspace, ['init', '--tools', 'claude']);
  // 先 commit：task done 把當下的髒檔記進 evidence，不 commit 的話每個變更都會記到
  // init 產生的 .speclink.yaml，審查範圍就會跨變更撞名而解析不出來。
  run('git', ['add', '-A'], { cwd: workspace });
  run('git', ['commit', '-q', '-m', 'Initialize Speclink'], { cwd: workspace });

  for (const change of DEMO_CHANGES) {
    cli(workspace, ['new', 'change', change.name, '--description', change.description]);
    writeChangeArtifacts(workspace, change);

    if (change.state === 'proposed') continue;

    const reviewed = change.name === DEMO_REVIEW.change;
    // 審查基準要在標記進行中之前取，否則 review scope 會判定基準太晚。
    if (reviewed) cli(workspace, ['review', 'prepare', change.name]);
    cli(workspace, ['in-progress', 'add', change.name]);
    // 示範檔在 task done 之前寫好，才會記進 evidence、成為審查範圍。
    if (reviewed) writeDemoFile(workspace, DEMO_REVIEW.file);
    const ids = cliJson(workspace, ['instructions', 'apply', '--change', change.name, '--json']).tasks.map(
      (task) => task.id,
    );
    const done = change.completedTasks ?? ids.length;
    for (const id of ids.slice(0, done)) {
      cli(workspace, ['task', 'done', '--change', change.name, id]);
    }
    if (change.state === 'archived') cli(workspace, ['archive', change.name]);
    if (reviewed) openReviewTicket(workspace);
  }

  const { slug, topic, context, rounds, conclusion } = DEMO_DISCUSSION;
  cli(workspace, ['discuss', 'new', topic, '--slug', slug]);
  cli(workspace, ['discuss', 'context', slug], { input: context, stdio: ['pipe', 'inherit', 'inherit'] });
  for (const round of rounds) {
    cli(workspace, ['discuss', 'add-round', slug], { input: round, stdio: ['pipe', 'inherit', 'inherit'] });
  }
  cli(workspace, ['discuss', 'conclude', slug], {
    input: conclusion,
    stdio: ['pipe', 'inherit', 'inherit'],
  });

  const manualDir = path.join(workspace, 'speclink', 'manual');
  mkdirSync(manualDir, { recursive: true });
  const generated = localTimestamp();
  for (const page of DEMO_MANUAL) {
    writeFileSync(path.join(manualDir, page.file), renderManualPage(page, generated));
  }
}

function writeChangeArtifacts(workspace, change) {
  const dir = path.join(workspace, 'speclink', 'changes', change.name);
  writeFileSync(path.join(dir, 'proposal.md'), change.artifacts.proposal);
  writeFileSync(path.join(dir, 'design.md'), change.artifacts.design);
  writeFileSync(path.join(dir, 'tasks.md'), change.artifacts.tasks);
  const specDir = path.join(dir, 'specs', change.capability);
  mkdirSync(specDir, { recursive: true });
  writeFileSync(path.join(specDir, 'spec.md'), change.artifacts.spec);
}

function writeDemoFile(workspace, file) {
  const target = path.join(workspace, file.path);
  mkdirSync(path.dirname(target), { recursive: true });
  writeFileSync(target, file.body);
}

/// 凍結審查範圍後寫入第一輪，不蓋章。
function openReviewTicket(workspace) {
  const { change, findings } = DEMO_REVIEW;
  const { patchHash, paths } = cliJson(workspace, ['review', 'scope', change, '--json']);
  const round = [
    '**Phase**: discovery',
    `**Patch**: ${patchHash}`,
    '**Rules**: extend',
    `**Scope**: ${paths.join(', ')}`,
    ...findings.map((f) => `- [${f.severity}] ${f.path} — ${f.text}`),
  ];
  cli(workspace, ['review', 'add-round', change, '--stdin'], {
    input: `${round.join('\n')}\n`,
    stdio: ['pipe', 'inherit', 'inherit'],
  });
}

/// 還原：先刪掉現場的目錄，再把備份搬回。任一步失敗都印出備份路徑——使用者至少
/// 知道自己的設定還完整地躺在哪裡。
function restoreAll({ backupRoot, workspace }) {
  const manifest = manifestPathIn(backupRoot);
  if (!existsSync(manifest)) {
    console.log(`沒有待還原的備份（${manifest} 不存在）。`);
    rmSync(workspace, { recursive: true, force: true });
    return;
  }

  const { entries } = JSON.parse(readFileSync(manifest, 'utf8'));
  for (const step of restoreStepsFor(entries)) {
    try {
      rmSync(step.source, { recursive: true, force: true });
      if (step.action === 'restore') renameSync(step.backup, step.source);
    } catch (error) {
      throw new Error(
        `還原 ${step.source} 失敗：${error.message}\n備份完整保留在 ${backupRoot}，手動把 ${step.backup ?? '（原本不存在）'} 搬回 ${step.source} 即可。`,
      );
    }
  }

  rmSync(manifestPathIn(backupRoot), { force: true });
  rmSync(backupRoot, { recursive: true, force: true });
  rmSync(workspace, { recursive: true, force: true });
  console.log('✓ 已還原原本的 desktop 狀態，示範 workspace 已清除。');
}

function printHandoff(workspace) {
  console.log('');
  console.log('─'.repeat(72));
  console.log('狀態已備份，示範 workspace 已就緒：');
  console.log(`  ${workspace}`);
  console.log('');
  console.log('接著請你手動完成：');
  console.log('  1. 開啟 Speclink desktop（此時它是全新狀態，沒有任何分頁與連線）');
  console.log('  2. 把上面這個路徑加入為專案');
  console.log('  3. 每種介面語言各拍一輪（在設定切換語言），只擷取 app 視窗：');
  for (const locale of SHOT_LOCALES) {
    console.log(`     ${locale} → ${SHOT_DIR}/${locale}/`);
  }
  for (const shot of SHOT_LIST.filter((s) => s.file.startsWith('desktop-'))) {
    console.log(`       ${shot.file} — ${shot.what}`);
  }
  console.log('     系統匣面板從選單列的 Speclink 圖示打開；它不在 layer 0，取視窗 ID 時別只找 layer 0');
  console.log('     （server 四張另外用一次性的 server 擷取，資料目錄放在暫存區，不碰 .dev/）');
  console.log('     （claude-code 三張不需要 desktop：在 Terminal 新視窗對示範 workspace 開 Claude Code，');
  console.log('       用 --settings 只開 speclink-skills、清空 statusLine；只開面板、點分頁、打 #，');
  console.log('       不按 Enter 送出提示。畫面會顯示專案路徑，示範 workspace 要建在 /Users/Shared/acme-web）');
  console.log('  4. 拍完先完全結束 desktop app，再回到這裡按 Enter 還原');
  console.log('');
  console.log('中途 Ctrl+C 也會還原；若腳本整個當掉，改跑 --restore。');
  console.log('─'.repeat(72));
  console.log('');
}

async function waitForEnter() {
  const rl = readline.createInterface({ input: process.stdin, output: process.stdout });
  try {
    await new Promise((resolve) => rl.question('拍完並關閉 app 後按 Enter 還原…', resolve));
  } finally {
    rl.close();
  }
}

async function main(argv) {
  const paths = pathsFor({ home: os.homedir(), tmpdir: os.tmpdir() });

  if (argv.includes('--restore')) {
    restoreAll(paths);
    return;
  }

  if (argv.includes('--dry-run')) {
    const stateDirs = stateDirsFor({ home: os.homedir(), platform: process.platform });
    const plan = backupPlanFor({ stateDirs, backupRoot: paths.backupRoot, exists: existsSync });
    console.log(dryRunReport({ plan, workspace: paths.workspace }).join('\n'));
    return;
  }

  if (!argv.includes('--setup')) {
    throw new Error('用法：node scripts/docs/docs-screenshots.mjs [--setup | --restore | --dry-run]');
  }

  prepareBackup({
    platform: process.platform,
    home: os.homedir(),
    backupRoot: paths.backupRoot,
    isRunning: detectAppRunning(),
    ops: realOps,
  });

  // 備份已經落地：從這一刻起，任何離開路徑都必須還原。
  let restored = false;
  const restoreOnce = () => {
    if (restored) return;
    restored = true;
    try {
      restoreAll(paths);
    } catch (error) {
      console.error(`docs-screenshots: ${error.message}`);
      process.exitCode = 1;
    }
  };
  for (const signal of ['SIGINT', 'SIGTERM']) {
    process.on(signal, () => {
      console.log(`\n收到 ${signal}，還原中…`);
      restoreOnce();
      process.exit(1);
    });
  }

  try {
    createDemoWorkspace(paths.workspace);
    printHandoff(paths.workspace);
    await waitForEnter();
  } finally {
    restoreOnce();
  }
}

// node --test 匯入本模組時只取函式，不執行任何搬移。
if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  main(process.argv.slice(2)).catch((error) => {
    console.error(`docs-screenshots: ${error.message}`);
    process.exit(1);
  });
}

export { ROOT };
