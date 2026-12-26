import { defineConfig } from "vitest/config";

export default defineConfig({
  esbuild: { jsx: "automatic", jsxImportSource: "react" },
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: ["./vitest.setup.ts"],
    // 走完整個流程的測試在 CI 的 Windows 上會超過預設的 5 秒。
    testTimeout: 15_000,
  },
});
