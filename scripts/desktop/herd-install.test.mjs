// Speclink Herd 的本機建置安裝（herd-app spec「本機建置安裝」）：建置與系統指令都換成假的，
// 只驗順序與該停下來的時機。實際建置與安裝為手動驗證。
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { installHerd } from './herd-install.mjs';

/// 跑一次，回傳做了哪些事、印了什麼，以及失敗的原因。
function attempt(argv, { platform = 'darwin', running = [], lookup = () => '' } = {}) {
  const did = [];
  const printed = [];
  let error = null;
  const checks = [...running];
  try {
    installHerd(argv, {
      platform,
      env: {},
      run: (command, args, options) => did.push({ line: [command, ...args].join(' '), env: options?.env }),
      lookup,
      isRunning: () => checks.shift() ?? false,
      replaceApp: (from, to) => did.push({ line: `replace ${to}`, from }),
      log: (line) => printed.push(line),
    });
  } catch (reason) {
    error = reason.message;
  }
  return { lines: did.map((step) => step.line), did, printed: printed.join('\n'), error };
}

test('macOS 以外帶 --install：建置之前就失敗，點名平台', () => {
  for (const platform of ['linux', 'win32']) {
    const { lines, error } = attempt(['--install'], { platform });
    assert.deepEqual(lines, []);
    assert.match(error, /只支援 macOS/);
    assert.match(error, new RegExp(platform));
  }
});

test('不認得的參數直接失敗，不當成只建置', () => {
  const { lines, error } = attempt(['--instal']);
  assert.deepEqual(lines, []);
  assert.match(error, /--instal/);
});

test('沒有旗標時只建置，印出成品的位置', () => {
  const { lines, printed, error } = attempt([]);
  assert.equal(error, null);
  assert.deepEqual(lines, [
    'npm run build -w apps/herd',
    'npm run -w apps/herd tauri -- build --bundles app',
  ]);
  assert.match(printed, /target[/\\]release[/\\]bundle[/\\]macos[/\\]Speclink Herd\.app/);
});

test('macOS 以外只建執行檔', () => {
  const linux = attempt([], { platform: 'linux' });
  assert.equal(linux.lines.at(-1), 'npm run -w apps/herd tauri -- build --no-bundle');
  assert.match(linux.printed, /target[/\\]release[/\\]speclink-herd$/m);
  assert.match(attempt([], { platform: 'win32' }).printed, /speclink-herd\.exe$/m);
});

test('--install 在建置之後換掉 /Applications 裡的 app', () => {
  const { lines, did, error } = attempt(['--install']);
  assert.equal(error, null);
  assert.equal(lines.at(-1), 'replace /Applications/Speclink Herd.app');
  assert.match(did.at(-1).from, /Speclink Herd\.app$/);
  assert.equal(lines.length, 3);
});

test('app 執行中：不建置、不覆蓋，請使用者先結束', () => {
  const { lines, error } = attempt(['--install'], { running: [true] });
  assert.deepEqual(lines, []);
  assert.match(error, /Speclink Herd 正在執行/);
  assert.match(error, /先結束/);
});

test('建置期間才打開 app：一樣不覆蓋', () => {
  const { lines, error } = attempt(['--install'], { running: [false, true] });
  assert.ok(!lines.some((line) => line.startsWith('replace')));
  assert.match(error, /先結束/);
});

test('只建置時不管 app 有沒有在執行', () => {
  assert.equal(attempt([], { running: [true] }).error, null);
});

test('有簽章身分時交給 tauri；沒有時改用 ad-hoc 並說明', () => {
  const identity = 'Developer ID Application: Acme (ABCDE12345)';
  const signed = attempt([], { lookup: () => `1) 0123 "${identity}"` });
  assert.equal(signed.did.at(-1).env.APPLE_SIGNING_IDENTITY, identity);
  assert.doesNotMatch(signed.printed, /ad-hoc/);

  const adHoc = attempt([]);
  assert.equal(adHoc.did.at(-1).env.APPLE_SIGNING_IDENTITY, '-');
  assert.match(adHoc.printed, /ad-hoc/);
  assert.equal(adHoc.error, null);
});

test('查不到鑰匙圈時照樣建置，並說出原因', () => {
  const { printed, error } = attempt([], {
    lookup: () => {
      throw new Error('security 以非零結束（1）');
    },
  });
  assert.equal(error, null);
  assert.match(printed, /ad-hoc.*security 以非零結束（1）/);
});
