#!/usr/bin/env node
// 把兩個技能複製到 Claude Code 的個人技能資料夾，新開的 Claude Code 就會用 hc 開別的 agent 做 speclink 的工作。
// Claude Code 本身不認得 hc。
// - herdr-speclink：開分頁派工，貼上面板認得的標籤；接下來由使用者自己看每個分頁。
// - herdr-speclink-lead：由一個 Claude Code 統籌，把一批變更做到封存並提交，用 /goal 開始。
// 再跑一次就是更新。移除：刪掉印出來的那兩個資料夾。
//
// 用法：node scripts/herdr/install-skill.mjs
import { cpSync, lstatSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { homedir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { isDeepStrictEqual } from 'node:util';

const NAMES = ['herdr-speclink', 'herdr-speclink-lead'];
// Claude Code 的設定資料夾可以用 CLAUDE_CONFIG_DIR 換位置。空字串當成沒有設，不然會刪到目前資料夾裡的東西。
const claude = path.resolve(process.env.CLAUDE_CONFIG_DIR || path.join(homedir(), '.claude'));

/** 資料夾裡每個檔案的相對路徑與內容。 */
const filesIn = (dir) =>
  readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((entry) => !entry.isDirectory())
    .map((entry) => path.join(entry.parentPath, entry.name))
    .sort()
    .map((file) => [path.relative(dir, file), readFileSync(file)]);

/** 裝在 `to` 的內容和 `files` 相同。讀不出來（例如 `to` 是檔案，或裡面有失效的連結）就是不同。 */
const isCurrent = (to, files) => {
  try {
    return isDeepStrictEqual(filesIn(to), files);
  } catch {
    return false;
  }
};

let changed = false;
for (const name of NAMES) {
  const from = fileURLToPath(new URL(`../../integrations/herdr/skills/${name}/`, import.meta.url));
  const to = path.join(claude, 'skills', name);
  const installed = lstatSync(to, { throwIfNoEntry: false });
  if (isCurrent(to, filesIn(from))) {
    console.log(`已是最新：${to}`);
    continue;
  }
  rmSync(to, { recursive: true, force: true });
  cpSync(from, to, { recursive: true });
  console.log(`${installed ? '已更新' : '已安裝'}：${to}`);
  changed = true;
}
if (changed) console.log('新開的 Claude Code session 會載入它。');
