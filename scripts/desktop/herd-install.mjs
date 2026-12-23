#!/usr/bin/env node
// Speclink Herd 的本機建置安裝（herd-app spec「本機建置安裝」）。
//
// 用法：node scripts/desktop/herd-install.mjs [--install]
//   無旗標：建前端、打包 app，印出成品的位置（macOS 以外只建執行檔）
//   --install：打包後覆蓋安裝到 /Applications/Speclink Herd.app（只支援 macOS）
//
// 不產生更新包，所以不需要 updater 的簽章金鑰；也沒有內建的 speclink CLI，沒有引擎版號要比對。
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

import { capture, chooseSigningIdentity, isRunning, replaceApp, run } from './desktop-install.mjs';

const RELEASE = path.join(path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..'), 'target/release');
const APP = '/Applications/Speclink Herd.app';
const EXECUTABLE = 'speclink-herd';

/// 對外的動作由呼叫端給，測試才不必真的建置與安裝。
export function installHerd(argv, { platform, env, run, lookup, isRunning, replaceApp, log }) {
  const unknown = argv.filter((arg) => arg !== '--install');
  if (unknown.length > 0) throw new Error(`不認得的參數：${unknown.join(' ')}（只有 --install）`);
  const install = argv.includes('--install');
  if (install && platform !== 'darwin') {
    throw new Error(`--install 只支援 macOS，目前平台為 ${platform}`);
  }
  const refuseWhileRunning = () => {
    if (install && isRunning()) {
      throw new Error('Speclink Herd 正在執行——請先結束 app 再重跑（不代為結束；裡面的 agent 不受影響）');
    }
  };
  refuseWhileRunning();

  let buildEnv = env;
  if (platform === 'darwin') {
    const { identity } = chooseSigningIdentity({ env, platform, lookup });
    log(identity ? `簽章身分：${identity}` : '找不到簽章憑證，這次以 ad-hoc 簽章建置');
    buildEnv = { ...env, APPLE_SIGNING_IDENTITY: identity ?? '-' };
  }
  run('npm', ['run', 'build', '-w', 'apps/herd'], { env });
  const bundles = platform === 'darwin' ? ['--bundles', 'app'] : ['--no-bundle'];
  run('npm', ['run', '-w', 'apps/herd', 'tauri', '--', 'build', ...bundles], { env: buildEnv });

  const built = {
    darwin: path.join(RELEASE, 'bundle/macos/Speclink Herd.app'),
    win32: path.join(RELEASE, `${EXECUTABLE}.exe`),
  }[platform] ?? path.join(RELEASE, EXECUTABLE);
  if (!install) {
    log(`建置完成：${built}`);
    return;
  }
  // 建置要好幾分鐘，期間可能又打開了 app。
  refuseWhileRunning();
  replaceApp(built, APP);
  log(`已安裝到 ${APP}`);
}

// node --test 匯入本模組時只取函式，不執行安裝。
if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  try {
    installHerd(process.argv.slice(2), {
      platform: process.platform,
      env: process.env,
      run,
      lookup: () => capture('security', ['find-identity', '-v', '-p', 'codesigning']),
      isRunning: () => isRunning(APP, EXECUTABLE),
      replaceApp,
      log: console.log,
    });
  } catch (error) {
    console.error(`herd-install: ${error.message}`);
    process.exit(1);
  }
}
