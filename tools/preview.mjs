import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import { mkdirSync } from "node:fs";
import path from "node:path";
import { setTimeout as delay } from "node:timers/promises";
const dir = path.resolve(".work/preview");
mkdirSync(dir, { recursive: true });
const app = spawn(path.resolve("target/release/GlassNote.exe"), [], {
  env: {
    ...process.env,
    LOCALAPPDATA: dir,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=49362",
  },
  windowsHide: true,
});
let browser;
try {
  for (let i = 0; i < 45; i++) {
    try {
      browser = await chromium.connectOverCDP("http://127.0.0.1:49362", {
        timeout: 600,
      });
      break;
    } catch {
      await delay(200);
    }
  }
  if (!browser) throw Error("webview not found");
  const page = browser.contexts()[0].pages()[0];
  page.on("pageerror", console.log);
  await delay(2100);
  console.log(
    page.url().slice(0, 80),
    await page.locator("body").innerText(),
    await page.evaluate(() => typeof window.receive),
  );
  await page.screenshot({ scale: "css", path: ".work/home.png" });
  await page.locator('#tools [data-act="settings"]').click({ timeout: 2300 });
  await delay(260);
  await page.screenshot({ scale: "css", path: ".work/settings.png" });
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+n");
  await delay(250);
  await page.keyboard.insertText("风从山谷吹来\n\nHello World!");
  await delay(260);
  console.log(await page.locator("body").innerText());
  await page.screenshot({ scale: "css", path: ".work/new.png" });
} finally {
  await browser?.close();
  app.kill();
}
