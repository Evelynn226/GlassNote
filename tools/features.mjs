import { chromium } from "playwright-core";
import { spawn, execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, mkdtempSync, writeFileSync } from "node:fs";
import { resolve, join } from "node:path";
import assert from "node:assert/strict";
import { setTimeout as delay } from "node:timers/promises";
mkdirSync(".work", { recursive: true });
const dir = mkdtempSync(resolve(".work/features-"));
const exe = resolve("target/release/GlassNote.exe");
const env = {
  ...process.env,
  LOCALAPPDATA: dir,
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=49368",
};
let app, page, browser;
const file = join(dir, "阅读主题.toml");
const src = [
  "# 林间 · 阅读主题",
  "# 用于长文档与代码阅读",
  "# 修改配置后重新载入即可生效",
  'name = "Forest"',
  'version = "1.0"',
  "",
  "[window]",
  "opacity = 0.86",
  "radius = 12",
  "",
  "[editor]",
  'font = "Consolas"',
  "size = 16",
  "wrap = true",
  'preview = "清晨的阳光越过山脊，穿过云层和松林，洒在湖面上。沿着湖岸的小路向北走，偶尔能听见远处的鸟鸣，风吹过树梢，脚下的落叶沙沙作响。再往前走一段，山谷渐渐开阔起来，湖面上的薄雾也慢慢散去。越过木桥后，沿着岸边的小径继续前行，一片开阔的草地出现在眼前，晨光中还能看见晶莹的露珠。远处的白鹭从芦苇丛中飞起，湖边的木栈道一直延伸到山脚下。沿着长长的林荫道继续前进，可以看见掩映在绿树丛中的白色小屋和一排石凳。天色渐渐明亮起来，整座山谷都醒了。"',
  "",
  "[palette.dark]",
  'background = "#171719"',
  'foreground = "#eeeeed"',
  'accent = "#80e4b4"',
  "",
  "[layout]",
  "padding = 12",
  "line_height = 1.62",
].join("\n");
writeFileSync(file, src);
const inputs = [
  "旅行手记.txt",
  "README.md",
  "main.rs",
  "data.json",
  "settings.ini",
].map((n) => join(dir, n));
for (const f of inputs)
  writeFileSync(
    f,
    f.endsWith(".ini") ? "[Test]\nvalue = 1\n[Other]\nkey = yes" : "GlassNote",
  );
const errors = [];
async function launch(paths) {
  app = spawn(exe, paths, { env, windowsHide: true });
  for (let i = 0; i < 50; i++) {
    try {
      browser = await chromium.connectOverCDP("http://127.0.0.1:49368", {
        timeout: 700,
      });
      break;
    } catch {
      await delay(200);
    }
  }
  assert.ok(browser);
  page = browser.contexts()[0].pages()[0];
  page.setDefaultTimeout(3500);
  page.on("pageerror", (e) => {
    errors.push(e.message);
    console.error(e);
  });
  await page.waitForSelector('.tab.on:has-text("阅读主题")');
  await delay(650);
}
const click = (s) => page.locator(s).click();
const shot = (p) =>
  page.screenshot({ scale: "css", path: ".work/" + p + ".png" });
const press = (s) => page.keyboard.press(s);
const viewport = () => page.evaluate(() => [innerWidth, innerHeight]);
const state = () =>
  JSON.parse(readFileSync(join(dir, "GlassNote/session.json"), "utf8")).window;
async function quit() {
  await click("#system [data-act=quit]");
  for (let i = 0; i < 30 && app.exitCode === null; i++) await delay(120);
  assert.equal(app.exitCode, 0);
  await browser.close();
  browser = null;
  await delay(450);
}
const resize = (w, h) =>
  execFileSync(
    "powershell.exe",
    [
      "-NoProfile",
      "-Command",
      'Add-Type -TypeDefinition \'using System;using System.Runtime.InteropServices;public class WindowSize{[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();[DllImport("user32.dll")]public static extern bool SetWindowPos(IntPtr h,IntPtr z,int x,int y,int w,int ht,uint f);}\'; [WindowSize]::SetProcessDPIAware();$hwnd=(Get-Process -Id ' +
        app.pid +
        ").MainWindowHandle;if(-not [WindowSize]::SetWindowPos($hwnd,[IntPtr]::Zero,0,0," +
        w +
        "," +
        h +
        ",6)){throw 'resize failed'}",
    ],
    { windowsHide: true },
  );
const content = ".cm-editor:visible";
const marks = () =>
  page.evaluate(() =>
    Array.from(document.querySelectorAll(".wrapMarks .cm-line"))
      .filter((l) => l.offsetHeight > 0)
      .map(
        (l) =>
          parseFloat(getComputedStyle(l, "::after").height) /
          parseFloat(getComputedStyle(l).lineHeight),
      )
      .filter((v) => v > 0.5),
  );
try {
  await launch([...inputs, file]);
  await click("#tools [data-act=theme]");
  await press("Alt+z");
  await delay(1550);
  await shot("config");
  assert.equal(await page.locator("#tabs img.docIcon").count(), 6);
  assert.ok(
    await page
      .locator("#tabs img.docIcon")
      .evaluateAll((imgs) => imgs.every((i) => i.naturalWidth === 32)),
  );
  console.log("initial", await viewport(), "arrows", await marks());
  assert.equal(
    await page.locator(".cm-editor:visible .foldMark.open").count(),
    5,
  );
  assert.ok((await marks())[0] > 1.5);
  await page.locator(".cm-editor:visible .foldMark.open").nth(2).click();
  await page.waitForSelector(".cm-editor:visible .cm-foldPlaceholder");
  assert.equal((await marks()).length, 0);
  await shot("folded");
  await press("Control+s");
  await delay(400);
  assert.equal(readFileSync(file, "utf8"), src);
  await click("#menus [data-act=view]");
  await click('#popup button:has-text("全部折叠")');
  assert.equal(
    await page.locator(".cm-editor:visible .cm-foldPlaceholder").count(),
    5,
  );
  await click("#menus [data-act=view]");
  await click('#popup button:has-text("全部展开")');
  assert.equal(
    await page.locator(".cm-editor:visible .cm-foldPlaceholder").count(),
    0,
  );
  await click('.tab:has-text("settings.ini")');
  assert.equal(
    await page.locator(".cm-editor:visible .foldMark.open").count(),
    2,
  );
  await click('.tab:has-text("阅读主题.toml")');
  await click("#menus [data-act=view]");
  await click('#popup button:has-text("显示折叠栏")');
  assert.equal(
    await page.locator(".cm-editor:visible .cm-foldGutter").count(),
    0,
  );
  await click("#menus [data-act=view]");
  await click('#popup button:has-text("显示折叠栏")');
  assert.equal(
    await page.locator(".cm-editor:visible .foldMark.open").count(),
    5,
  );
  await click("#menus [data-act=view]");
  await click('#popup button:has-text("显示自动换行符")');
  assert.equal((await marks()).length, 0);
  await click("#menus [data-act=view]");
  await click('#popup button:has-text("显示自动换行符")');
  console.log("PASS fold, unfold, icon variants, toggles and save unchanged");
  const dpi = await page.evaluate(() => devicePixelRatio);
  resize(Math.round(868 * dpi), Math.round(612 * dpi));
  await delay(600);
  const normal = await viewport();
  console.log("resized", normal, "arrows", await marks());
  assert.ok(normal[0] < 900 && normal[0] > 780);
  assert.ok((await marks())[0] > 2.5);
  await shot("narrow");
  await quit();
  console.log("saved", state());
  await launch([]);
  assert.deepEqual(await viewport(), normal);
  await click("#system [data-act=max]");
  await delay(500);
  const max = await viewport();
  assert.ok(max[0] > normal[0]);
  await quit();
  console.log("maximized", state());
  assert.ok(state().maximized);
  await launch([]);
  assert.deepEqual(await viewport(), max);
  await click("#system [data-act=max]");
  await delay(650);
  assert.deepEqual(await viewport(), normal);
  console.log("PASS restored normal, maximized and unmaximized");
  await quit();
  assert.deepEqual(errors, []);
} catch (e) {
  if (page && !page.isClosed()) {
    console.log((await page.locator("body").innerText()).slice(-360));
    await shot("features-error");
  }
  throw e;
} finally {
  await browser?.close();
  if (app?.exitCode === null) app.kill();
}

