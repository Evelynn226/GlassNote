import { chromium } from "playwright-core";
import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import assert from "node:assert/strict";
import { setTimeout as delay } from "node:timers/promises";
fs.mkdirSync(".work", { recursive: true });
const dir = fs.mkdtempSync(path.resolve(".work/test-"));
const exe = path.resolve("target/release/GlassNote.exe");
const env = {
  ...process.env,
  LOCALAPPDATA: dir,
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=49364",
};
const a = path.join(dir, "旅行手记 示例.txt"),
  b = path.join(dir, "main.rs");
fs.writeFileSync(a, "风从山谷吹来\n\n晨光散落在湖面上。\n");
fs.writeFileSync(
  b,
  '// 计算下一站与起点之间的距离\n#[derive(Debug, Clone)]\nstruct Point {\n    x: f64,\n    y: f64,\n}\n\nimpl Point {\n    fn distance(&self, other: &Point) -> f64 {\n        let dx = self.x - other.x;\n        let dy = self.y - other.y;\n        (dx * dx + dy * dy).sqrt()\n    }\n}\n\nfn main() {\n    let origin = Point { x: 0.0, y: 0.0 };\n    let lake = Point { x: 3.0, y: 4.0 };\n    println!("距离湖边还有 {:.1} 公里", origin.distance(&lake));\n}\n',
);
let app, browser, page;
const errors = [];
async function launch(paths) {
  app = spawn(exe, paths, { env, windowsHide: true });
  for (let i = 0; i < 50; i++) {
    try {
      browser = await chromium.connectOverCDP("http://127.0.0.1:49364", {
        timeout: 700,
      });
      break;
    } catch {
      await delay(200);
    }
  }
  assert.ok(browser);
  page = browser.contexts()[0].pages()[0];
  page.setDefaultTimeout(3800);
  page.on("pageerror", (e) => {
    errors.push(e.message);
    console.error(e);
  });
  await page.waitForSelector("#tabs .tab");
}
const click = (s) => page.locator(s).click();
const shot = (p) =>
  page.screenshot({ scale: "css", path: ".work/" + p + ".png" });
const press = (s) => page.keyboard.press(s);
const text = () => page.locator(".cm-editor:visible .cm-content").innerText();
async function quit() {
  await click("#system [data-act=quit]");
  for (let i = 0; i < 30 && app.exitCode === null; i++) await delay(150);
  assert.equal(app.exitCode, 0);
  await browser.close();
  browser = null;
  await delay(380);
}
try {
  await launch([a]);
  await click("#menus [data-act=edit]");
  await click('#popup button:has-text("清除空行")');
  await delay(150);
  assert.equal((await text()).includes("\n\n"), false);
  await press("Control+z");
  await delay(150);
  assert.ok((await text()).includes("\n\n"));
  await press("Control+y");
  await press("Control+s");
  await delay(550);
  assert.equal(fs.readFileSync(a, "utf8"), "风从山谷吹来\n晨光散落在湖面上。");
  console.log("PASS cleanup / undo / redo / save");
  await click("#info [data-act=encoding]");
  await click(
    '#popup button:text-is("UTF-8 BOM"),#popup button:has(span:text-is("UTF-8 BOM"))',
  );
  await press("Control+s");
  await delay(600);
  assert.ok(fs.readFileSync(a, "utf8").startsWith("\ufeff"));
  console.log("PASS encoding conversion");
  assert.equal(
    spawnSync(exe, [b], { env, windowsHide: true, timeout: 3500 }).status,
    0,
  );
  await page.waitForSelector("#tabs .tab:nth-child(3)");
  await delay(500);
  assert.equal(await page.locator("[data-act=language]").innerText(), "Rust");
  assert.ok(
    (await page.locator(".cm-editor:visible .cm-line span").count()) > 20,
  );
  await click("#tools [data-act=theme]");
  await delay(450);
  await shot("rust");
  console.log("PASS instance forwarding / highlighting / dark mode");
  await click("#info [data-act=language]");
  const langs = await page.locator("#popup button span").allTextContents();
  assert.equal(langs.length, 25);
  await press("Escape");
  for (const language of [...langs, "Rust"]) {
    await click("#info [data-act=language]");
    await page
      .locator("#popup button")
      .filter({ has: page.getByText(language, { exact: true }) })
      .click();
    await delay(40);
    assert.equal(
      await page.locator("#info [data-act=language]").innerText(),
      language,
    );
  }
  console.log("PASS all 24 language modes + plain text");
  await press("Control+h");
  await delay(150);
  await shot("find");
  assert.ok(
    await page.locator(".cm-editor:visible input[name=replace]").isVisible(),
  );
  await page.locator(".cm-editor:visible input[name=search]").fill("Point");
  await page.locator(".cm-editor:visible input[name=replace]").fill("Station");
  await click(".cm-editor:visible button[name=replaceAll]");
  await press("Escape");
  assert.ok((await text()).includes("struct Station"));
  await press("Control+z");
  assert.ok((await text()).includes("struct Point"));
  await press("Alt+z");
  await page.waitForSelector(".cm-editor:visible .cm-lineWrapping");
  await click("#menus [data-act=view]");
  await click('#popup button:has-text("只读模式")');
  await page.waitForSelector(".cm-editor:visible [contenteditable=false]");
  await click("#info [data-act=lock]");
  console.log("PASS replace all / wrap / read only");
  await click("#tools [data-act=settings]");
  await delay(300);
  const nf = await page.locator("#codeFont option").count();
  assert.ok(nf > 5);
  await page.locator("#frost").press("Home");
  await page.locator("#codeSize").press("ArrowRight");
  await page.locator("#uiSize").press("ArrowRight");
  console.log(
    "Settings:",
    nf,
    "fonts",
    await page.locator("#glassStatus").innerText(),
  );
  await press("Escape");
  fs.writeFileSync(a, "外部改写\n");
  await page.waitForSelector("#dialog[open]");
  assert.ok((await page.locator("#dialog p").innerText()).includes("旅行手记"));
  await click("#answers button:first-child");
  await delay(250);
  await click('.tab:has-text("旅行手记")');
  assert.ok((await text()).includes("外部改写"));
  await press("Control+End");
  await page.keyboard.insertText("本地新编辑");
  fs.writeFileSync(a, "外部二次改写");
  await page.waitForSelector("#dialog[open]");
  await click("#answers button:last-child");
  await press("Control+s");
  await page.waitForSelector('#dialog[open] h3:has-text("磁盘版本")');
  await click("#answers button:last-child");
  assert.equal(fs.readFileSync(a, "utf8"), "外部二次改写");
  assert.ok((await text()).includes("本地新编辑"));
  await press("F5");
  await page.waitForSelector("#dialog[open]");
  await click("#answers button:first-child");
  await delay(300);
  assert.ok((await text()).includes("外部二次改写"));
  console.log("PASS external update / conflict / reload");
  await quit();
  const store = JSON.parse(
    fs.readFileSync(path.join(dir, "GlassNote/session.json"), "utf8"),
  );
  assert.equal(store.tabs.length, 2);
  assert.equal(store.recent.length, 2);
  assert.equal(store.settings.frost, 0);
  assert.equal(store.settings.codeSize, 13);
  assert.equal(store.settings.uiSize, 13);
  await launch([]);
  await page.waitForSelector("#tabs .tab:nth-child(3)");
  await delay(340);
  assert.ok((await text()).includes("外部二次改写"));
  assert.ok(await page.locator("html.dark").count());
  await click("#tabs [data-act=home]");
  await shot("recent");
  console.log("PASS history / session / preferences");
  await click("#tools [data-act=settings]");
  await click("#restore");
  await click("#remember");
  await press("Escape");
  await press("Control+n");
  await page.keyboard.insertText("新的草稿");
  await press("Control+w");
  await page.waitForSelector("#dialog[open]");
  await click("#answers button:last-child");
  assert.ok((await text()).includes("新的草稿"));
  await press("Control+w");
  await page.waitForSelector("#dialog[open]");
  await click("#answers button:nth-child(2)");
  await quit();
  const end = JSON.parse(
    fs.readFileSync(path.join(dir, "GlassNote/session.json"), "utf8"),
  );
  assert.equal(end.tabs.length, 0);
  assert.equal(end.recent.length, 0);
  console.log("PASS disable history and session / cancel and discard draft");
  assert.deepEqual(errors, []);
} catch (e) {
  if (page && !page.isClosed()) {
    console.log((await page.locator("body").innerText()).slice(-500));
    await shot("failure");
  }
  throw e;
} finally {
  await browser?.close();
  if (app?.exitCode === null) app.kill();
}

