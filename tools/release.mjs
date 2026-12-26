import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import assert from "node:assert/strict";
import { setTimeout as delay } from "node:timers/promises";
fs.mkdirSync(".work", { recursive: true });
const dir = fs.mkdtempSync(path.resolve(".work/test-"));
const exe = path.resolve(process.argv[2] || "target/release/GlassNote.exe");
const env = {
  ...process.env,
  LOCALAPPDATA: dir,
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=49386",
};
const a = path.join(dir, "notes.rs");
fs.writeFileSync(a, 'fn main() {\n    println!("Hello");\n}');
let app, browser, page;
const errors = [];
async function launch(paths) {
  app = spawn(exe, paths, { env, windowsHide: true });
  for (let i = 0; i < 50; i++) {
    try {
      browser = await chromium.connectOverCDP("http://127.0.0.1:49386", {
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

async function quit() {
  await click("#system [data-act=quit]");
  for (let i = 0; i < 30 && app.exitCode === null; i++) await delay(150);
  assert.equal(app.exitCode, 0);
  await browser.close();
  browser = null;
  await delay(380);
}

const size = (id) => page.locator("#" + id).inputValue();
async function limits(id, min, max, initial) {
  const el = page.locator("#" + id);
  assert.equal(await el.inputValue(), initial);
  await el.press("End");
  assert.equal(await el.inputValue(), max);
  await el.press("Home");
  assert.equal(await el.inputValue(), min);
}
try {
  await launch([a]);
  await page.waitForSelector("html:not(.solid)", { timeout: 6000 });
  assert.equal(await page.locator("#engine").count(), 0);
  await click("#menus [data-act=file]");
  assert.match(
    await page.locator("#workspace").evaluate((e) => e.style.clipPath),
    /path/,
  );
  await press("Escape");
  assert.equal(
    await page.locator("#workspace").evaluate((e) => e.style.clipPath),
    "",
  );
  await click("#tools [data-act=settings]");
  assert.match(
    await page.locator("#workspace").evaluate((e) => e.style.clipPath),
    /path/,
  );
  await limits("uiSize", "10", "15", "12");
  await limits("codeSize", "8", "18", "12");
  await limits("spacing", "0", "4", "0");
  await limits("lineHeight", "1.2", "2.4", "1.6");
  await page.locator("#spacing").press("ArrowRight");
  const style = await page.locator(".cm-content").evaluate((el) => {
    let css = getComputedStyle(el);
    return [css.fontSize, css.lineHeight, css.letterSpacing];
  });
  console.log("rendered sizes", style);
  assert.equal(style[0], "8px");
  assert.ok(Math.abs(parseFloat(style[1]) - 9.6) < 0.1);
  assert.equal(style[2], "0.1px");
  await click("#glass");
  await page.waitForSelector("html.solid");
  assert.equal(
    await page.locator("#workspace").evaluate((e) => e.style.clipPath),
    "",
  );
  const t = Date.now();
  await click("#glass");
  await page.waitForSelector("html:not(.solid)", { timeout: 5000 });
  console.log(
    "glass restored within",
    Date.now() - t,
    "ms including input and selector wait",
  );
  await press("Escape");
  await press("Control+0");
  await click("#menus [data-act=help]");
  await click('#popup button:has-text("关于 GlassNote")');
  assert.match(await page.locator(".aboutBrand").innerText(), /0.4.0/);
  await shot("about4");
  await page.waitForFunction(
    () =>
      document.querySelector("#updateMessage").textContent &&
      !document.querySelector("#checkNow").disabled,
    null,
    { timeout: 25000 },
  );
  console.log("auto", await page.locator("#updateMessage").innerText());
  assert.match(
    await page.locator("#updateMessage").innerText(),
    /最新稳定版为|发现新版本/,
  );
  await click("#autoUpdate");
  await click("#checkNow");
  await page.waitForFunction(
    () => !document.querySelector("#checkNow").disabled,
    null,
    { timeout: 25000 },
  );
  console.log("manual", await page.locator("#updateMessage").innerText());
  assert.match(
    await page.locator("#updateMessage").innerText(),
    /最新稳定版为|发现新版本/,
  );
  await press("Escape");
  await quit();
  await launch([]);
  await click("#tools [data-act=settings]");
  assert.equal(await size("codeSize"), "12");
  assert.equal(await size("uiSize"), "10");
  assert.equal(await size("spacing"), "0.1");
  assert.equal(await size("lineHeight"), "1.2");
  assert.equal(await page.locator("#autoUpdate").isChecked(), false);
  await delay(3700);
  assert.equal(await page.locator("#updateMessage").innerText(), "");
  await press("Escape");
  await quit();
  assert.deepEqual(errors, []);
  console.log(
    "PASS version, glass, menus, typography, auto and manual checks, persistence",
  );
} finally {
  await browser?.close();
  if (app?.exitCode === null) app.kill();
}
