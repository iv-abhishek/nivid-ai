// The installed app on Windows, from the first start to the Word file. The page is driven through
// the debugging port of WebView2. The check opens it in the registry of the test computer, where only
// an administrator can write. The app itself never opens it.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { chromium } from "playwright-core";
import * as flow from "./flow.mjs";

/** The app, a folder for this test, and the folder where Windows keeps the data of apps. */
const [exe, work, local] = process.argv.slice(2);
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
  const app = spawn(exe, [], { stdio: "ignore" });
  const browser = await until("the window", () => chromium.connectOverCDP(`http://127.0.0.1:${PORT}`).catch(() => null), 60);
  const page = await until("the page", () => browser.contexts()[0]?.pages()[0]);
  page.setDefaultTimeout(20000);
  const asked = [];
  page.on("request", (r) => asked.push(r.url()));
  return { app, page, browser, asked };
}
/** Connections of the app and of the browser part, which runs beside it, to anywhere but this computer. */
function noInternet() {
  const lines = shell(`$ids = @(${one.app.pid}) + @(Get-Process msedgewebview2 -ErrorAction SilentlyContinue | ForEach-Object Id); Get-NetTCPConnection -ErrorAction SilentlyContinue | Where-Object { $_.OwningProcess -in $ids -and $_.RemoteAddress -notin '127.0.0.1','::1','0.0.0.0','::' } | ForEach-Object { "$($_.RemoteAddress) $($_.State)" }`);
  assert.equal(lines, "", "the app has a connection to the internet");
}
/** Nothing that was typed stands readable in the folders of the app. */
async function nothingReadable(words) {
  const folders = [join(local, "com.kennisor.nivid"), join(local, "Nivid storage")];
  assert.ok(existsSync(folders[1]), "the storage is not where it should be");
  // The browser part ends a little later, and holds its files until then.
  await until("the end of the browser part", () => shell(`@(Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -like '*com.kennisor.nivid*' }).Count`) === "0");
  const read = (path) => {
    try {
      return readFileSync(path);
    } catch (e) {
      if (e.code === "ENOENT") return Buffer.alloc(0);
      if (["EBUSY", "EPERM", "EACCES"].includes(e.code)) return null;
      throw e;
    }
  };
  let seen = 0;
  for (const folder of folders.filter((f) => existsSync(f))) {
    for (const f of readdirSync(folder, { recursive: true, withFileTypes: true }).filter((x) => x.isFile())) {
      const path = join(f.parentPath, f.name);
      const bytes = await until(path, () => read(path), 15);
      seen += 1;
      for (const w of words) for (const how of ["utf8", "utf16le"]) assert.ok(!bytes.includes(Buffer.from(w, how)), `${path} holds what was typed`);
    }
  }
  assert.ok(seen > 3);
}
const WINDOW = `Add-Type -Namespace N -Name W -MemberDefinition '[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n); [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);';`;
/** As if the officer clicks on the cross of the window. */
async function close({ app, browser }) {
  const ended = app.exitCode === null ? new Promise((done) => app.once("exit", done)) : null;
  shell(`(Get-Process -Id ${app.pid}).CloseMainWindow()`);
  await Promise.race([ended, pause(15000).then(() => assert.fail("the window did not close"))]);
  await browser.close().catch(() => {});
}

/** The officer fills in the name of the file in the window of Windows, and presses its button. Typed
    keys would get lost while Windows still fills in its own name, so
    each letter goes to the box itself, over the name that is there. */
const inWindow = async (title, file) => {
  let seen = "";
  await until(`the window '${title}'`, () => (seen = fill(title, file)) === "yes").catch((e) => { throw new Error(`${e.message}\n${seen}`); });
};
const fill = (title, file) => shell(`
  Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
  $a = [System.Windows.Automation.AutomationElement]
  $kind = [System.Windows.Automation.ControlType]
  $all = [System.Windows.Automation.Condition]::TrueCondition
  $mine = @($a::RootElement.FindAll('Children', $all) | Where-Object { $_.Current.ProcessId -eq ${one.app.pid} })
  $mine += @($mine | ForEach-Object { $_.FindAll('Children', $all) })
  $w = $mine | Where-Object { $_.Current.Name -eq '${title}' -and $_.Current.ControlType -eq $kind::Window } | Select-Object -First 1
  if (-not $w) { 'No such window. There are:'; $mine | ForEach-Object { "$($_.Current.ControlType.ProgrammaticName) '$($_.Current.Name)' $($_.Current.ClassName)" }; exit }
  $inside = @($w.FindAll('Descendants', $all))
  $name = $inside | Where-Object { $_.Current.ClassName -eq 'Edit' -and $_.Current.AutomationId -in '1001', '1148' } | Select-Object -First 1
  $button = $inside | Where-Object { $_.Current.AutomationId -eq '1' -and $_.Current.ClassName -eq 'Button' } | Select-Object -First 1
  if (-not $name -or -not $button) { 'No box or button. There are:'; $inside | ForEach-Object { "$($_.Current.ControlType.ProgrammaticName) '$($_.Current.Name)' $($_.Current.AutomationId) $($_.Current.ClassName)" }; exit }
  Add-Type -Namespace N -Name M -MemberDefinition '[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr SendMessage(IntPtr h, int what, IntPtr n, IntPtr m); [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr SendMessage(IntPtr h, int what, IntPtr n, System.Text.StringBuilder text); [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, int what, IntPtr n, IntPtr m);'
  $box = [IntPtr]$name.Current.NativeWindowHandle
  $null = [N.M]::SendMessage($box, 0x00B1, [IntPtr]::Zero, [IntPtr](-1))
  foreach ($letter in '${file}'.ToCharArray()) { $null = [N.M]::SendMessage($box, 0x0102, [IntPtr][int]$letter, [IntPtr]1) }
  # Windows can still put in its own name after this one, so it must stay for a moment.
  Start-Sleep -Milliseconds 700
  $now = New-Object System.Text.StringBuilder 1000
  $null = [N.M]::SendMessage($box, 0x000D, [IntPtr]1000, $now)
  if ("$now" -ne '${file}') { "The box has: $now"; exit }
  $null = [N.M]::PostMessage([IntPtr]$button.Current.NativeWindowHandle, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)
  'yes'`);
/** What stands on the screen, also outside the page. */
const desktop = (name) => shell(`Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height; [System.Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); $i.Save('${join(pictures, name)}.png')`);

let one = await start();
try {
  const look = (name) => one.page.screenshot({ path: join(pictures, `${name}.png`) });
  const code = await flow.firstStart(one.page, look);
  noInternet();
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
  await inWindow("Save As", file);
  await until("the Word file", () => existsSync(file));
  await one.page.getByText("The draft is saved here:").waitFor();
  assert.deepEqual(readdirSync(folder), ["draft.docx"]);
  await look("16 saved");
  step("the Word file, through the window of Windows");

  const press = (name) => one.page.getByRole("button", { name, exact: true }).click();
  await flow.paper(one.page, async () => {
    await press("Choose a Word file");
    await inWindow("Open", file);
  }, look);
  const last = join(folder, "final.docx");
  await one.page.locator("li", { hasText: "Final draft" }).getByRole("button", { name: "Save as…" }).click();
  await inWindow("Save As", last);
  await one.page.locator(".notice.good .path", { hasText: "final.docx" }).waitFor();
  assert.ok(existsSync(last));
  step("the Word file comes back, and the final draft is made");

  await flow.versions(one.page, look);
  const kept = join(work, "all.nivid");
  const password = await flow.backup(one.page, async () => {
    await press("Save the backup");
    await inWindow("Save As", kept);
  }, look);
  await flow.restore(one.page, async () => {
    await press("Choose the backup");
    await inWindow("Open", kept);
  }, password, look);
  step("an earlier version, a backup and its restore");

  const handle = shell(`(Get-Process -Id ${one.app.pid}).MainWindowHandle`);
  const small = () => shell(`${WINDOW} [N.W]::IsIconic([IntPtr]${handle})`) === "True";
  shell(`${WINDOW} [N.W]::ShowWindow([IntPtr]${handle}, 6) | Out-Null`);
  assert.ok(small());
  const second = spawn(exe, [], { stdio: "ignore" });
  await until("the end of the second start", () => second.exitCode !== null);
  await until("the first window", () => !small());
  step("a second start only shows the first window");

  noInternet();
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
  const shown = await one.page.content();
  assert.ok(!code.split("-").some((part) => shown.includes(part)));
  await close(one);
  await nothingReadable([password, code, code.replaceAll("-", ""), ...code.match(/.{9}/g), "Department of Examples", "1 Example Road", "onerror=alert", "Typed at the last moment"]);
  step("closed and started again: the last answer is there");
} catch (e) {
  console.error(e);
  try { desktop("99 failed, the screen"); } catch { /* The first fault counts. */ }
  await one.page.screenshot({ path: join(pictures, "99 failed.png") }).catch(() => {});
  one.app.kill();
  process.exit(1);
}
console.log("The installed app works.");
process.exit(0);
