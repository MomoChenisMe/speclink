import type { SettingsCategory, SettingsPageProps } from "../settingsCatalog";

/** 設定目前那一類的內容；分類在左欄（`SettingsColumn`），返回與 Esc 在 App。 */
export function SettingsView({ category, pageProps }: { category: SettingsCategory; pageProps: SettingsPageProps }) {
  return (
    <>
      {/* 這裡沒有上方那一列，留一條可以拖動視窗。 */}
      <div data-tauri-drag-region className="h-7 shrink-0" />
      <div key={category.label} className="min-h-0 flex-1 overflow-y-auto px-6 pb-6">
        <div className="mx-auto flex max-w-[664px] flex-col gap-6 pt-2">
          <category.page {...pageProps} />
        </div>
      </div>
    </>
  );
}
