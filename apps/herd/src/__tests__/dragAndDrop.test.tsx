import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { emit } from "@tauri-apps/api/event";
import { beforeEach, afterEach, describe, expect, it, vi } from "vitest";

import { fakeTerminals, listed, main, openCard } from "./fakeTerminals";
import { onMac } from "./onMac";
import { group, herdState, openApp, project, row, select } from "./openApp";

const column = () => screen.getByRole("complementary", { name: "專案與 agent" });
/** 主區正在顯示的終端機，或主區本身。 */
const right = () => document.querySelector<HTMLElement>("main [role=region]:not([hidden])") ?? screen.getByRole("main");
const card = () => right().closest<HTMLElement>("[data-drop-zone]")!;

const LEFT = { x: 140, y: 400 };
const RIGHT = { x: 700, y: 400 };

/** 從 Finder 拖著這些檔案；位置是 Tauri 給的數字。 */
const drag = (kind: "enter" | "over" | "drop", position: { x: number; y: number }, paths: string[] = []) =>
  act(() => emit(`tauri://drag-${kind}`, { paths, position }));
const leave = () => act(() => emit("tauri://drag-leave", null));

/** 這一區有沒有標示可以放開。 */
const marked = (area: HTMLElement) => area.classList.contains("after:border-primary");

beforeEach(() => {
  onMac();
  // jsdom 不排版：左欄寬 280，右邊是主區；開著對話框時整個視窗都是它的。
  document.elementFromPoint = (x) => screen.queryByRole("alertdialog") ?? (x < 280 ? column().lastElementChild : right());
});
afterEach(() => {
  vi.unstubAllGlobals();
  Reflect.deleteProperty(document, "elementFromPoint");
});

describe("把資料夾拖進左欄加入專案", () => {
  const added = ({ path }: Record<string, unknown>) => ({ outcome: "added", path });
  const open = async (add: (args: Record<string, unknown>) => unknown = added) => {
    const app = openApp(herdState({ projects: [project("docs-site")] }), { add_project: add });
    await group("docs-site");
    return app;
  };

  it("拖一個資料夾：加入清單，不另外說什麼", async () => {
    const app = await open();
    await drag("drop", LEFT, ["/work/acme-web"]);
    expect(app.calls("add_project")).toEqual([{ path: "/work/acme-web" }]);
    await app.send(herdState({ projects: [project("docs-site"), project("acme-web", [row()])] }));
    expect(await group("acme-web")).toBeTruthy();
    expect(screen.queryByText("沒有加入")).toBeNull();
  });

  it("其中一個已經在清單上：另一個照常加入，說明那一個已經加入過", async () => {
    const app = await open(({ path }) => ({ outcome: path === "/work/acme-web" ? "alreadyListed" : "added", path }));
    await drag("drop", LEFT, ["/work/acme-web", "/work/acme-api"]);
    expect(await screen.findByText("已經加入過：acme-web")).toBeTruthy();
    expect(app.calls("add_project")).toEqual([{ path: "/work/acme-web" }, { path: "/work/acme-api" }]);
    await app.expectAccessible();
  });

  it("拖的是檔案：說明只能拖資料夾", async () => {
    await open(() => Promise.reject("error.notFolder"));
    await drag("drop", LEFT, ["/work/notes.txt", "C:\\work\\report.pdf"]);
    expect(await screen.findByText("只能拖資料夾：notes.txt、report.pdf")).toBeTruthy();
  });

  it("原因不同時各寫一行，失敗的不影響其他的", async () => {
    const reasons: Record<string, string> = { "/work/notes.txt": "error.notFolder", "/work/locked": "Permission denied (os error 13)" };
    const app = await open((args) => (args.path as string) in reasons ? Promise.reject(reasons[args.path as string]) : added(args));
    await drag("drop", LEFT, ["/work/notes.txt", "/work/locked", "/work/acme-api"]);
    const note = await screen.findByText(/只能拖資料夾：notes\.txt/);
    expect(note.textContent).toBe("只能拖資料夾：notes.txt\nPermission denied (os error 13)：locked");
    expect(app.calls("add_project")).toHaveLength(3);
  });

  it("拖的不是檔案，例如網頁上的文字：說明只能拖資料夾", async () => {
    const app = await open();
    await drag("drop", LEFT);
    expect(await screen.findByText("只能拖資料夾")).toBeTruthy();
    expect(app.calls("add_project")).toEqual([]);
  });
});

describe("把圖片拖進終端機", () => {
  const stored = ({ path }: Record<string, unknown>) => (path as string).replace("/desktop/", "/files/t17p/");
  const open = async (drop: (args: Record<string, unknown>) => unknown = stored, rows = [row()]) => {
    const opened = await openCard(rows, { drop_image: drop });
    await opened.terminals.print("t17p", "\x1b[?2004h");
    return opened;
  };
  const note = async () => (await main().findByRole("alert")).textContent;

  it("拖截圖：存到終端機旁邊再貼上路徑，沒有送出", async () => {
    const { app, input } = await open();
    await drag("drop", RIGHT, ["/desktop/截圖.png"]);
    await waitFor(() => expect(input()).toBe("\x1b[200~/files/t17p/截圖.png\x1b[201~"));
    expect(app.calls("drop_image")).toEqual([{ address: "t17p", path: "/desktop/截圖.png" }]);
    expect(main().queryByRole("alert")).toBeNull();
  });

  it("好幾張：前一張有結果才存下一張，路徑之間以空格分開", async () => {
    const answers: ((path: string) => void)[] = [];
    const { app, input } = await open(() => new Promise((done) => answers.push(done)));
    await drag("drop", RIGHT, ["/desktop/1.png", "/desktop/2.png"]);
    expect(app.calls("drop_image")).toHaveLength(1);
    await act(async () => answers[0]("/files/1.png"));
    await waitFor(() => expect(app.calls("drop_image")).toHaveLength(2));
    await act(async () => answers[1]("/files/2.png"));
    await waitFor(() => expect(input()).toBe("\x1b[200~/files/1.png\x1b[201~\x1b[200~ /files/2.png\x1b[201~"));
  });

  it("不是支援的圖片：終端機沒有收到內容，說明只能用哪四種", async () => {
    const { app, input } = await open(() => Promise.reject("error.notImage"));
    await drag("drop", RIGHT, ["/desktop/report.pdf"]);
    expect(await note()).toBe("只能用 PNG、JPEG、GIF 或 WebP 的圖片：report.pdf");
    expect(input()).toBe("");
    await app.expectAccessible();
  });

  it("其中一張超過 8 MB：另一張照常貼上，寫出是哪一張", async () => {
    const { input } = await open((args) =>
      args.path === "/desktop/big.png" ? Promise.reject("error.imageTooLarge") : stored(args),
    );
    await drag("drop", RIGHT, ["/desktop/big.png", "/desktop/small.png"]);
    expect(await note()).toBe("圖片超過 8 MB，沒有貼上：big.png");
    await waitFor(() => expect(input()).toBe("\x1b[200~/files/t17p/small.png\x1b[201~"));
  });

  it("拖的不是檔案：說明只能用哪四種圖片", async () => {
    const { app } = await open();
    await drag("drop", RIGHT);
    expect(await note()).toBe("只能用 PNG、JPEG、GIF 或 WebP 的圖片");
    expect(app.calls("drop_image")).toEqual([]);
  });

  it("正在重新連線：不存圖片，說明要等連線恢復", async () => {
    const { app, terminals, input } = await open();
    await terminals.emit("t17p", { kind: "end", reason: "lost" });
    await drag("drop", RIGHT, ["/desktop/截圖.png"]);
    expect(await note()).toBe("現在沒有連線，等連線恢復之後再拖一次");
    expect(app.calls("drop_image")).toEqual([]);
    expect(input()).toBe("");
  });

  it("存好之前斷線：不貼，說明要等連線恢復", async () => {
    let answer = (_: string) => {};
    const { terminals, input } = await open(() => new Promise((done) => (answer = done)));
    await drag("drop", RIGHT, ["/desktop/截圖.png"]);
    await terminals.emit("t17p", { kind: "end", reason: "lost" });
    await act(async () => answer("/files/t17p/截圖.png"));
    expect(await note()).toBe("現在沒有連線，等連線恢復之後再拖一次：截圖.png");
    expect(input()).toBe("");
  });

  it("存好之前換到別的終端機：仍貼進原本那一個", async () => {
    let answer = (_: string) => {};
    const { app, terminals } = await open(() => new Promise((done) => (answer = done)), [row(), row({ address: "t18k" })]);
    await drag("drop", RIGHT, ["/desktop/截圖.png"]);
    await select("t18k");
    await terminals.ready("t18k");
    await act(async () => answer("/files/t17p/截圖.png"));
    const { view } = terminals.latest("t17p");
    await waitFor(() => expect(app.calls("terminal_input").map((call) => call.view)).toEqual([view]));
    await drag("drop", RIGHT, ["/desktop/2.png"]);
    expect(app.calls("drop_image").map(({ address }) => address)).toEqual(["t17p", "t18k"]);
  });
});

describe("可以放開的區域", () => {
  const open = async () => {
    const terminals = fakeTerminals();
    const app = openApp(listed(), { ...terminals.commands, add_project: ({ path }) => ({ outcome: "added", path }) });
    await select("t17p");
    await terminals.ready("t17p");
    return app;
  };

  it("拖著經過時標示那一區，離開或放開後消失", async () => {
    const app = await open();
    expect([marked(column()), marked(card())]).toEqual([false, false]);
    await drag("enter", LEFT, ["/work/acme-api"]);
    expect([marked(column()), marked(card())]).toEqual([true, false]);
    await app.expectAccessible();
    await drag("over", RIGHT);
    expect([marked(column()), marked(card())]).toEqual([false, true]);
    await leave();
    expect([marked(column()), marked(card())]).toEqual([false, false]);
    await drag("enter", LEFT, ["/work/acme-api"]);
    await drag("drop", LEFT, ["/work/acme-api"]);
    expect(marked(column())).toBe(false);
  });

  it.each([
    ["macOS 給的是畫面的單位", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", 270],
    ["Linux 給的是畫面的單位", "Mozilla/5.0 (X11; Linux x86_64)", 270],
    ["Windows 給的是實體像素，要除以縮放倍率", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)", 540],
  ])("%s", async (_, userAgent, x) => {
    await open();
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(userAgent);
    vi.stubGlobal("devicePixelRatio", 2);
    await drag("over", { x, y: 400 });
    expect([marked(column()), marked(card())]).toEqual([true, false]);
    await drag("over", { x: x + 40, y: 400 });
    expect([marked(column()), marked(card())]).toEqual([false, true]);
  });

  it("對話框開著時不接受", async () => {
    const app = await open();
    await userEvent.click(within(column()).getByRole("button", { name: "加入專案" }));
    await screen.findByRole("alertdialog");
    await drag("over", LEFT);
    expect(document.querySelector(".after\\:border-primary")).toBeNull();
    await drag("drop", LEFT, ["/work/acme-api"]);
    expect(app.calls("add_project")).toEqual([]);
  });

  it("放到其他地方沒有任何反應", async () => {
    const app = openApp(herdState({ projects: [project("acme-web")] }));
    await group("acme-web");
    await drag("over", RIGHT);
    expect(document.querySelector(".after\\:border-primary")).toBeNull();
    await drag("drop", RIGHT, ["/work/acme-api"]);
    expect([app.calls("add_project"), app.calls("drop_image")]).toEqual([[], []]);
    expect(screen.queryByText("沒有加入")).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });
});
