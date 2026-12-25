// Speclink Server 交付 gate 的靜態契約測試（delivery-baseline／server-release spec，
// design D5／D7）。以解析檔案內容驗證 root `test:all`、主 CI、release workflow、
// Dockerfile、.dockerignore 與部署文件的關鍵屬性；不執行任何 build。
//
// RED 先行：對現況這些斷言應失敗，改好設定後才轉綠。所有斷言只做靜態解析，
// 讓 gate 的結構性保證（順序、fail-fast、無 Node runtime、內嵌來源）可回歸。
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');

function read(relativePath) {
  return readFileSync(path.join(root, relativePath), 'utf8');
}

/// 回傳 needle 在 haystack 的起始索引，找不到時以帶標籤的訊息 fail——把「缺片段」
/// 與「順序錯」兩種失敗分開，避免 indexOf 回 -1 讓順序斷言假性通過。
function requireIndex(haystack, needle, label) {
  const i = haystack.indexOf(needle);
  assert.notEqual(i, -1, `${label}: 找不到片段 ${JSON.stringify(needle)}`);
  return i;
}

// --- root test:all（delivery-baseline「root 單一指令完整驗證」） ---

test('test:all 依序納入六個測試面，且 apps/server-web build 排在 cargo test --workspace 之前', () => {
  const pkg = JSON.parse(read('package.json'));
  const script = pkg.scripts?.['test:all'];
  assert.ok(script, 'package.json 缺少 test:all script');

  // 六個測試面都在鏈上。
  assert.match(script, /npm test -w packages\/ui/, 'test:all 缺少 packages/ui 測試面');
  assert.match(script, /npm test -w apps\/desktop/, 'test:all 缺少 apps/desktop 測試面');
  assert.match(script, /npm test -w apps\/herd/, 'test:all 缺少 apps/herd 測試面');
  assert.match(script, /npm test -w apps\/server-web/, 'test:all 缺少 apps/server-web 測試面');
  assert.match(script, /cargo test --workspace/, 'test:all 缺少 Rust workspace 測試面');
  assert.match(script, /speclink-node/, 'test:all 缺少 crates/adapters/speclink-node 測試面');

  // server-web production build 存在，且排在 cargo test --workspace 之前——
  // Rust 的 embedded asset／route 測試才驗到當次 source 產出的 index 與 manifest。
  const webBuild = requireIndex(script, 'npm run build -w apps/server-web', 'test:all');
  const cargoTest = requireIndex(script, 'cargo test --workspace', 'test:all');
  assert.ok(
    webBuild < cargoTest,
    `test:all：apps/server-web build 必須排在 cargo test --workspace 之前\n${script}`,
  );
});

test('test:all 全程以 && 串接，任一面失敗即以非零 exit 中止', () => {
  const pkg = JSON.parse(read('package.json'));
  const script = pkg.scripts['test:all'];

  assert.match(script, /&&/, 'test:all 應以 && 串接');
  assert.doesNotMatch(script, /;/, 'test:all 不得用 ; 串接，否則前段失敗仍續跑');
  // 新增的 server-web 測試面前後都掛 &&，確保它也在 fail-fast 鏈上。
  assert.match(
    script,
    /&&\s*npm test -w apps\/server-web\s*&&/,
    'apps/server-web 測試面必須夾在 && 之間',
  );
});

// --- 開發建置（delivery-baseline「開發建置不保留除錯中間檔」） ---

const DEV_DEBUG_WHY =
  'Cargo.toml 的 dev profile 必須關閉除錯資訊（[profile.dev] debug = false）：' +
  'macOS 預設把除錯資訊留在 .o 中間檔、重新編譯不刪舊檔，會在 target/debug/deps 累積到數百萬個，拖慢每次 rustc 啟動';

/// 檢查 Cargo.toml 內容的 dev profile 是否關閉除錯資訊；通過回 null，否則回失敗訊息。
/// 逐行找出 `[profile.dev]` 標頭到下一個 `[` 標頭之間的區段，只看 debug 鍵——
/// 不引入 TOML 解析套件，scripts 測試面維持零外部依賴。
function devProfileDebugIssue(toml) {
  let inDev = false;
  let seen = false;
  let value;
  for (const raw of toml.split(/\r?\n/)) {
    const line = raw.replace(/#.*/, '').trim();
    if (line.startsWith('[')) {
      inDev = line === '[profile.dev]';
      seen ||= inDev;
    } else if (inDev) {
      value = line.match(/^debug\s*=\s*(.+)$/)?.[1] ?? value;
    }
  }
  if (!seen) return `缺少 [profile.dev] 區段。${DEV_DEBUG_WHY}`;
  if (value !== 'false' && value !== '0') {
    return `[profile.dev] 的 debug 是 ${value ?? '（未設定）'}。${DEV_DEBUG_WHY}`;
  }
  return null;
}

test('dev profile 關閉除錯資訊（debug = false），避免 .o 在 target/debug/deps 累積', () => {
  // 判定對照 spec 範例表：只有 false 與 0 算關閉。
  const examples = [
    ['[profile.dev]\ndebug = false\n', true],
    ['[profile.dev]\ndebug = 0\n', true],
    ['[profile.dev]\ndebug = "line-tables-only"\n', false],
    ['[profile.dev]\ndebug = true\n', false],
    ['[profile.dev]\nopt-level = 0\n', false],
    ['[workspace]\nresolver = "2"\n', false],
  ];
  for (const [toml, passes] of examples) {
    assert.equal(devProfileDebugIssue(toml) === null, passes, `範例判定錯誤：\n${toml}`);
  }

  const issue = devProfileDebugIssue(read('Cargo.toml'));
  assert.equal(issue, null, issue ?? undefined);
});

// --- 主 CI（delivery-baseline「CI 執行完整測試」） ---

test('ci.yml 三平台跑四個 React workspace 測試、server-web build 先於 cargo test，且測試步驟不允許失敗', () => {
  const ci = read('.github/workflows/ci.yml');

  for (const os of ['ubuntu-latest', 'macos-latest', 'windows-latest']) {
    assert.ok(ci.includes(os), `ci.yml 缺少作業系統 ${os}`);
  }

  assert.match(ci, /npm test -w packages\/ui/, 'ci.yml 缺少 packages/ui 測試步驟');
  assert.match(ci, /npm test -w apps\/desktop/, 'ci.yml 缺少 apps/desktop 測試步驟');
  assert.match(ci, /npm test -w apps\/herd/, 'ci.yml 缺少 apps/herd 測試步驟');
  assert.match(ci, /npm test -w apps\/server-web/, 'ci.yml 缺少 apps/server-web 測試步驟');

  // server-web production build 排在 cargo test --workspace 之前。
  const webBuild = requireIndex(ci, 'npm run build -w apps/server-web', 'ci.yml');
  const cargoTest = requireIndex(ci, 'cargo test --workspace', 'ci.yml');
  assert.ok(webBuild < cargoTest, 'ci.yml：server-web build 必須排在 cargo test --workspace 之前');

  // 測試與 build 步驟不得標記為允許失敗。
  assert.doesNotMatch(
    ci,
    /continue-on-error:\s*true/,
    'ci.yml 測試／build 步驟不得設 continue-on-error: true',
  );
});

// --- release.yml 桌面 bundle 目標（desktop-release「更新描述檔隨 release 發布」） ---

test('release.yml 每個桌面平台都建置至少一個 updater-enabled bundle 目標', () => {
  const release = read('.github/workflows/release.yml');

  // Tauri 只為 app／appimage／msi／nsis 這幾個目標產出更新包；dmg 與 deb 不在其中。
  // macOS 若只建 dmg，bundler 會印警告並且不產出 Speclink.app.tar.gz——收集步驟的
  // cp 隨即找不到檔案，desktop job 紅燈，Release 全有全無的閘門讓整次發版落空。
  const UPDATER_ENABLED = ['app', 'appimage', 'msi', 'nsis'];

  const declared = [...release.matchAll(/^\s*bundles:\s*(\S+)\s*$/gm)].map((m) => m[1]);
  assert.ok(declared.length > 0, 'release.yml：找不到任何 bundles 宣告');

  for (const entry of declared) {
    const targets = entry.split(',');
    assert.ok(
      targets.some((t) => UPDATER_ENABLED.includes(t)),
      `release.yml：bundles「${entry}」不含任何 updater-enabled 目標（${UPDATER_ENABLED.join('／')}），` +
        '該平台不會產出更新包，收集步驟會找不到檔案',
    );
  }
});

test('release.yml 的 Linux 桌面建置安裝 AppImage 打包所需的 xdg-utils 與 FUSE', () => {
  const release = read('.github/workflows/release.yml');

  // AppImage 的 bundler 會呼叫 xdg-open；ubuntu-24.04-arm 映像未內建 xdg-utils
  // （22.04 有），只裝 FUSE 會讓 arm64 的桌面 job 在打包最後一步才炸。
  assert.match(release, /xdg-utils/, 'release.yml：Linux 依賴缺 xdg-utils（AppImage 需要 xdg-open）');
  assert.match(release, /libfuse2/, 'release.yml：Linux 依賴缺 FUSE（AppImage 打包需要）');
});

test('ci.yml 跑 scripts 測試面，且以 bash 展開 glob 以相容 CI 釘選的 Node 版本', () => {
  const ci = read('.github/workflows/ci.yml');

  const step = requireIndex(ci, 'node --test scripts/*.test.mjs scripts/*/*.test.mjs', 'ci.yml');

  // Node 20 的 --test 不自行展開 glob（該能力 Node 21 才有），Windows runner 的
  // 預設 shell 也不展開——兩者相加會讓步驟以「找不到檔案」失敗而非跑測試。
  // 指定 shell: bash 讓 glob 在傳給 node 之前就被展開，三平台與釘選版本都成立。
  const shellDecl = ci.lastIndexOf('shell: bash', step);
  assert.notEqual(shellDecl, -1, 'ci.yml：scripts 測試步驟必須指定 shell: bash');
  assert.ok(
    ci.slice(shellDecl, step).split('\n').length <= 3,
    'ci.yml：shell: bash 必須屬於 scripts 測試步驟本身，而非更上面的其他步驟',
  );
});

/// 把 ci.yml 依頂層 job 切段（`jobs:` 底下的兩空格 key）。前置產物的順序必須逐
/// job 檢查——用全檔 indexOf 會讓 A job 的建置步驟冒充 B job 的前置，斷言看起來
/// 通過、CI 上該 job 仍因缺產物而編不動。
function ciJobs() {
  const ci = read('.github/workflows/ci.yml');
  const body = ci.slice(requireIndex(ci, '\njobs:', 'ci.yml'));
  const jobs = new Map();
  let current = null;
  for (const line of body.split('\n')) {
    const header = line.match(/^ {2}([\w-]+):\s*$/);
    if (header) {
      current = header[1];
      jobs.set(current, []);
    } else if (current) {
      jobs.get(current).push(line);
    }
  }
  return [...jobs].map(([name, lines]) => [name, lines.join('\n')]);
}

/// job 內每個會編到該 crate 的 cargo 指令之前，都必須先備好指定產物。
function assertStagedBeforeCargo(job, body, prerequisite, cargoPatterns, artifact) {
  for (const pattern of cargoPatterns) {
    const hit = body.match(pattern);
    if (!hit) continue;
    const stagedAt = body.indexOf(prerequisite);
    assert.notEqual(
      stagedAt,
      -1,
      `ci.yml job ${job}：「${hit[0]}」會編到需要${artifact}的 crate，但 job 內沒有 ${prerequisite}`,
    );
    assert.ok(
      stagedAt < body.indexOf(hit[0]),
      `ci.yml job ${job}：${prerequisite} 必須排在「${hit[0]}」之前`,
    );
  }
}

// speclink-desktop 的 build script 於編譯期檢查 tauri.conf.json 的 externalBin
// 是否存在，而 binaries/ 是 gitignored——CI 沒佈就不是測試紅字，是 build script
// 直接讓整個 job 掛掉。
const COMPILES_DESKTOP = [/cargo test --workspace/, /cargo test\b[^\n]*-p speclink-desktop/];

// speclink-server 的 lib 以 RustEmbed 內嵌 apps/server-web/dist（同樣 gitignored），
// 缺資料夾則 derive 於編譯期失敗。desktop 的 dev-dependencies 帶 speclink-server，
// 所以編 desktop 的 job 也吃這份前置。
const COMPILES_SERVER = [...COMPILES_DESKTOP, /cargo test\b[^\n]*-p speclink-server/];

test('ci.yml：凡編譯 speclink-desktop 的 job，都在 cargo 之前佈好 CLI sidecar', () => {
  for (const [job, body] of ciJobs()) {
    assertStagedBeforeCargo(
      job,
      body,
      'node scripts/desktop/desktop-sidecar.mjs',
      COMPILES_DESKTOP,
      ' CLI sidecar',
    );
  }
});

test('ci.yml：凡編譯 speclink-server 的 job，都在 cargo 之前建好 server-web dist', () => {
  for (const [job, body] of ciJobs()) {
    assertStagedBeforeCargo(
      job,
      body,
      'npm run build -w apps/server-web',
      COMPILES_SERVER,
      ' server-web dist',
    );
  }
});

// speclink-herd 的 tauri::generate_context! 於編譯期內嵌 apps/herd/dist（gitignored）。
// 只有整個 workspace 一起編的 job 會編到它；phase3-e2e 只編 speclink-desktop，不必建。
const COMPILES_HERD = [/cargo test --workspace/, /cargo test\b[^\n]*-p speclink-herd(?!-core)/];

test('ci.yml：凡編譯 speclink-herd 的 job，都在 cargo 之前建好 apps/herd 的 dist', () => {
  const jobs = new Map(ciJobs());
  for (const [job, body] of jobs) {
    assertStagedBeforeCargo(job, body, 'npm run build -w apps/herd', COMPILES_HERD, ' apps/herd dist');
  }
  assert.ok(!jobs.get('phase3-e2e').includes('apps/herd'), 'phase3-e2e 編不到 speclink-herd，不該多一份前置');
});

test('ci.yml：每個跑 vite build 的 job 都先以 lockfile 安裝依賴', () => {
  for (const [job, body] of ciJobs()) {
    for (const build of [
      'npm run build -w apps/server-web',
      'npm run build -w apps/desktop',
      'npm run build -w apps/herd',
    ]) {
      const buildAt = body.indexOf(build);
      if (buildAt === -1) continue;
      const installAt = body.indexOf('npm ci');
      assert.notEqual(installAt, -1, `ci.yml job ${job}：有 ${build} 卻沒有 npm ci`);
      assert.ok(installAt < buildAt, `ci.yml job ${job}：npm ci 必須排在 ${build} 之前`);
    }
  }
});

// --- Speclink Herd 暫不進發版管線（herd-app「暫不進發版管線」） ---

test('release.yml 不建置也不上傳 apps/herd，它的版本跟著 workspace', () => {
  assert.doesNotMatch(read('.github/workflows/release.yml'), /apps\/herd|speclink-herd/, 'release.yml 不該提到 apps/herd');

  // 不寫 version 時 tauri 取 Cargo.toml 的版本，而 crate 沿用 workspace 版本：發版不必多改一處。
  const conf = JSON.parse(read('apps/herd/src-tauri/tauri.conf.json'));
  assert.ok(!('version' in conf), 'apps/herd/src-tauri/tauri.conf.json 不得寫 version');
  assert.match(read('apps/herd/src-tauri/Cargo.toml'), /^version\.workspace = true$/m, 'speclink-herd 的版本必須沿用 workspace');
});

test('Speclink Herd 與 Speclink Desktop 的識別碼、名稱與開發埠不同，兩個 app 才能同時開著、資料分開存', () => {
  const herd = JSON.parse(read('apps/herd/src-tauri/tauri.conf.json'));
  const desktop = JSON.parse(read('apps/desktop/src-tauri/tauri.conf.json'));
  assert.equal(herd.identifier, 'app.speclink.herd');
  assert.equal(herd.productName, 'Speclink Herd');
  assert.notEqual(herd.identifier, desktop.identifier);
  assert.notEqual(herd.productName, desktop.productName);
  assert.notEqual(herd.build.devUrl, desktop.build.devUrl);
});

test('Speclink Herd 打開時放得下終端機旁邊的右欄，螢幕比較小時不超出畫面', () => {
  const [main] = JSON.parse(read('apps/herd/src-tauri/tauri.conf.json')).app.windows;
  assert.deepEqual([main.width, main.height], [1440, 900]);
  assert.deepEqual([main.minWidth, main.minHeight], [760, 480]);
  assert.equal(main.preventOverflow, true, '沒有 preventOverflow 時，比較小的螢幕會放不下整個視窗');
});

// --- Release（server-release） ---

test('release.yml 每個 server artifact 先建 apps/server-web 再 cargo build，並有無-dist 的 /login＋JSON-404 smoke', () => {
  const release = read('.github/workflows/release.yml');

  // server-web production build 先於 release 的 cargo build。
  const webBuild = requireIndex(release, 'npm run build -w apps/server-web', 'release.yml');
  const cargoBuild = requireIndex(release, 'cargo build --release', 'release.yml');
  assert.ok(
    webBuild < cargoBuild,
    'release.yml：apps/server-web build 必須排在 release 的 cargo build 之前',
  );

  // smoke：無相鄰 dist 啟動 binary，GET /login 載入內嵌 index。
  assert.match(release, /\/login/, 'release.yml 缺少 /login smoke 斷言');

  // 未知 /api 路徑回 JSON 404，不被 SPA fallback 吞成 200。
  assert.match(release, /\/api\/speclink\/v1\/web\//, 'release.yml 缺少未知 /api 路徑的 smoke');
  assert.match(release, /404/, 'release.yml 缺少 JSON-404 斷言');
});

// --- Release assets（desktop-release「Release 產出三平台桌面安裝檔」；設計 D1／D2／D7／D8） ---

test('release.yml 的 build job 不打包 CLI 壓縮檔，cli-<target> artifact 為 raw binary（CLI 通路收斂為 npm）', () => {
  const release = read('.github/workflows/release.yml');
  const build = jobBlock(release, 'build', 'release.yml');

  // 五 target 的 tar.gz／zip 不再上 Release 頁——binary 只給 cli-npm-publish 物化套件。
  assert.ok(!build.includes('- name: Package'), 'release.yml build job：不得再有 Package 步驟');
  assert.ok(!/\b7z\b|tar czf/.test(build), 'release.yml build job：不得再打 zip／tar.gz');

  const upload = requireStep(
    build,
    [/uses: actions\/upload-artifact@v4/, /name:\s*cli-\$\{\{ matrix\.target \}\}/],
    'release.yml build job cli-<target> 上傳',
  );
  assert.match(
    upload,
    /path:\s*target\/\$\{\{ matrix\.target \}\}\/release\/speclink\$\{\{ contains\(matrix\.target, 'windows'\) && '\.exe' \|\| '' \}\}\s*$/m,
    'release.yml build job：cli-<target> artifact 必須是 target/<triple>/release 下的 raw binary（Windows 帶 .exe），與 server-<target> 同形',
  );
});

test('release.yml 的 desktop job：macOS 只出 universal、Linux 只出 AppImage、.sig 只進 updater/', () => {
  const release = read('.github/workflows/release.yml');
  const desktop = jobBlock(release, 'desktop', 'release.yml');

  // macOS universal（設計 D2）：一列 target universal-apple-darwin，兩個 rustup target 都裝。
  assert.match(desktop, /^\s*target:\s*universal-apple-darwin\s*$/m, 'desktop job：缺 universal-apple-darwin 的 matrix 列');
  assert.doesNotMatch(
    desktop,
    /^\s*target:\s*(?:aarch64|x86_64)-apple-darwin\s*$/m,
    'desktop job：不得再有 aarch64／x86_64 兩列 macOS target',
  );
  assert.match(
    desktop,
    /rust_targets:\s*aarch64-apple-darwin,x86_64-apple-darwin/,
    'desktop job：universal 列必須宣告兩個 rustup target',
  );
  assert.match(desktop, /targets:\s*\$\{\{ matrix\.rust_targets \}\}/, 'desktop job：toolchain 步驟必須安裝 matrix.rust_targets');
  assert.match(desktop, /platform:\s*darwin-universal/, 'desktop job：macOS 的更新包目錄必須是 darwin-universal');

  // Linux 只出 AppImage（設計 D7）：deb 退場——不服務無圖形 Linux，且其自動更新現況是壞的。
  const bundles = [...desktop.matchAll(/^\s*bundles:\s*(\S+)\s*$/gm)].map((m) => m[1]);
  assert.ok(bundles.length >= 3, `desktop job：bundles 宣告過少（${bundles.length}）`);
  for (const entry of bundles) {
    assert.ok(!entry.split(',').includes('deb'), `desktop job：bundles「${entry}」不得含 deb`);
  }
  assert.ok(!/\bdeb\b/.test(desktop), 'desktop job：不得再出現 deb（bundles、收集步驟或註解）');

  // .sig 只進 updater/（設計 D1）：installers/ 是 Release 頁的安裝檔集合，簽章內容已內嵌 latest.json。
  const collect = requireStep(desktop, [/name: Collect installers and updater packages/], 'desktop job 收集步驟');
  for (const line of collect.split('\n').filter((l) => /\.sig/.test(l))) {
    assert.ok(!/installers\//.test(line), `desktop job：.sig 不得複製進 installers/：${line.trim()}`);
  }
  assert.match(
    collect,
    /Speclink_\$\{VERSION\}_universal\.app\.tar\.gz/,
    'desktop job：macOS 更新包必須改名為 Speclink_<版本>_universal.app.tar.gz',
  );
});

test('release.yml 的 release job 以 body_path 前置下載指南，changelog 接續其後', () => {
  const release = read('.github/workflows/release.yml');

  // 下載指南由產生器落檔（設計 D7），body_path 指向同一個檔。
  const generate = /node scripts\/release\/release-notes\.mjs --tag [^>\n]+> *(\S+)/.exec(release);
  assert.ok(generate, 'release.yml：缺 release-notes.mjs 產生下載指南的步驟');
  const bodyPath = /body_path:\s*(\S+)/.exec(release);
  assert.ok(bodyPath, 'release.yml：action-gh-release 缺 body_path');
  assert.equal(
    bodyPath[1],
    generate[1],
    'release.yml：body_path 必須指向 release-notes 產生器的輸出檔',
  );
  // 自動 changelog 保留，接續在指南之後。
  assert.match(release, /generate_release_notes:\s*true/, 'release.yml：generate_release_notes 不得移除');
});

/// 呼叫共用 npm 發布 workflow 的 job 應有的形狀：uses 指向 npm-publish.yml、傳入 artifact
/// pattern 與主套件名、把 NPM_TOKEN 以 secrets 傳下去。materialize 有值＝下載的是 raw binary
/// 要先物化再 pack；留空＝下載的已是 tarball（engine），發布端不得重新打包。
function assertNpmPublishCaller(job, label, { artifacts, main, materialize }) {
  assert.match(job, /uses:\s*\.\/\.github\/workflows\/npm-publish\.yml/, `${label} 須重用 npm-publish.yml，不得複製發布迴圈`);
  assert.match(job, new RegExp(`artifacts:\\s*${artifacts.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\s*$`, 'm'), `${label} 須下載 ${artifacts}`);
  assert.match(job, new RegExp(`main-package:\\s*'?${main}'?\\s*$`, 'm'), `${label} 的主套件須為 ${main}`);
  if (materialize) {
    assert.match(job, new RegExp(`materialize:\\s*${materialize.replace(/[.\/]/g, '\\$&')}\\s*$`, 'm'), `${label} 須以 ${materialize} 物化`);
  } else {
    assert.ok(!/materialize:/.test(job), `${label} 的發布單位是上游打包好的 tarball，不得再物化重 pack`);
  }
  assert.match(job, /secrets:\s*\n\s+NPM_TOKEN:\s*\$\{\{ secrets\.NPM_TOKEN \}\}/, `${label} 須把 NPM_TOKEN 傳給共用 workflow`);
}

test('npm-publish.yml（workflow_call）：NPM_TOKEN 閘門、物化＋pack 或沿用 tarball、版號 fail-closed、冪等、子套件先發、等主套件可見、輸出 published', () => {
  const wf = read('.github/workflows/npm-publish.yml');

  // 只能被呼叫，不自行觸發；輸入面就是三個呼叫端的差異。
  assert.match(wf, /^on:\s*\n\s+workflow_call:/m, 'npm-publish.yml 只能以 workflow_call 觸發');
  for (const input of ['artifacts', 'main-package', 'materialize', 'sums-artifact']) {
    assert.match(wf, new RegExp(`\\n\\s+${input}:\\n`), `npm-publish.yml 缺 ${input} 輸入`);
  }
  assert.match(wf, /secrets:\s*\n\s+NPM_TOKEN:/, 'npm-publish.yml 須宣告 NPM_TOKEN secret');
  assert.match(wf, /outputs:\s*\n\s+published:\s*\n[\s\S]{0,200}value:\s*\$\{\{ jobs\.publish\.outputs\.published \}\}/, 'npm-publish.yml 須把 job 的 published 轉成 workflow 輸出');

  const job = jobBlock(wf, 'publish', 'npm-publish.yml');
  assert.match(job, /NPM_TOKEN/, '發布 job 必須以 NPM_TOKEN 為開關');
  assert.match(job, /outputs:\n\s+published:/, '發布 job 必須輸出 published');
  // 輸入不得內插進 run:（tag 名與輸入值都可能含 shell 特殊字元），一律經 env 傳入。
  assert.ok(!/run:[^\n]*\$\{\{\s*inputs\./.test(job), 'npm-publish.yml：inputs 不得內插進 run:，須以 env: 傳入');

  const download = requireStep(job, [/uses: actions\/download-artifact@v4/], 'npm-publish.yml 下載 artifact');
  assert.match(download, /pattern:\s*\$\{\{ inputs\.artifacts \}\}/, '下載面由 artifacts 輸入圈定');

  const pack = requireStep(job, [/name: Materialize and pack/], 'npm-publish.yml 物化與打包步驟');
  assert.match(pack, /if \[ -n "\$MATERIALIZE" \]/, '物化腳本有值才物化＋pack');
  assert.match(pack, /--version "\$VERSION" --binaries input --out npm-out/, '物化腳本以 --version／--binaries／--out 呼叫');
  assert.match(pack, /find input -type f -name '\*\.tgz'/, '無物化腳本時沿用下載到的 tarball，不重新打包');
  // 校驗清單不能算在本次 pack 的 tgz 上：重跑時已上架的同版被跳過，本次重建的 bytes
  // 不一定等於 registry 那份，formula 指的是 registry 那份。
  assert.ok(!/sha256sum/.test(pack), '打包步驟不得計算校驗清單（要算在 registry 取回的 tarball 上）');

  const publish = requireStep(job, [/name: Publish the platform sub-packages, then the main package/], 'npm-publish.yml 發布步驟');
  assert.match(publish, /EXPECTED="\$\{GITHUB_REF_NAME#v\}"/, '須自 tag 名算出預期版號');
  assert.match(publish, /"\$version" != "\$EXPECTED"/, '發布前須逐份斷言 tarball 版號等於 tag 版（npm 發布不可撤回）');
  assert.match(publish, /npm view/, '須先查 registry 以支援重跑（同版已存在即跳過）');
  // `./` 是把關重點：`tarballs/x.tgz` 恰一個斜線會被 npm 當成 GitHub 簡寫 owner/repo。
  assert.match(publish, /npm publish "\.\/\$tgz" --access public/, '須公開發布 tarball，且路徑要帶 ./ 前綴');
  // 子套件先發、主套件最後：迴圈跳過主套件，主套件在迴圈之後單獨發。
  const loop = requireIndex(publish, 'for tgz in tarballs/*.tgz; do', 'npm-publish.yml 發布迴圈');
  const main = requireIndex(publish, 'publish_one "$main_tgz"', 'npm-publish.yml 主套件發布');
  assert.ok(loop < main, '平台子套件必須先於主套件發布');
  assert.match(publish, /npm view "\$MAIN@\$EXPECTED"/, '收尾須以輪詢確認主套件在 registry 可見');
  // 校驗清單算在 registry 取回的 tarball 上（直接抓 formula 指向的同一個 tarball 網址），
  // 且在主套件可見之後、published=true 之前——formula 的 sha256 永遠等於 registry 那份。
  const iVisible = requireIndex(publish, 'npm view "$MAIN@$EXPECTED"', 'npm-publish.yml 可見性輪詢');
  const iFetch = requireIndex(publish, 'curl -fsSL --max-time 120 "$url"', 'npm-publish.yml 自 registry 取回 tarball');
  const iSums = requireIndex(publish, 'sha256sum *.tgz', 'npm-publish.yml 校驗清單');
  const iPublished = requireIndex(publish, 'published=true', 'npm-publish.yml published 輸出');
  assert.ok(iVisible < iFetch && iFetch < iSums && iSums < iPublished, '順序須為：等可見 → 自 registry 取回 → 算 sha256 → published=true');
  assert.match(publish, /registry-tarballs/, '取回的 tarball 須落在獨立目錄，不與本次 pack 的混用');

  const upload = requireStep(job, [/uses: actions\/upload-artifact@v4/], 'npm-publish.yml 上傳校驗清單');
  assert.match(upload, /inputs\.sums-artifact != ''/, '校驗清單只在 sums-artifact 有值時上傳');
  assert.match(upload, /name:\s*\$\{\{ inputs\.sums-artifact \}\}/, 'artifact 名取自 sums-artifact 輸入');
});

test('release.yml 的 cli-npm-publish job 重用 npm-publish.yml：下載 cli-*、以 npm-cli-package.mjs 物化、上傳 cli-npm-sums 校驗清單', () => {
  const release = read('.github/workflows/release.yml');
  const job = jobBlock(release, 'cli-npm-publish', 'release.yml');

  // CLI 通路的 binary 唯一來源（cli-distribution spec「CLI 以 npm 套件發布」；設計 D4／D8）：
  // 排在 Release 之後、NPM_TOKEN 缺席跳過而 job 綠、以 published 告知 tap-publish。
  assert.match(job, /needs:\s*\[?release\]?/, 'cli-npm-publish 必須 needs: release');
  assertNpmPublishCaller(job, 'cli-npm-publish', {
    artifacts: 'cli-*',
    main: '@speclink/cli',
    materialize: 'scripts/npm/npm-cli-package.mjs',
  });
  // 校驗清單以 artifact 交給 tap-publish：formula 的 sha256 算在 registry 上那份 bytes。
  assert.match(job, /sums-artifact:\s*cli-npm-sums\s*$/m, 'cli-npm-publish 必須上傳 cli-npm-sums artifact');
});

test('release.yml 的 tap-publish job 於 Release 與 CLI npm 發布之後、以 TAP_PUSH_TOKEN 與 published 雙閘門更新 tap formula', () => {
  const release = read('.github/workflows/release.yml');
  const job = jobBlock(release, 'tap-publish', 'release.yml');

  // 通路推送排在 Release 之後，不是發布的前置條件；formula 指向 npm tgz，所以還要等
  // CLI 的 npm 發布（cli-distribution spec「Formula 隨發版自動推送 tap」；設計 D5／D8）。
  assert.match(job, /needs:\s*\[release,\s*cli-npm-publish\]/, 'tap-publish 必須 needs: [release, cli-npm-publish]');
  assert.match(job, /TAP_PUSH_TOKEN/, 'tap-publish 必須以 TAP_PUSH_TOKEN 為開關');
  assert.match(
    job,
    /needs\.cli-npm-publish\.outputs\.published/,
    'tap-publish 的閘門必須讀 cli-npm-publish 的 published 輸出（NPM_TOKEN 缺席時 tap 一併跳過）',
  );

  const download = requireStep(job, [/uses: actions\/download-artifact@v4/], 'tap-publish 下載校驗清單');
  assert.match(download, /name:\s*cli-npm-sums\s*$/m, 'tap-publish 必須下載 cli-npm-sums artifact');
  assert.ok(!job.includes('gh release download'), 'tap-publish 不得再從 Release 抓校驗檔');
  assert.match(
    job,
    /scripts\/release\/homebrew-formula\.mjs[^\n]*--sums cli-npm-sums\.txt/,
    'tap-publish 必須以 tgz 校驗清單產出 formula',
  );
  assert.match(job, /Formula\/speclink\.rb/, 'tap-publish 必須更新 tap repo 的 Formula/speclink.rb');
});

test('release.yml 的 npm-publish job 重用 npm-publish.yml：下載 server-*、以 npm-server-package.mjs 物化', () => {
  const release = read('.github/workflows/release.yml');

  // build job 把 server binary 以獨立 artifact 上傳供發布 job 使用（任務 10.3 的
  // 命名契約，與 npm-server-package.mjs 的 --binaries 佈局對齊）。
  assert.match(
    release,
    /name:\s*server-\$\{\{ matrix\.target \}\}/,
    'release.yml：build job 缺 server-<target> artifact 上傳',
  );

  // 以完整 job 鍵錨定：cli-npm-publish 也含「npm-publish:」子字串，indexOf 會切到它。
  const job = jobBlock(release, 'npm-publish', 'release.yml');
  assert.match(job, /needs:\s*\[?release\]?/, 'npm-publish 必須 needs: release');
  assertNpmPublishCaller(job, 'npm-publish', {
    artifacts: 'server-*',
    main: '@speclink/server',
    materialize: 'scripts/npm/npm-server-package.mjs',
  });
});

test('release.yml 的 Release 資產只收安裝檔與更新包本體：dist 只合併 desktop-*，updater-* 保留目錄，.sig 不進 dist，無 SHA256SUMS', () => {
  const release = read('.github/workflows/release.yml');
  const job = jobBlock(release, 'release', 'release.yml');

  const blocks = job
    .split(/- uses: actions\/download-artifact@v4/)
    .slice(1)
    .map((block) => block.split(/\n\s*- (?:name:|uses:)/)[0]);

  // 安裝檔：只有 desktop-* 攤平進 dist（設計 D1）。
  const distBlocks = blocks.filter((block) => /path:\s*dist\b/.test(block));
  assert.equal(distBlocks.length, 1, `release job：下載進 dist 的步驟應恰一個（desktop-*），實際 ${distBlocks.length}`);
  assert.match(distBlocks[0], /pattern:\s*desktop-\*/, 'release job：dist 只能合併 desktop-* artifact');

  // 更新包：保留每平台子目錄下載一次，供組裝 latest.json。
  const updaterBlocks = blocks.filter((block) => /pattern:\s*updater-\*/.test(block));
  assert.equal(updaterBlocks.length, 1, 'release job：updater-* 應只以目錄結構下載一次');
  assert.match(updaterBlocks[0], /path:\s*updater\b/, 'release job：updater-* 必須下載到 updater/');
  assert.doesNotMatch(updaterBlocks[0], /merge-multiple/, 'release job：updater-* 不得攤平合併');

  // CLI 與 server 都不進 Release assets。
  assert.ok(!blocks.some((b) => /pattern:\s*cli-\*/.test(b)), 'release job：不得再下載 cli-*（CLI 通路收斂為 npm）');
  assert.ok(!blocks.some((b) => /pattern:\s*server-/.test(b)), 'release job：不得下載 server-*');

  // 更新包本體補進 dist、簽章留在 updater/：簽章內容已內嵌 latest.json，發布後零讀者。
  // -exec 的結尾必須是跳脫過的 `\;`（YAML 區塊字面原樣交給 bash）：光溜溜的 `;` 會被
  // bash 當指令結尾，find 拿不到終止符即非零結束，整個 release job 紅掉。JS 正則裡要寫
  // `\\;` 才是字面反斜線——寫 `\;` 只等於 `;`，剛好把錯形釘成正典。
  assert.match(
    job,
    /find updater -type f ! -name '\*\.sig' -exec cp \{\} dist\/ \\;/,
    'release job：缺「把 updater/ 下非 .sig 的更新包複製進 dist」步驟，或 -exec 的結尾 `;` 沒跳脫',
  );

  // 校驗碼檔退場：唯一的機器讀者（install.sh、formula 產生器）都改讀 npm。
  assert.ok(!release.includes('SHA256SUMS'), 'release.yml：不得再產出或下載 SHA256SUMS.txt');
  assert.ok(!job.includes('sha256sum'), 'release job：不得再有 Checksums 步驟');
});

test('release.yml 的 docker 建置逐架構原生分開建、合併 job 打 tag（禁 QEMU 編譯路徑）', () => {
  const release = read('.github/workflows/release.yml');

  // 單一 job 的 platforms 同時宣告雙架構＝其中一個在 QEMU 模擬下編譯（設計 D10
  // 要根絕的路徑）；per-arch 各綁原生 runner。
  for (const m of release.matchAll(/platforms:\s*(\S+)/g)) {
    assert.ok(
      !(m[1].includes('amd64') && m[1].includes('arm64')),
      `release.yml：platforms「${m[1]}」同時宣告雙架構（QEMU 編譯路徑）`,
    );
  }
  assert.ok(!release.includes('setup-qemu'), 'release.yml：不應再安裝 QEMU');
  assert.match(
    release,
    /os:\s*ubuntu-latest\n\s*platform:\s*linux\/amd64/,
    'release.yml：缺 amd64 的原生建置 matrix 項',
  );
  assert.match(
    release,
    /os:\s*ubuntu-24\.04-arm\n\s*platform:\s*linux\/arm64/,
    'release.yml：缺 arm64 的原生建置 matrix 項',
  );

  // per-arch 以 digest 推、合併 job 以 imagetools 打 tag，發布原子性由合併承擔。
  assert.match(release, /push-by-digest=true/, 'release.yml：per-arch 建置必須 push by digest');
  const manifestStart = requireIndex(release, 'docker-manifest:', 'release.yml');
  const tail = release.slice(manifestStart);
  const nextJob = tail.slice(1).search(/\n  [a-z][\w-]*:\s*\n/);
  const manifest = nextJob >= 0 ? tail.slice(0, nextJob + 1) : tail;
  assert.match(manifest, /needs:\s*\[?docker\]?/, 'docker-manifest 必須 needs: docker');
  assert.match(manifest, /imagetools create/, 'docker-manifest 必須以 imagetools create 合併 digest');

  // 全有全無閘門改指向合併 job——兩架構 digest 都成功打上 tag 才發布。
  assert.match(
    release,
    /needs:\s*\[build, desktop, docker-manifest\]/,
    'release.yml：release job 的 needs 閘門必須指向 docker-manifest',
  );
});

test('tauri.conf.json 的 NSIS 安裝器內建繁中英文語系並用 Speclink 圖示', () => {
  const conf = JSON.parse(read('apps/desktop/src-tauri/tauri.conf.json'));
  const nsis = conf.bundle?.windows?.nsis ?? {};
  // 語系跟隨系統（desktop-release spec 修訂後；設計 D11）：繁中系統顯示繁中、
  // 其餘落回英文——兩者都要在清單內。
  assert.ok(Array.isArray(nsis.languages), 'nsis.languages 必須宣告');
  assert.ok(nsis.languages.includes('TradChinese'), 'nsis.languages 缺 TradChinese');
  assert.ok(nsis.languages.includes('English'), 'nsis.languages 缺 English');
  assert.match(nsis.installerIcon ?? '', /icon\.ico$/, 'nsis.installerIcon 必須指向 icon.ico');
});

// --- Dockerfile（server-release「Docker multi-stage 不攜帶 Node runtime」） ---

test('Dockerfile 以 Node stage 產 dist、Rust stage 內嵌，最終 runtime 僅 server binary＋non-root、無 Node runtime', () => {
  const dockerfile = read('crates/host/speclink-server/Dockerfile');
  const stages = dockerfile.split(/^FROM /m).slice(1); // 每段開頭是 image[ AS name]

  // node build → rust build → runtime 至少三段。
  assert.ok(
    stages.length >= 3,
    `Dockerfile 應為多階段（node→rust→runtime），實際 ${stages.length} 段`,
  );

  // Node stage：以 lockfile 安裝並執行 server-web production build。
  // web 階段必須釘在建置機原生架構（--platform=$BUILDPLATFORM）：Vite 產出的
  // dist 架構無關，而 Node/V8 的 JIT 在 QEMU 模擬 arm64 下會偶發 SIGILL
  // （v0.1.1／v0.1.2 首跑連兩次 exit 132，任務 2.7）。
  assert.match(
    dockerfile,
    /FROM --platform=\$BUILDPLATFORM node:/,
    'Dockerfile 的 Node build stage 必須帶 --platform=$BUILDPLATFORM（避免 QEMU 下跑 V8）',
  );
  assert.match(dockerfile, /npm ci/, 'Node stage 必須以 lockfile 安裝（npm ci）');
  assert.match(
    dockerfile,
    /npm run build -w apps\/server-web/,
    'Node stage 必須執行 apps/server-web production build',
  );

  // Rust stage 帶入 Node stage 產出的 dist 供 compile-time embedding。
  assert.match(
    dockerfile,
    /COPY --from=\w+ [^\n]*apps\/server-web\/dist/,
    'Rust stage 必須帶入 Node stage 建好的 dist 供內嵌',
  );

  // 最終 runtime stage：無 Node 映像、無攜帶 Node runtime、以 non-root 執行。
  const runtime = 'FROM ' + stages[stages.length - 1];
  assert.doesNotMatch(runtime, /^FROM node/m, '最終 runtime 不得基於 Node 映像');
  assert.doesNotMatch(
    runtime,
    /COPY --from=\w+ [^\n]*node/,
    '最終 runtime 不得從其他 stage 攜帶 Node runtime',
  );
  assert.match(runtime, /^USER (?!root\b)\S+/m, '最終 runtime 必須以 non-root USER 執行');
});

// --- .dockerignore 與內嵌來源（server-release fail-closed embedding） ---

test('.dockerignore 保留常規排除且不排除 apps/server-web/dist，內嵌 dist 由 image 內建', () => {
  const dockerignore = read('.dockerignore');
  const dockerfile = read('crates/host/speclink-server/Dockerfile');

  // 常規排除仍在：不把 host 的 node_modules／target 帶進 build context。
  assert.match(dockerignore, /node_modules/, '.dockerignore 應排除 node_modules');
  assert.match(dockerignore, /^target$/m, '.dockerignore 應排除 target');

  // 不得以任何非註解行排除 server-web dist——若改採 host build 內嵌會斷。
  const ignoresWebDist = dockerignore
    .split('\n')
    .map((line) => line.trim())
    .some((line) => line && !line.startsWith('#') && line.includes('apps/server-web/dist'));
  assert.equal(ignoresWebDist, false, '.dockerignore 不得排除 apps/server-web/dist');

  // 內嵌來源由 image 內的 Node stage 現建，embedding 永不依賴 host 的 dist。
  assert.match(
    dockerfile,
    /npm run build -w apps\/server-web/,
    'Dockerfile 必須在 image 內建 apps/server-web dist（不依賴 host build）',
  );
});

// --- 部署文件（server-release／delivery-baseline 部署面） ---

test('server-deployment 文件涵蓋內嵌交付、npm→web→rust 建置順序、runtime 無 Node/dist/CDN 與 rollback 契約', () => {
  const doc = read('docs/server-deployment.zh-TW.md');

  for (const required of [
    'apps/server-web', // SPA 來源 workspace
    '內嵌', // 資產編入單一 binary/image
    'npm ci', // 建置順序起點：lockfile 安裝
    'npm run build -w apps/server-web', // web production build
    'CDN', // runtime 不需外部 CDN
    '回退', // rollback
    '上一版', // 部署上一版 binary/image
  ]) {
    assert.ok(doc.includes(required), `server-deployment 文件缺少「${required}」`);
  }

  // 建置順序：npm ci → apps/server-web build → 編譯 speclink-server（同一句內，避免跨段誤判）。
  assert.match(
    doc,
    /npm ci[\s\S]{0,160}npm run build -w apps\/server-web[\s\S]{0,160}speclink-server/,
    'server-deployment 文件應呈現 npm ci → web build → speclink-server 的建置順序',
  );
});

// --- engine 的 npm 發布通路（node-sdk-release spec；設計 D1／D2／D3） ---

/// 從 workflow 全文切出一個 job 的區塊（沿用本檔既有的「下一個 job 開頭」切法）。
function jobBlock(workflow, jobName, label) {
  const start = requireIndex(workflow, `\n  ${jobName}:\n`, label);
  const tail = workflow.slice(start + 1);
  const next = tail.slice(1).search(/\n  [a-z][\w-]*:\s*\n/);
  return next >= 0 ? tail.slice(0, next + 1) : tail;
}

/// 把 job 區塊切成一個個 step（步驟起首為 6 空格的 `- name:`／`- uses:`）。
/// 斷言錨定到單一步驟，否則「整個 job 內出現過這串字」會被註解或別的步驟滿足。
function jobSteps(jobText) {
  return jobText.split(/\n {6}- (?=name:|uses:)/).slice(1);
}

/// 找出符合全部條件的唯一步驟，找不到即以帶標籤的訊息 fail。
function requireStep(jobText, predicates, label) {
  const found = jobSteps(jobText).filter((step) => predicates.every((p) => p.test(step)));
  assert.equal(found.length, 1, `${label}: 應恰有一個步驟符合 ${predicates.join('、')}，實際 ${found.length} 個`);
  return found[0];
}

test('node-sdk.yml 可被 release 管線重用，且版號蓋章不經字串內插', () => {
  const nodeSdk = read('.github/workflows/node-sdk.yml');

  // 同檔雙角色（設計 D1）：push／PR 保留，另開 workflow_call 的選填 version 輸入。
  assert.match(nodeSdk, /^on:/m, 'node-sdk.yml 缺 on: 區塊');
  assert.match(nodeSdk, /\n  push:/, 'node-sdk.yml：push 觸發不得移除');
  assert.match(nodeSdk, /\n  pull_request:/, 'node-sdk.yml：pull_request 觸發不得移除');
  assert.match(nodeSdk, /\n  workflow_call:\n\s+inputs:\n\s+version:/, 'node-sdk.yml 缺 workflow_call 的 version 輸入');

  const pack = jobBlock(nodeSdk, 'package', 'node-sdk.yml');

  // 蓋章排在 napi artifacts 之後、npm pack 之前（設計 D2）。
  const iArtifacts = requireIndex(pack, 'npx napi artifacts', 'node-sdk.yml package job');
  const iStamp = requireIndex(pack, 'npm-engine-package.mjs', 'node-sdk.yml package job');
  // 以步驟名錨定，否則會命中註解裡提到的 npm pack。
  const iPack = requireIndex(pack, 'Pack the main package', 'node-sdk.yml package job');
  assert.ok(iArtifacts < iStamp && iStamp < iPack, 'node-sdk.yml：蓋章須落在 napi artifacts 與 npm pack 之間');

  // 版號經 env 傳入，不得把 ${{ inputs.version }} 直接內插進 run:——tag 名可含
  // 引號與分號，內插等於把 tag 名當 shell 原始碼執行。
  assert.ok(
    !/run:[^\n]*\$\{\{\s*inputs\.version\s*\}\}/.test(pack),
    'node-sdk.yml：version 不得內插進 run:，須以 env: 傳入',
  );
  assert.match(pack, /env:\s*\n\s+VERSION:\s*\$\{\{ inputs\.version \}\}/, 'node-sdk.yml：蓋章步驟須以 env VERSION 傳入版號');

  // 平台二進位的下載面須圈定——被 release 重用後與 caller 同一個 run，不圈定
  // 會把 server-*／desktop-* 一起灌進 napi 的掃描目錄。
  const binaryDownload = requireStep(
    pack,
    [/actions\/download-artifact@v4/, /path:\s*crates\/adapters\/speclink-node\/artifacts/],
    'node-sdk.yml package job：平台二進位下載步驟',
  );
  assert.match(binaryDownload, /pattern:\s*bindings-\*/, 'node-sdk.yml：平台二進位下載須以 pattern: bindings-* 圈定');

  // binding.js 由 napi build 產生且被 gitignore，主套件的 files 列了它——
  // build 要帶一份出去、pack 要取回，否則 npm pack 靜默略過，發出去的套件 require 就炸。
  requireStep(
    jobBlock(nodeSdk, 'build', 'node-sdk.yml'),
    [/actions\/upload-artifact@v4/, /name:\s*binding-js/],
    'node-sdk.yml build job：JS loader 上傳步驟',
  );
  requireStep(
    pack,
    [/actions\/download-artifact@v4/, /name:\s*binding-js/],
    'node-sdk.yml package job：JS loader 還原步驟',
  );
  // 打包後的 fail-closed 要對稱：主套件驗 binding.js，子套件驗 .node。napi artifacts
  // 對「找不到相符檔名」是靜默 return，少了這道就會發出只有 package.json 的子套件。
  const packStep = requireStep(pack, [/name: Pack the main package/], 'node-sdk.yml package job：打包步驟');
  assert.match(packStep, /tar -tzf[\s\S]{0,200}binding\.js/, 'node-sdk.yml：打包後須斷言主套件 tarball 含 binding.js');
  assert.match(packStep, /npm\/\*\/\*\.tgz[\s\S]{0,300}\\\.node/, 'node-sdk.yml：打包後須逐一斷言子套件 tarball 含 .node');

  // 打包好的主套件要通過使用端檢查（node-sdk-release spec「打包好的主套件通過使用端檢查」；
  // 設計決策六）：排在打包之後、上傳之前，沒有執行條件，push／PR／release 都跑。以步驟自己
  // 的 run: 鍵錨定（行首 8 格縮排）：步驟上方的註解會被切進前一個步驟，被註解掉的 run 行
  // 也不算數。
  const consumerStep = requireStep(
    pack,
    [/^ {8}run:[^\n]*npm-engine-consumer-check\.mjs/m],
    'node-sdk.yml package job：使用端檢查步驟',
  );
  const iConsumer = pack.indexOf(consumerStep);
  const iUpload = requireIndex(pack, 'name: Upload npm tarballs', 'node-sdk.yml package job');
  assert.ok(iPack < iConsumer, 'node-sdk.yml：使用端檢查須排在打包步驟之後');
  assert.ok(iConsumer < iUpload, 'node-sdk.yml：使用端檢查須排在上傳 npm tarballs 之前，失敗時才不產出可發佈的 tarball');
  assert.doesNotMatch(consumerStep, /^ {8}if:/m, 'node-sdk.yml：使用端檢查不得帶 if 條件（push／PR／release 都要跑）');
  assert.doesNotMatch(pack, /^ {4}if:/m, 'node-sdk.yml：package job 不得帶 if 條件，否則整個 job（含使用端檢查）可以被跳過');
  // 步驟在、但失敗不擋的三種寫法：continue-on-error、run 行尾接 ||、另一個 run: 蓋掉檢查。
  assert.doesNotMatch(consumerStep, /continue-on-error/, 'node-sdk.yml：使用端檢查不得設 continue-on-error');
  const runLines = consumerStep.match(/^ {8}run:.*$/gm);
  assert.equal(runLines.length, 1, 'node-sdk.yml：使用端檢查步驟只能有一個 run:');
  assert.doesNotMatch(runLines[0], /\|\||;|run:\s*[|>]/, 'node-sdk.yml：使用端檢查的 run 須是單一指令，不得接 ||、; 或改成多行區塊');
  assert.match(runLines[0], /--main\s/, 'node-sdk.yml：使用端檢查須以 --main 給主套件 tarball');
  assert.match(runLines[0], /--platform\s/, 'node-sdk.yml：使用端檢查須以 --platform 給平台子套件 tarball');
});

test('release.yml 的 engine 三 job：版號前置把關、重用建置、發布冪等且子套件先發', () => {
  const release = read('.github/workflows/release.yml');

  // 版號與可發布性在單一 job 算好（Actions 表達式沒有字串裁切函式，with: 內
  // 展不開 ${GITHUB_REF_NAME#v}）；非 X.Y.Z 的 tag 不進入五平台建置。
  const version = jobBlock(release, 'engine-version', 'release.yml');
  assert.match(version, /outputs:\s*\n\s+version:/, 'engine-version 須輸出 version');
  assert.match(version, /publishable:/, 'engine-version 須輸出 publishable 作為前置把關');
  assert.match(version, /GITHUB_REF_NAME#v/, 'engine-version 須自 tag 名去掉 v 前綴');

  const build = jobBlock(release, 'engine-npm-build', 'release.yml');
  assert.match(build, /uses:\s*\.\/\.github\/workflows\/node-sdk\.yml/, 'engine-npm-build 須重用 node-sdk.yml，不得複製 build matrix');
  assert.match(build, /version:\s*\$\{\{ needs\.engine-version\.outputs\.version \}\}/, 'engine-npm-build 須傳入 engine-version 算出的版號');
  assert.match(build, /if:\s*needs\.engine-version\.outputs\.publishable == 'true'/, 'engine-npm-build 須以 publishable 前置把關');

  const publish = jobBlock(release, 'engine-npm-publish', 'release.yml');
  assert.match(publish, /needs:\s*\[engine-npm-build, release\]/, 'engine-npm-publish 必須 needs: [engine-npm-build, release]');
  // 發布單位是上游打包好的 tarball（node-sdk-release spec「npm 發布閘門與發布順序」：
  // 發布 job SHALL NOT 重新打包），所以不傳 materialize；閘門、冪等、版號 fail-closed、
  // 子套件先發與收尾可見性都在共用 workflow 內，由它自己的測試釘住。
  assertNpmPublishCaller(publish, 'engine-npm-publish', { artifacts: 'npm-tarballs', main: '@speclink/engine' });
});


// --- 倉庫路徑守門（delivery-baseline「倉庫路徑守門」） ---

// 掃描面的排除項。前四項是版本控制與建置產物；`.speclink` 與 `.dev` 是本機執行與
// 開發時產生的狀態（前者是凍結快照，內容是歷史事實；後者由 npm run dev 整檔重寫）；`speclink/changes` 底下的提案必然逐字引用
// 搬移前的路徑；`speclink/discussions` 與 CHANGELOG.md 同理是歷史記錄。
const SCAN_SKIP_DIRS = new Set(['.git', 'node_modules', 'target', 'dist', '.speclink', '.dev']);
const SCAN_SKIP_PATHS = new Set(['speclink/changes', 'speclink/discussions', 'CHANGELOG.md']);
// 反例文件（正式規格得逐字寫出舊形路徑）以行標記豁免，否則規格自己就是命中。
const PATH_GUARD_ALLOW = 'path-guard:allow';
const NUL = String.fromCharCode(0);

/// 逐行產出 repo 內文字檔的 [相對路徑, 行號, 內容]；跳過 @trace 註解區塊（封存
/// 工單留下的歷史檔案清單）與帶豁免標記的行。
function* repoTextLines(dir = root) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const abs = path.join(dir, entry.name);
    const rel = path.relative(root, abs).split(path.sep).join('/');
    if (SCAN_SKIP_PATHS.has(rel)) continue;
    if (entry.isDirectory()) {
      if (!SCAN_SKIP_DIRS.has(entry.name)) yield* repoTextLines(abs);
      continue;
    }
    if (!entry.isFile()) continue;
    const text = readFileSync(abs, 'utf8');
    if (text.includes(NUL)) continue; // 二進位檔
    let inTrace = false;
    let lineNumber = 0;
    for (const line of text.split('\n')) {
      lineNumber += 1;
      if (inTrace) {
        inTrace = !line.includes('-->');
        continue;
      }
      if (line.includes('<!-- @trace')) {
        inTrace = !line.includes('-->');
        continue;
      }
      if (line.includes(PATH_GUARD_ALLOW)) continue;
      yield [rel, lineNumber, line];
    }
  }
}

/// 已搬進 scripts/<group>/ 的腳本檔名。清單自檔案系統讀出而非寫死 32 個字面——
/// 新增腳本自動納管，這支測試自己也不含任何舊形字串。install.sh 與 install.test.mjs
/// 留在 scripts/ 根（README 的 raw GitHub 網址釘死），不在清單內。
function groupedScriptNames() {
  return ['release', 'npm', 'desktop', 'docs', 'dev'].flatMap((group) => {
    const dir = path.join(root, 'scripts', group);
    return existsSync(dir) ? readdirSync(dir) : [];
  });
}

/// 已搬進 crates/engine/speclink-core/src/<group>/ 的引擎模組名。清單寫成字面而非
/// 自檔案系統讀出——守門在搬移前就要紅，那時三個資料夾還不存在。根層的 lib、store、
/// util、keylines、testkit、teststore、demo 與 command/ 目錄不在清單內。
const CORE_SRC = 'crates/engine/speclink-core/src/';
const GROUPED_CORE_MODULES = new Map([
  [
    'lifecycle',
    ['model', 'newcmd', 'inprogress', 'discard', 'archive', 'tasks',
     'status', 'listing', 'capname', 'preflight', 'discuss', 'trace'],
  ],
  ['quality', ['station', 'validate', 'analyzer', 'drift']],
  ['workspace', ['init', 'skills', 'instructions', 'config', 'schema', 'workspace']],
]);

/// 命中回傳 { group, name }，否則 null。needle 由前綴常數與模組名在執行期組出，
/// 源碼裡沒有任何舊形字面，這條斷言才不會命中自己。
function findLegacyCoreModule(line) {
  for (const [group, names] of GROUPED_CORE_MODULES) {
    for (const name of names) {
      if (line.includes(`${CORE_SRC}${name}.rs`)) return { group, name };
    }
  }
  return null;
}

/// 已搬進 crates/host/speclink-server/src/<group>/ 的伺服器模組名，與已搬進
/// tests/it/<group>/ 的測試檔舊名。同 GROUPED_CORE_MODULES 寫成字面而非自檔案系統
/// 讀出——守門在搬移前就要紅，那時四個資料夾還不存在。src 根層的 main、lib、app、
/// config、state 與四個主模組檔 identity、admin、web、api 不在清單；tests/it 根層的
/// main、e2e_cli、phase2_chain、startup、serverfs_store 與 common/ 目錄亦不在清單。
const SERVER_SRC = 'crates/host/speclink-server/src/';
const SERVER_TESTS = 'crates/host/speclink-server/tests/it/';
const GROUPED_SERVER_MODULES = new Map([
  ['identity', ['identity_sqlite', 'auth', 'device', 'setup']],
  ['admin', ['audit', 'backup']],
  ['api', ['routes', 'read_api', 'verb', 'events', 'context', 'error']],
  ['web', ['assets']],
]);
const GROUPED_SERVER_TESTS = new Map([
  [
    'identity',
    ['auth_device', 'auth_pat', 'auth_whoami', 'binding', 'device_e2e',
     'device_flow', 'identity', 'invite', 'refresh_rotation'],
  ],
  [
    'admin',
    ['admin_api', 'admin_audit_filter', 'admin_data', 'admin_e2e',
     'admin_overview_view', 'admin_system', 'admin_system_view',
     'admin_three_entry', 'admin_users_view', 'admin_web_api',
     'audit', 'backup_e2e', 'backup_restore', 'cli_admin'],
  ],
  [
    'api',
    ['board_order', 'command_routes', 'context_api', 'discussion_routes',
     'drift_api', 'health', 'import_api', 'policy_write', 'query_routes',
     'read_api', 'review_api', 'sse_events', 'sync_state', 'verb_api',
     'verify_api'],
  ],
  [
    'web',
    ['web_account', 'web_activate', 'web_assets', 'web_invite',
     'web_session', 'web_setup'],
  ],
]);

/// 命中回傳分組後的正典路徑，否則 null。needle 由前綴常數與名字在執行期組出，源碼
/// 裡沒有任何舊形字面。搬進組裡時只去掉與組同名的前綴（identity_sqlite 成為
/// identity 組的 sqlite、admin_e2e 成為 admin 組的 e2e），其餘檔名原樣保留。
function findLegacyServerPath(line) {
  for (const [prefix, grouped] of [[SERVER_SRC, GROUPED_SERVER_MODULES], [SERVER_TESTS, GROUPED_SERVER_TESTS]]) {
    for (const [group, names] of grouped) {
      for (const name of names) {
        if (!line.includes(`${prefix}${name}.rs`)) continue;
        const stripped = name.startsWith(`${group}_`) ? name.slice(group.length + 1) : name;
        return `${prefix}${group}/${stripped}.rs`;
      }
    }
  }
  return null;
}

test('repo 不殘留搬移前的舊形路徑（crates 未分組、scripts 未分組、引擎模組未分組、伺服器模組與測試檔未分組）', () => {
  // needle 寫成正則，源碼字面帶跳脫斜線，這條斷言才不會命中自己。
  const legacyCrate = /crates\/speclink-/;
  const scriptNames = groupedScriptNames();
  const hits = [];

  for (const [rel, lineNumber, line] of repoTextLines()) {
    if (legacyCrate.test(line)) {
      hits.push(`${rel}:${lineNumber} 舊形 crate 路徑（正典為 crates/<group>/speclink-…）\n    ${line.trim()}`);
      continue;
    }
    const script = scriptNames.find((name) => line.includes(`scripts/${name}`));
    if (script) {
      hits.push(`${rel}:${lineNumber} 舊形 script 路徑（正典為 scripts/<group>/${script}）\n    ${line.trim()}`);
      continue;
    }
    const coreModule = findLegacyCoreModule(line);
    if (coreModule) {
      hits.push(
        `${rel}:${lineNumber} 舊形引擎模組路徑（正典為 ${CORE_SRC}${coreModule.group}/${coreModule.name}.rs）\n    ${line.trim()}`,
      );
      continue;
    }
    const serverPath = findLegacyServerPath(line);
    if (serverPath) {
      hits.push(`${rel}:${lineNumber} 舊形伺服器路徑（正典為 ${serverPath}）\n    ${line.trim()}`);
    }
  }

  assert.equal(
    hits.length,
    0,
    `殘留 ${hits.length} 處搬移前的路徑，逐一改為分組後的路徑；` +
      `只有逐字引用舊路徑當反例的文件行才以 ${PATH_GUARD_ALLOW} 標記豁免：\n${hits.join('\n')}`,
  );
});
