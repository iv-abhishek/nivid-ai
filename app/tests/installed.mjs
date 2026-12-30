// The installed app on Windows, from the first start to the Word file. The page is driven through
// the debugging port of WebView2, which is open only for this test.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { chromium } from "playwright-core";
import * as flow from "./flow.mjs";

const [exe, work] = process.argv.slice(2);
const PORT = 9333;
const pictures = join(work, "pictures");
mkdirSync(pictures, { recursive: true });
const pause = (ms) => new Promise((done) => setTimeout(done, ms));
const shell = (script) => execFileSync("powershell", ["-NoProfile", "-Command", script], { encoding: "utf8" }).trim();
async function until(what, check, seconds = 30) {
  for (let i = 0; i < seconds * 4; i++) {
    const found = await check();
    if (found) return found;
    await pause(250);
  }
  assert.fail(`${what}: not in ${seconds} seconds`);
}
const step = (text) => console.log(`- ${text}`);

async function start() {
  const app = spawn(exe, [], { env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}` }, stdio: "ignore" });
  const browser = await until("the window", () => chromium.connectOverCDP(`http://127.0.0.1:${PORT}`).catch(() => null), 60);
  const page = await until("the page", () => browser.contexts()[0]?.pages()[0]);
  page.setDefaultTimeout(20000);
  const asked = [];
  page.on("request", (r) => asked.push(r.url()));
  return { app, page, browser, asked };
}
/** As if the officer clicks on the cross of the window. */
async function close({ app, browser }) {
  const ended = app.exitCode === null ? new Promise((done) => app.once("exit", done)) : null;
  shell(`(Get-Process -Id ${app.pid}).CloseMainWindow()`);
  await Promise.race([ended, pause(15000).then(() => assert.fail("the window did not close"))]);
  await browser.close().catch(() => {});
}

let one = await start();
try {
  const look = (name) => one.page.screenshot({ path: join(pictures, `${name}.png`) });
  const code = await flow.firstStart(one.page, look);
  step("first start, with the keyboard alone");
  await flow.department(one.page, look);
  await flow.project(one.page, flow.TITLE, look);
  await flow.item(one.page, look);
  await flow.blanks(one.page, look);
  await flow.figures(one.page, look);
  await flow.draft(one.page, look);
  step("a project, up to the draft");

  const folder = join(work, "Bid papers");
  mkdirSync(folder);
  const file = join(folder, "draft.docx");
  await one.page.getByRole("button", { name: "Save the Word file" }).click();
  await until("the window for the file", () => shell(`$w = New-Object -ComObject WScript.Shell; if ($w.AppActivate('Save As')) { Start-Sleep -Milliseconds 800; $w.SendKeys('${file}{ENTER}'); 'yes' }`) === "yes");
  await until("the Word file", () => existsSync(file));
  await one.page.getByText("The draft is saved here:").waitFor();
  assert.deepEqual(readdirSync(folder), ["draft.docx"]);
  await look("16 saved");
  step("the Word file, through the window of Windows");

  const second = spawn(exe, [], { stdio: "ignore" });
  await until("the end of the second start", () => second.exitCode !== null);
  step("a second start only shows the first window");

  const lines = shell(`Get-NetTCPConnection -OwningProcess ${one.app.pid} -ErrorAction SilentlyContinue | Where-Object { $_.RemoteAddress -notin '127.0.0.1','::1','0.0.0.0','::' } | ForEach-Object { $_.RemoteAddress }`);
  assert.equal(lines, "", "the app has a connection to the internet");
  assert.deepEqual(one.asked.filter((u) => !/^(https?:\/\/(tauri|ipc)\.localhost|data:)/.test(u)), []);
  step("no call to the internet");

  await flow.go(one.page, "Questions");
  await one.page.getByLabel("What do you need?").fill("Typed at the last moment");
  await close(one);
  one = await start();
  // This Windows account opens the storage without the code.
  await flow.heading(one.page, "Projects");
  await one.page.getByRole("button", { name: "Open", exact: true }).click();
  assert.equal(await one.page.getByLabel("What do you need?").inputValue(), "Typed at the last moment");
  assert.ok(!(await one.page.content()).includes(code));
  await close(one);
  step("closed and started again: the last answer is there");
} catch (e) {
  await one.page.screenshot({ path: join(pictures, "99 failed.png") }).catch(() => {});
  console.error(e);
  one.app.kill();
  process.exit(1);
}
console.log("The installed app works.");
process.exit(0);
