import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, mkdtempSync, writeFileSync } from "node:fs";
import { resolve, join } from "node:path";
import assert from "node:assert/strict";
import { setTimeout as delay } from "node:timers/promises";
mkdirSync(".work", { recursive: true });
const dir = mkdtempSync(resolve(".work/windows-"));
const exe = resolve("target/release/GlassNote.exe");
const env = {
  ...process.env,
  LOCALAPPDATA: dir,
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=49372",
};
let app, page, browser;
const a = join(dir, "路线说明.md"),
  b = join(dir, "routes.rs"),
  c = join(dir, "阅读主题.toml");
writeFileSync(
  a,
  [
    "# 环湖步道 · 路线说明",
    "",
    "## 从码头出发",
    "",
    "沿着木栈道向北，经过两座石桥后进入水杉林。",
    "清晨的湖面很安静，沿岸有几处可以停留的观景台。",
    "",
    "## 里程记录",
    "",
    "- 湖畔码头    0.0 km",
    "- 松林入口    1.2 km",
    "- 观景平台    2.8 km",
    "- 白鹭湾      4.3 km",
    "",
    "## 出行提示",
    "",
    "建议预留两小时步行时间，雨后注意木栈道湿滑。",
    "",
  ].join("\n"),
);
writeFileSync(
  b,
  [
    "// 环湖步道 · 计算相邻站点之间的距离",
    "#[derive(Debug)]",
    "struct Stop {",
    "    name: &'static str,",
    "    km: f64,",
    "}",
    "",
    "fn main() {",
    "    let stops = [",
    '        Stop { name: "湖畔码头", km: 0.0 },',
    '        Stop { name: "松林入口", km: 1.2 },',
    '        Stop { name: "观景平台", km: 2.8 },',
    '        Stop { name: "白鹭湾", km: 4.3 },',
    "    ];",
    "",
    "    for pair in stops.windows(2) {",
    "        let span = pair[1].km - pair[0].km;",
    '        println!("{} · {:.1} km", pair[1].name, span);',
    "    }",
    "}",
  ].join("\n"),
);
writeFileSync(c, "[reading]\nsize = 15\n");
const errors = [];
async function launch(paths) {
  app = spawn(exe, paths, { env, windowsHide: true });
  for (let i = 0; i < 50; i++) {
    try {
      browser = await chromium.connectOverCDP("http://127.0.0.1:49372", {
        timeout: 700,
      });
      break;
    } catch {
      await delay(200);
    }
  }
  assert.ok(browser);
  const ctx = browser.contexts()[0];
  ctx.setDefaultTimeout(4800);
  ctx.on("weberror", (e) => {
    errors.push(e.error().message);
    console.error(e.error());
  });
  page = ctx.pages()[0];
  await page.waitForSelector('.tab:has-text("routes.rs")');
  await delay(700);
}
const click = (s) => page.locator(s).click();
const shot = (p) =>
  page.screenshot({ scale: "css", path: ".work/" + p + ".png" });
const press = (s) => page.keyboard.press(s);
const state = () =>
  JSON.parse(readFileSync(join(dir, "GlassNote/session.json"), "utf8"));
async function quit() {
  await click("#system [data-act=quit]");
  for (let i = 0; i < 30 && app.exitCode === null; i++) await delay(120);
  assert.equal(app.exitCode, 0);
  await browser.close();
  browser = null;
  await delay(450);
}
const tabs = () => page.locator("#tabs .tab span").allTextContents();
async function drag(box, x, y) {
  const m = page.mouse;
  await m.move(box.x + box.width / 2, box.y + box.height / 2);
  await m.down();
  await m.move(x, y, { steps: 14 });
  await delay(100);
  await m.up();
  await delay(300);
}
async function moveOut(selector, maximized = false) {
  const start = await page.locator(selector).boundingBox();
  const next = page.context().waitForEvent("page", { timeout: 8000 });
  await drag(start, maximized ? 330 : -35, 240);
  const child = await next;
  child.on("pageerror", console.error);
  await child.waitForSelector("#tabs .tab");
  await delay(420);
  return child;
}
try {
  await launch([a, c, b]);
  await click("#tools [data-act=theme]");
  await click("#tools [data-act=settings]");
  const button = page.locator(".defaultApps");
  await button.scrollIntoViewIfNeeded();
  assert.match(await button.innerText(), /65/);
  await delay(350);
  await shot("defaults");
  await press("Escape");
  await press("Alt+z");
  const dest = await page.locator("#tabs .tab").last().boundingBox();
  await drag(
    await page.locator("#tabs .tab").nth(1).boundingBox(),
    dest.x + dest.width - 5,
    dest.y + 10,
  );
  assert.deepEqual(await tabs(), ["路线说明.md", "routes.rs", "阅读主题.toml"]);
  await click('#tabs .tab:has-text("路线说明")');
  await press("Control+Backslash");
  await page.waitForSelector("#editor.split");
  await delay(650);
  await shot("split");
  assert.equal(await page.locator("#editor .cm-editor:visible").count(), 2);
  assert.ok(
    await page.evaluate(
      () =>
        getComputedStyle(document.querySelector("header")).backgroundColor ===
        getComputedStyle(document.querySelector("#editor")).backgroundColor,
    ),
  );
  await page.locator(".documentPanel:visible .cm-content").last().click();
  assert.equal(await page.locator("#tabs .on span").innerText(), "routes.rs");
  await click("#pane0 [data-act=swap]");
  assert.match(await page.locator("#pane0").innerText(), /routes/);
  await click("#pane0 [data-act=swap]");
  const bar = await page.locator("#divider").boundingBox();
  await drag(bar, bar.x - 90, bar.y + 120);
  const w = await page.locator("#pane0").boundingBox();
  assert.ok(w.width < 500);
  console.log("PASS tab order, focus, swap, resize", w.width);
  await quit();
  assert.equal(state().panes.length, 2);
  await launch([]);
  assert.equal(await page.locator("#editor .cm-editor:visible").count(), 2);
  assert.equal((await page.locator("#pane0").boundingBox()).width, w.width);
  assert.deepEqual(await tabs(), ["路线说明.md", "routes.rs", "阅读主题.toml"]);
  await click("#actions [data-act=split]");
  await click('#tabs .tab:has-text("阅读主题")');
  await click("#menus [data-act=view]");
  await click('#popup button:has-text("同一文档")');
  await press("Control+End");
  await page.keyboard.insertText("draft = true");
  await delay(230);
  assert.match(
    await page.locator(".mirror .cm-content").innerText(),
    /draft = true/,
  );
  await click("#actions [data-act=split]");
  console.log("PASS session, mirror");
  const child = await moveOut('#tabs .tab:has-text("阅读主题")');
  assert.deepEqual(await tabs(), ["路线说明.md", "routes.rs"]);
  assert.match(await child.locator(".cm-content").innerText(), /draft = true/);
  assert.equal(await child.locator(".modified").count(), 1);
  await click("#menus [data-act=file]");
  await click('#popup button:has-text("最近打开")');
  await click('#popup button:has-text("阅读主题")');
  await delay(350);
  assert.deepEqual(await tabs(), ["路线说明.md", "routes.rs"]);
  await child.keyboard.press("Control+z");
  await delay(230);
  assert.doesNotMatch(
    await child.locator(".cm-content").innerText(),
    /draft = true/,
  );
  await child.keyboard.press("Control+y");
  await child.keyboard.press("Control+s");
  await delay(650);
  assert.match(readFileSync(c, "utf8"), /draft = true/);
  writeFileSync(c, "[test]\nvalue = 4");
  await child.waitForSelector("#dialog[open]");
  await child.locator("#answers button:first-child").click();
  await delay(280);
  assert.match(await child.locator(".cm-content").innerText(), /value = 4/);
  await child.locator("#system [data-act=quit]").click();
  await delay(550);
  assert.equal(child.isClosed(), true);
  console.log("PASS native detach, undo/redo, save, external monitor, close");
  await press("Control+n");
  await page.keyboard.insertText("未命名草稿 🌾");
  await click("#system [data-act=max]");
  await page.waitForSelector("body.max");
  const draft = await moveOut("#tabs .tab.on", true);
  assert.match(await draft.locator(".cm-content").innerText(), /草稿/);
  await click("#system [data-act=quit]");
  await delay(550);
  assert.equal(app.exitCode, null);
  page = draft;
  await press("Control+w");
  await page.waitForSelector("#dialog[open]");
  await click("#answers button:nth-child(2)");
  await delay(230);
  await quit();
  console.log("PASS untitled tab, main window closed first, discard");
  assert.deepEqual(errors, []);
} catch (e) {
  if (page && !page.isClosed()) {
    console.log((await page.locator("body").innerText()).slice(-500));
    await shot("windows-error");
  }
  throw e;
} finally {
  await browser?.close();
  if (app?.exitCode === null) app.kill();
}
