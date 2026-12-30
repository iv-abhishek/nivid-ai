// The pages in a browser, with the real engine behind them. Only the window itself is replaced.
// Before: npm run build, and the example "desk" of the engine. PICTURES=folder keeps a picture of each page.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, existsSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, normalize } from "node:path";
import { createInterface } from "node:readline";
import { after, before, describe, test } from "node:test";
import { chromium } from "playwright-core";
import * as flow from "./flow.mjs";

const app = join(import.meta.dirname, "..");
const policy = JSON.parse(readFileSync(join(app, "src-tauri/tauri.conf.json"), "utf8")).app.security.csp;
const engine = process.env.NIVID_DESK ?? join(app, "../engine/target/debug/examples/desk");
const pictures = process.env.PICTURES;
const KINDS = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css" };
let server, browser, address;
let gone = false;
/** The engines that still run. One is left over if a test fails. */
const running = new Set();

before(async () => {
  server = createServer((ask, give) => {
    // Only a browser asks for this. The window of the app has its own icon.
    if (ask.url === "/favicon.ico") return give.writeHead(204).end();
    const file = join(app, "dist", normalize(ask.url === "/" ? "/index.html" : ask.url));
    if (!existsSync(file)) return give.writeHead(404).end();
    give.writeHead(200, { "content-type": KINDS[extname(file)] ?? "application/octet-stream", "content-security-policy": policy }).end(readFileSync(file));
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  address = `http://127.0.0.1:${server.address().port}/`;
  browser = await chromium.launch({ channel: process.env.BROWSER ?? "chrome" });
});
after(async () => {
  running.forEach((desk) => desk.kill());
  await browser?.close();
  server?.closeAllConnections();
  server?.close();
});

/** One start of the app on a storage. */
async function start(folder, { width = 1100, height = 760 } = {}) {
  const desk = spawn(engine, [folder], { stdio: ["pipe", "pipe", "inherit"] });
  running.add(desk);
  desk.once("exit", () => running.delete(desk));
  const lines = createInterface({ input: desk.stdout })[Symbol.asyncIterator]();
  let last = Promise.resolve();
  const ask = (name, values) => (last = last.then(async () => {
    desk.stdin.write(`${JSON.stringify({ name, with: values })}\n`);
    return JSON.parse((await lines.next()).value);
  }));
  const context = await browser.newContext({ viewport: { width, height }, timezoneId: "Asia/Kolkata" });
  const page = await context.newPage();
  page.setDefaultTimeout(8000);
  const wrong = [];
  const asked = [];
  let closed = false;
  page.on("pageerror", (e) => wrong.push(String(e)));
  page.on("console", (m) => { if (m.type() === "error") wrong.push(m.text()); });
  page.on("dialog", (d) => { wrong.push(`a program ran: ${d.message()}`); void d.dismiss(); });
  page.on("request", (r) => asked.push(r.url()));
  await page.exposeFunction("nividCall", async (command, args) => {
    if (command === "ask") return ask(args.name, args.with);
    if (command === "save_word") return ask("save_word", { to: join(folder, "..", gone ? "no such folder" : "", "draft.docx") });
    if (command === "close") { if (!args.stay) closed = true; return { ok: null }; }
    return { ok: command.startsWith("plugin:event|") ? 1 : null };
  });
  await page.addInitScript(() => {
    const kept = new Map();
    window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
    window.__TAURI_INTERNALS__ = {
      transformCallback(f) { const id = kept.size + 1; kept.set(id, f); return id; },
      async invoke(command, args) {
        if (command === "plugin:event|listen") window.nividEvent = (payload) => kept.get(args.handler)({ event: args.event, id: 1, payload });
        const answer = await window.nividCall(command, JSON.parse(JSON.stringify(args ?? {})));
        if (answer.error !== undefined) throw answer.error;
        return answer.ok;
      },
    };
  });
  await page.goto(address);
  const end = async () => {
    assert.deepEqual(wrong, []);
    assert.deepEqual(asked.filter((u) => !u.startsWith(address) && !u.startsWith("data:")), [], "the page asked for something outside");
    await context.close();
    desk.stdin.end();
    await new Promise((done) => (desk.exitCode === null ? desk.once("exit", done) : done()));
  };
  return { page, end, close: () => page.evaluate(() => window.nividEvent(null)), closed: () => closed };
}

const folder = () => join(mkdtempSync(join(tmpdir(), "nivid pages ")), "store");

describe("the pages", { concurrency: true }, () => {
test("from the first start to the draft", { timeout: 90000 }, async () => {
  const store = folder();
  const { page, end } = await start(store);
  const look = async (name) => {
    await flow.wellMade(page, name);
    if (pictures) {
      mkdirSync(pictures, { recursive: true });
      await page.screenshot({ path: join(pictures, `${name}.png`), fullPage: true });
    }
  };
  await flow.firstStart(page, look);
  await flow.department(page, look);
  await flow.project(page, flow.TITLE, look);
  await flow.item(page, look);
  await flow.blanks(page, look);
  await flow.figures(page, look);
  await flow.draft(page, look);
  await page.getByRole("button", { name: "Save the Word file" }).click();
  await page.getByText("The draft is saved here:").waitFor();
  assert.ok(existsSync(join(store, "..", "draft.docx")));
  // A second time, into a folder that is gone.
  gone = true;
  await page.getByRole("button", { name: "Save the Word file" }).click();
  await page.getByRole("alert").getByText("is not there").waitFor();
  gone = false;
  await flow.about(page, look);
  await end();
});

test("large text, and a small window", { timeout: 90000 }, async () => {
  const store = folder();
  const { page, end } = await start(store);
  await flow.firstStart(page);
  await flow.department(page);
  await flow.project(page, "Office chairs");
  await flow.item(page);
  await page.getByLabel("Text size").selectOption("200");
  for (const [width, height] of [[1100, 760], [480, 600]]) {
    await page.setViewportSize({ width, height });
    for (const name of ["Projects", "Department", "About", "Questions", "Route", "Items", "Answers", "Figures", "Draft"]) {
      await flow.go(page, name);
      await page.getByRole("heading", { level: 1 }).waitFor();
      await flow.wellMade(page, `${name} at ${width}`);
      if (pictures && name === "Questions") await page.screenshot({ path: join(pictures, `15 large text ${width}.png`) });
    }
  }
  await end();
});

test("closing the window saves the field, and asks about a form", { timeout: 60000 }, async () => {
  const store = folder();
  let app = await start(store);
  const code = await flow.firstStart(app.page);
  await flow.department(app.page);
  await flow.project(app.page, "Office chairs");
  await flow.go(app.page, "Questions");
  await app.page.getByLabel("What do you need?").fill("Chairs, typed at the last moment");
  await app.close();
  await app.page.waitForTimeout(300);
  assert.ok(app.closed());
  await app.end();
  // On this computer no account opens the storage, so the next start asks for the code.
  app = await start(store);
  const { page } = app;
  await flow.heading(page, "The storage needs the recovery code");
  await flow.wellMade(page, "locked");
  await page.getByLabel("Recovery code").fill("AAAA-BBBB");
  await page.getByRole("button", { name: "Open the storage" }).click();
  await page.getByRole("alert").waitFor();
  await page.getByLabel("Recovery code").fill(code);
  await page.getByRole("button", { name: "Open the storage" }).click();
  await page.getByRole("button", { name: "Open", exact: true }).click();
  assert.equal(await page.getByLabel("What do you need?").inputValue(), "Chairs, typed at the last moment");
  await flow.go(page, "Department");
  await page.getByLabel("Address").fill("2 Example Road");
  await app.close();
  await page.getByRole("dialog").getByText("Not everything is saved").waitFor();
  assert.ok(!app.closed());
  await flow.wellMade(page, "question");
  await page.keyboard.press("Enter");
  assert.equal(await page.getByLabel("Address").inputValue(), "2 Example Road");
  await flow.go(page, "Projects");
  await page.getByRole("button", { name: "Leave without saving" }).click();
  await page.getByRole("button", { name: "Delete" }).click();
  await page.getByRole("button", { name: "Delete the project" }).click();
  await page.getByText("There is no project yet.").waitFor();
  await app.end();
});

test("what is typed is never lost without a word", { timeout: 60000 }, async () => {
  const { page, end, close, closed } = await start(folder());
  await flow.firstStart(page);
  await flow.department(page);
  // A double click starts one project only.
  await flow.go(page, "Projects");
  await page.getByLabel("Title of the purchase").fill("Office chairs");
  await page.getByRole("button", { name: "Start the project" }).dblclick();
  await flow.heading(page, "Questions");
  await flow.go(page, "Projects");
  await flow.heading(page, "Projects");
  assert.equal(await page.getByRole("button", { name: "Open", exact: true }).count(), 1);
  await flow.project(page, "Tables");
  await flow.go(page, "Questions");

  // A date that is not complete never takes the saved one away.
  const date = page.getByLabel("On what date will the purchase or bid start?");
  await date.focus();
  await page.keyboard.press("Backspace");
  await date.blur();
  await page.getByRole("alert").getByText("not a complete date").waitFor();
  await flow.go(page, "Route");
  await page.getByRole("button", { name: "Leave without saving" }).click();
  await page.getByText("✓ Chosen").waitFor();
  await flow.go(page, "Questions");
  assert.equal(await date.inputValue(), "2026-12-30");

  // Going on with typing while the answer is saved.
  const what = page.getByLabel("What do you need?");
  await what.fill("Desks");
  await what.press("Enter");
  await what.pressSequentially(" and benches");
  await what.blur();
  await page.locator(".field", { hasText: "What do you need?" }).locator(".state").getByText("Saved.", { exact: true }).waitFor();
  assert.equal(await what.inputValue(), "Desks and benches");

  // A ratio that is taken out is the usual one again.
  await flow.go(page, "Figures");
  const ratio = page.getByRole("textbox", { name: /^Ratio for/ }).first();
  const usual = await ratio.inputValue();
  await ratio.fill("");
  await ratio.blur();
  await page.waitForFunction((v) => document.querySelector("td input").value === v, usual);
  assert.notEqual(usual, "");

  // Quick ticks all count.
  await flow.go(page, "Route");
  await flow.heading(page, "Route and document");
  await page.evaluate(() => [...document.querySelectorAll("input[type=checkbox]")].slice(0, 3).forEach((c) => c.click()));
  await page.waitForFunction(() => document.querySelectorAll("input[type=checkbox]:checked").length === 3);

  // A refused answer keeps the window open.
  await flow.go(page, "Questions");
  await page.getByLabel("How many do you need?").fill("12 dozen");
  await close();
  const asks = page.getByRole("dialog");
  await asks.getByText("Not everything is saved").waitFor();
  await page.keyboard.press("Escape");
  await asks.waitFor({ state: "detached" });
  await page.getByRole("alert").waitFor();
  assert.ok(!closed());
  await flow.answer(page, "How many do you need?", "144");

  // The form of an item: leaving to the same page asks, and then the form is gone.
  await flow.go(page, "Items");
  await page.getByRole("button", { name: "Add an item" }).click();
  await flow.heading(page, "Add an item");
  assert.equal(await page.evaluate(() => document.activeElement.textContent), "Add an item");
  await page.getByLabel("Name of the item").fill("Table");
  await flow.go(page, "Items");
  await page.getByRole("button", { name: "Leave without saving" }).click();
  await flow.heading(page, "Items");
  await end();
});

test("a department that does not fit the project can be corrected on the page", { timeout: 60000 }, async () => {
  const { page, end } = await start(folder());
  await flow.firstStart(page);
  await flow.project(page, "Office chairs", undefined, [["Whose purchase rules apply?", "Central Government"], ["What kind of buyer is it?", "Government department"]]);
  await flow.department(page, undefined, "State or central PSU or company");
  await flow.go(page, "Questions");
  await page.getByRole("alert").waitFor();
  await flow.answer(page, "What kind of buyer is it?", "State or central PSU or company");
  assert.equal(await page.getByRole("alert").count(), 0);
  await end();
});
});
