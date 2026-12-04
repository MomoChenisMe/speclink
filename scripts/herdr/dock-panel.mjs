#!/usr/bin/env node
// 複製 Herdr 的 main 版面成 speclink 版面，在最右邊加一欄常駐的 Speclink 面板，終端機的 Cmd+點也交一部分給它。
// 也複製左邊的側欄（sheet-side），接上工作區的階段徽章和 Agents 清單的 Speclink 資訊，因為內建的沒有擴充點；
// 複製 files、changes 讓檔案名稱和差異內容不會被 i18n.js 翻掉。介面文字的翻譯不用改程式行，見 i18n.js 的 translateHerdr。
// 內建版面不能停靠，複製版又不會跟著 Herdr 更新，所以 Herdr 更新後要重跑這支。
// 舊的版面會留在 layouts/speclink.json.old-<時間>，和 Herdr 的 layout.reset 同樣做法；
// 舊的 mod 複製版直接刪掉，那些資料夾沒有使用者的資料。
//
// 用法：node scripts/herdr/dock-panel.mjs（Herdr 0.1.19 以上，要開著）
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const NAME = 'speclink';
// 寬度和 main 內建的 Files／Changes 那一欄相同。
const PANEL = {
  id: 'speclink',
  type: 'block',
  size: { px: 368 },
  min: 280,
  max: 900,
  // 標頭可以拖動視窗，和分頁列一樣；面板內容與按鈕會擋下按壓。
  window_drag: true,
  content: { mod: 'speclink' },
};

// 不畫東西的浮動區塊，負責讓那一欄每個 space 各自記住開關（見 column-sync.js）。
const COLUMN_SYNC = { id: 'speclink-column-sync', content: { mod: 'speclink', props: { view: 'column-sync' } } };

// 側欄要改的地方，依檔案分。Herdr 改了這幾行就停下來，不要裝出半套。
const SIDE_EDITS = {
  // 跟隨系統語系：側欄最早載入，由它裝上翻譯。
  'main.js': [
    ['import { SpaceList } from "./spaces.js";', 'import { SpaceList } from "./spaces.js";\nimport { InputState as LangInput } from "gpui-base";\nimport { exec } from "herdr";\nimport { watchLang } from "./i18n.js";'],
    ['  init(_props, cx) {', '  init(_props, cx) {\n    watchLang(exec, cx, { div, InputState: LangInput });'],
  ],
  // 工作區清單：專案那一列的 git 資訊後面接階段徽章。
  'spaces.js': [
    ['import { v_flex, h_flex } from "gpui-base";', 'import { v_flex, h_flex } from "gpui-base";\nimport { rowEnd, watchStages } from "./stage-badge.js";'],
    ['    this.git = {}; // location key', '    if (persist) watchStages(this, cx);\n    this.git = {}; // location key'],
    ['.child(g ? this.gitTail(g, tree, w.name, t) : div().flex_1())', '.child(g ? this.gitTail(g, tree, w.name, t) : div().flex_1())\n          .children(rowEnd(g, tree, t))'],
  ],
  'agents.js': [
    ['import { h_flex } from "gpui-base";', 'import { h_flex } from "gpui-base";\nimport { setShared } from "herdr";\nimport { groupedOrder, statusCounts, statusSections } from "./model.js";\nimport { changeOf, planMark, watchPlans } from "./speclink-rows.js";'],
    // 預設依 space 分組。時鐘選單還能切回 Priority；選單讀同一個值，所以寫進去而不是改預設。
    [
      '    if (persist) cx.timer.every(30000, cx => {',
      '    if (persist) watchPlans(cx);\n    if (persist && shared("agents.sort") == null) setShared("agents.sort", "grouped");\n    if (persist) cx.timer.every(30000, cx => {',
    ],
    // 有自己分頁的 agent 本來就有一列，不再接在開它的 agent 底下（派工開的分頁都是子 agent）。
    ['      if (!k.parent || k.state !== "live") continue;', '      if (!k.parent || k.state !== "live" || listed.has(k.address)) continue;'],
    // 依 space 分組時照 Spaces 清單的順序，等你回答的不分 space 放最前面。
    [
      '    const pinned = top.filter(item => item.agent.pinned);',
      '    if (!byPriority) top.splice(0, top.length, ...groupedOrder(top, spaces(), (i) => urgency(i.state ?? "idle"), (i) => this.changed[i.agent.address].at, (i) => i.agent));\n    const pinned = top.filter(item => item.agent.pinned);',
    ],
    // 沒取過名的分頁，列上寫在做的變更。
    [
      '    const titles = labelsFor(ordered.map(({ agent }) => agent));',
      '    const titles = labelsFor(ordered.map(({ agent }) => agent));\n    const named = new Set(spaces().flatMap((s) => s.tabs).filter((tab) => tab.named).map((tab) => tab.id));\n    for (const { agent } of ordered) {\n      const change = named.has(agent.tab) ? null : changeOf(agent)?.name;\n      if (change) titles.set(agent.address, { ...titles.get(agent.address), label: change, detail: change });\n    }',
    ],
    [
      '      const id = byPriority ? `status-${section}` : `space-${agent.space}`;\n      if (groups.at(-1)?.id === id) groups.at(-1).members.push(item);\n      else groups.push({ id, label: byPriority ? sections[section] : agent.space_name, members: [item], state: byPriority ? section : null });',
      '      const bySection = byPriority || section === "blocked";\n      const id = bySection ? `status-${section}` : `space-${agent.space}`;\n      if (groups.at(-1)?.id === id) groups.at(-1).members.push(item);\n      else groups.push({ id, label: bySection ? sections[section] : agent.space_name, members: [item], state: bySection ? section : null });',
    ],
    // Needs you 那一組沒有 space 標題，所以列上要寫 space。
    ['    const full = byPriority || a.pinned;', '    const full = byPriority || a.pinned || a.status === "blocked";'],
    ['      .child(mark(t, a.status, byPriority && !a.pinned));', '      .child(mark(t, a.status, full && !a.pinned));'],
    // 列尾的階段顏色和任務進度。側欄窄，有進度的列不放時間，名字才看得出是哪個變更。
    [
      '      .when(Boolean(machine), el => el.child(div().text_size(10).text_color(t.dim).child(machine)))',
      '      .when(Boolean(machine), el => el.child(div().text_size(10).text_color(t.dim).child(machine)))\n      .children(planMark(a, t))',
    ],
    ['      .when(this.hovered !== a.address, el =>', '      .when(this.hovered !== a.address && !changeOf(a), el =>'],
    // space 的標題要比裡面的狀態小標題明顯。收起時右邊寫各狀態的數量，其他組照內建寫總數。
    ['.text_color(idle ? t.muted : t[state] ?? t.dim)', '.text_color(idle ? t.muted : t[state] ?? (id.startsWith("space-") ? t.foreground : t.dim))'],
    ['.when(byPriority || !open, el => el.child(div().text_color(t.dim).child(String(members.length))))', '.when(!id.startsWith("space-"), el => el.child(div().text_color(t.dim).child(String(members.length))))'],
    [
      '.when(!open && !byPriority && top && top !== "idle", el => el.child(mark(t, top, true)))',
      '.when(!open && id.startsWith("space-"), el => el.children(statusCounts(members.map(({ agent }) => agent)).map(([status, n]) =>\n          h_flex().gap(3).items_center().text_color(t.dim).child(mark(t, status, true)).child(String(n)))))',
    ],
    // space 那一組裡再依狀態分段。
    [
      '      return [header, ...(open ? members.flatMap(({ agent: a }) => {',
      '      const entries = !id.startsWith("space-") ? members\n        : statusSections(members, (i) => urgency(i.state ?? "idle")).flatMap((s) => [{ rank: s.rank }, ...s.members]);\n      return [header, ...(open ? entries.flatMap(({ agent: a, rank: r }) => {\n        if (!a) {\n          const status = Object.keys(rank).find((k) => rank[k] === r);\n          return [h_flex().id(`${id}-${status}`).pl(16).h(22).flex_none().items_center().text_size(10.5).font_medium()\n            .text_color(status === "idle" ? t.muted : t[status] ?? t.dim).child(sections[status])];\n        }',
    ],
  ],
};

// i18n.js 會翻畫面上所有符合對照表的字串，但資料夾可能剛好叫 Settings，差異的某一行也可能剛好是 Commit。
// 字尾加上看不見的 U+2060，對照表就查不到。
const FILES_EDITS = [['.truncate().child(entry.name))', '.truncate().child(`${entry.name}⁠`))']];
const CHANGES_EDITS = [
  ['.max_w(260).min_w(0).truncate().child(name)))', '.max_w(260).min_w(0).truncate().child(`${name}⁠`)))'],
  ['.child(div().flex_1().min_w(0).truncate().child(text));', '.child(div().flex_1().min_w(0).truncate().child(`${text}⁠`));'],
];

const integration = (file) => fileURLToPath(new URL(`../../integrations/herdr/${file}`, import.meta.url));
// 版面裡的區塊換成哪個複製版。files 是複製版裡的檔名對應 repo 裡的檔案。
const UNPROTECTED = '名稱剛好和介面文字相同時會被翻。';
const CLONES = [
  {
    mod: 'sheet-side',
    blocks: ['spaces', 'agents'],
    as: 'speclink-side',
    edits: SIDE_EDITS,
    files: {
      'i18n.js': 'mods/speclink/i18n.js',
      'stage-badge.js': 'spaces-badge/stage-badge.js',
      'speclink-rows.js': 'agents-list/speclink-rows.js',
      'model.js': 'mods/speclink/model.js',
      'shared.js': 'mods/speclink/shared.js',
    },
  },
  // 這幾個 Herdr 改了就用內建的，不擋停靠。optional 寫的是改用內建後會怎樣。
  { mod: 'files', blocks: ['files'], as: 'speclink-files', edits: { 'main.js': FILES_EDITS }, files: {}, optional: UNPROTECTED },
  { mod: 'changes', blocks: ['changes'], as: 'speclink-changes', edits: { 'main.js': CHANGES_EDITS }, files: {}, optional: UNPROTECTED },
];
// 之前版本的複製版：頁籤列（0.1.16 起用內建的）、舊外觀的工作區清單和 Agents 清單（0.1.19 起換成側欄）。
const RETIRED = ['speclink-tabs', 'speclink-spaces', 'speclink-agents'];

const home = process.env.HERDR_APP_HOME ?? path.join(homedir(), '.config/herdr-app');
const file = path.join(home, 'layouts', `${NAME}.json`);
const herdr = (command, args) => execFileSync('herdr-app', ['do', command, JSON.stringify(args)], { stdio: 'pipe' });

// 先改好再動任何東西：找不到要改的行時，現在的版面還完好。
for (const clone of CLONES) {
  clone.sources = {};
  for (const [name, edits] of Object.entries(clone.edits)) {
    let source = readFileSync(path.join(home, 'mods', clone.mod, name), 'utf8');
    for (const [from, to] of edits) {
      if (source.split(from).length !== 2) {
        if (!clone.optional) throw new Error(`Herdr 的 ${clone.mod}/${name} 改了，找不到這一行，這支腳本要跟著改：${from}`);
        console.warn(`Herdr 的 ${clone.mod} mod 改了，改用內建的。${clone.optional}找不到：${from}`);
        clone.skip = true;
        break;
      }
      source = source.replace(from, () => to);
    }
    clone.sources[name] = source;
  }
}
const clones = CLONES.filter((clone) => !clone.skip);

// 版面裡指定 id 的區塊。
function findBlock(node, id) {
  if (node.id === id) return node;
  for (const child of node.children ?? []) {
    const found = findBlock(child, id);
    if (found) return found;
  }
  return null;
}

// 把複製版和面板接進版面。對不上就丟錯：先拿 main 版面試一次，確定接得上才動使用者的版面。
function dock(layout) {
  if (layout.type !== 'row') {
    throw new Error(`main 版面的最外層不再是 row（現在是 ${layout.type}），這支腳本要跟著改`);
  }
  for (const clone of clones) {
    for (const id of clone.blocks) {
      const block = findBlock(layout, id);
      if (block?.content?.mod !== clone.mod) {
        throw new Error(`main 版面找不到用 ${clone.mod} 的 ${id} 區塊，這支腳本要跟著改`);
      }
      block.content.mod = clone.as;
    }
  }
  layout.children.push(PANEL);
  layout.floating = [...(layout.floating ?? []), COLUMN_SYNC];
  // 終端機裡 Cmd+點變更或討論底下的路徑，交給面板的 link.js 用桌面 app 開。
  layout.link_handlers = [...(layout.link_handlers ?? []), PANEL.content.mod];
  return layout;
}
dock(JSON.parse(readFileSync(path.join(home, 'layouts', 'main.json'), 'utf8')));

if (existsSync(file)) {
  // 先切回 main，才不會把顯示中的版面抽走。
  herdr('layout.switch', { name: 'main' });
  renameSync(file, `${file}.old-${Date.now()}`);
}
for (const name of RETIRED) rmSync(path.join(home, 'mods', name), { recursive: true, force: true });

for (const clone of clones) {
  const dir = path.join(home, 'mods', clone.as);
  rmSync(dir, { recursive: true, force: true });
  herdr('mod.clone', { name: clone.mod, as: clone.as });
  for (const [name, source] of Object.entries(clone.sources)) writeFileSync(path.join(dir, name), source);
  for (const [name, from] of Object.entries(clone.files)) copyFileSync(integration(from), path.join(dir, name));
}

herdr('layout.clone', { name: 'main', as: NAME });
writeFileSync(file, `${JSON.stringify(dock(JSON.parse(readFileSync(file, 'utf8'))), null, 2)}\n`);
console.log(`已停靠：${file}`);
