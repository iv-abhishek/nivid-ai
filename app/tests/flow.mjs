// The way of an officer through the pages, from the first start to the draft. It is used with the
// pages on their own, and with the installed app on Windows. Every name and figure is made up.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const axe = readFileSync(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8");
export const TITLE = "Chairs <img src=x onerror=alert(1)> & \"tables\"";

export const go = (page, name) => page.getByRole("navigation").getByRole("button", { name }).click();
export const heading = (page, name) => page.getByRole("heading", { level: 1, name }).waitFor();

/** Labels, contrast and roles of the page as it is now, and nothing that is cut off at the side. */
export async function wellMade(page, name) {
  // The policy of the page lets no added script run, so it is evaluated from outside.
  await page.evaluate(axe);
  const found = await page.evaluate(() => window.axe.run(document, { runOnly: ["wcag2a", "wcag2aa", "wcag21aa", "best-practice"], rules: { region: { enabled: false } } }));
  assert.deepEqual(found.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.html.slice(0, 160)).join(" | ")}`), [], name);
  const over = await page.evaluate(() => {
    const wide = document.documentElement.clientWidth;
    if (document.documentElement.scrollWidth <= wide) return [];
    return [...document.querySelectorAll("body *")].filter((e) => e.getBoundingClientRect().right > wide + 1).map((e) => e.outerHTML.slice(0, 160)).slice(-3);
  });
  assert.deepEqual(over, [], `${name}: this stands out at the side`);
}

/** Choices, lists and texts of the questions, by what they say. */
export async function answer(page, question, value) {
  const group = page.getByRole("group", { name: question });
  if (await group.count()) {
    await group.getByLabel(value, { exact: true }).click();
  } else {
    const field = page.getByLabel(question, { exact: true });
    if ((await field.evaluate((e) => e.tagName)) === "SELECT") await field.selectOption({ label: value });
    else {
      await field.fill(value);
      await field.blur();
    }
  }
  const field = page.locator(".field", { hasText: question });
  await field.locator(".state").getByText("Saved.", { exact: true }).waitFor();
  assert.equal(await field.getByRole("alert").count(), 0, `${question} was refused`);
}

/** The first start with the keyboard alone. Gives the recovery code. */
export async function firstStart(page, look = async () => {}) {
  await heading(page, "Welcome to Nivid AI");
  await look("01 first start");
  await tabTo(page, "Show my recovery code");
  await page.keyboard.press("Enter");
  await heading(page, "Your recovery code");
  const parts = await page.locator(".code li").allInnerTexts();
  const code = parts.map((p) => p.trim().split(/\s+/).pop());
  assert.equal(code.length, 8);
  // The picture shows no real code.
  await page.locator(".code li").evaluateAll((all) => all.forEach((li) => (li.lastChild.data = "ABCD")));
  await look("02 recovery code");
  await tabTo(page, "I have written it down");
  await page.keyboard.press("Enter");
  await look("03 confirm the code");
  for (const field of await page.locator("input.code-part").all()) {
    const n = Number((await field.evaluate((e) => e.labels[0].textContent)).match(/\d/)[0]);
    await field.focus();
    await page.keyboard.type(code[n - 1]);
  }
  await page.keyboard.press("Enter");
  await heading(page, "Projects");
  return code.join("-");
}

export async function tabTo(page, name) {
  for (let i = 0; i < 80; i++) {
    await page.keyboard.press("Tab");
    if (await page.evaluate((n) => document.activeElement?.textContent === n, name)) return;
  }
  assert.fail(`the keyboard does not reach '${name}'`);
}

export async function department(page, look = async () => {}, type = "Government department") {
  await go(page, "Department");
  await heading(page, "Department");
  await page.getByLabel("Name of the department or body").fill("Department of Examples");
  await page.getByLabel("Whose purchase rules apply?").selectOption({ label: "Central Government" });
  await page.getByLabel("Type of buyer").selectOption({ label: type });
  await page.getByLabel("Address").fill("1 Example Road, Example Town");
  await page.getByRole("button", { name: "Add an officer" }).click();
  await page.getByLabel("Designation", { exact: true }).fill("Director");
  await page.getByLabel("Signs the document").check();
  await page.getByRole("button", { name: "Save the department" }).click();
  await page.locator(".notice.good").getByText("Saved.", { exact: true }).waitFor();
  await look("05 department");
}

export async function project(page, title = TITLE, look = async () => {}, more = []) {
  if (!(await page.getByRole("heading", { level: 1, name: "Projects" }).count())) await go(page, "Projects");
  await page.getByLabel("Title of the purchase").fill(title);
  await look("04 projects");
  await page.getByRole("button", { name: "Start the project" }).click();
  await heading(page, "Questions");
  // The title is shown as it was typed. It is no program.
  await page.getByRole("heading", { level: 2, name: title, exact: true }).waitFor();
  await answer(page, "What do you need?", "Office chairs for a training hall");
  await answer(page, "What kind of need is it?", "Goods");
  for (const [question, value] of more) await answer(page, question, value);
  await answer(page, "On what date will the purchase or bid start?", "2026-12-30");
  await answer(page, "How many do you need?", "1,200");
  await answer(page, "What is the estimated value, in Rs. crore, with all taxes?", "0.9");
  await answer(page, "Is it available on GeM?", "Yes");
  await look("06 questions");
  await go(page, "Route");
  await heading(page, "Route and document");
  await page.getByText("✓ Chosen").waitFor();
  await look("07 route");
}

export async function item(page, look = async () => {}) {
  await go(page, "Items");
  await heading(page, "Items");
  await page.getByRole("button", { name: "Add an item" }).click();
  await page.getByLabel("Start from the library").selectOption({ label: "Chair for a computer table" });
  await page.getByLabel("Name of the item").fill("Training hall chair");
  await page.getByLabel("Quantity").fill("1200");
  await page.getByRole("button", { name: "Add a line" }).click();
  await page.getByLabel("What", { exact: true }).fill("Colour");
  await page.getByLabel("Value", { exact: true }).fill("Black");
  await look("08 item");
  await page.getByLabel("I have checked these values for this purchase").check();
  await page.getByRole("button", { name: "Save the item" }).click();
  await page.getByText("✓ Values checked").waitFor();
  await look("09 items");
}

export async function blanks(page, look = async () => {}) {
  await go(page, "Answers");
  await heading(page, "Answers");
  await answer(page, "What EMD percentage is asked?", "1");
  await answer(page, "What PBG percentage is asked?", "3");
  await look("10 answers");
  // An answer that is not allowed: the message is at the field, the text stays, the rest too.
  const emd = page.getByLabel("What EMD percentage is asked?", { exact: true });
  await emd.fill("lots");
  await emd.blur();
  await page.getByRole("alert").getByText("Write a number").waitFor();
  assert.equal(await emd.inputValue(), "lots");
  await look("11 refused answer");
  await answer(page, "What EMD percentage is asked?", "2");
}

export async function figures(page, look = async () => {}) {
  await go(page, "Figures");
  await heading(page, "Figures");
  await page.getByText("Not verified yet").first().waitFor();
  await look("12 figures");
}

export async function draft(page, look = async () => {}) {
  await go(page, "Draft");
  await heading(page, "Draft");
  await page.getByRole("heading", { name: /Points in the draft/ }).waitFor();
  await look("13 draft");
}

/** The Word file comes back, and its state is shown. `choose` presses the button, and picks the file. */
export async function paper(page, choose, look = async () => {}) {
  await go(page, "Word files");
  await heading(page, "Word files");
  await choose();
  await page.getByText("Nivid knows this file.").waitFor();
  await page.getByRole("heading", { name: /Still open \([1-9]/ }).waitFor();
  await look("17 word file");
}

/** An answer is changed after the draft was saved, and the version of the draft is taken back. */
export async function versions(page, look = async () => {}) {
  await go(page, "Questions");
  await answer(page, "How many do you need?", "900");
  await go(page, "Earlier versions");
  await heading(page, "Earlier versions");
  await page.getByText("This is the version you work on.").waitFor();
  await look("18 versions");
  await page.getByRole("button", { name: "Go back to this version" }).last().click();
  await page.getByRole("dialog").getByRole("button", { name: "Go back to this version" }).click();
  await page.getByText("You now work with the answers of version 1.").waitFor();
  await go(page, "Questions");
  await page.waitForFunction(() => [...document.querySelectorAll("input")].some((i) => i.value.replace(",", "") === "1200"));
}

/** A backup with a password that Nivid makes. Gives the password. */
export async function backup(page, choose, look = async () => {}) {
  await go(page, "Backup");
  await heading(page, "Backup");
  await choose();
  await page.getByText("The backup is saved.").waitFor();
  const password = (await page.locator(".password").innerText()).trim();
  // The picture shows no real password.
  await page.locator(".password").evaluate((e) => (e.firstChild.data = "ABCD-ABCD-ABCD-ABCD-ABCD-ABCD-ABCD-ABCD"));
  await look("19 backup");
  // Leaving before the password is on paper asks first.
  await go(page, "Projects");
  await page.getByRole("dialog").getByRole("button", { name: "Stay here" }).click();
  await page.getByLabel("I have written it down").check();
  return password;
}

export async function restore(page, choose, password, look = async () => {}) {
  await go(page, "Backup");
  await heading(page, "Backup");
  await choose();
  await page.getByLabel("Password of this backup").fill("not this one");
  await page.getByRole("button", { name: "Restore", exact: true }).click();
  await page.getByRole("alert").waitFor();
  await page.getByLabel("Password of this backup").fill(password);
  await page.getByRole("button", { name: "Restore", exact: true }).click();
  await page.getByText("The backup is restored.").waitFor();
  await look("20 restored");
}

export async function about(page, look = async () => {}) {
  await go(page, "About");
  await heading(page, "About Nivid AI");
  await page.getByText("Show the text: SQLCipher").click();
  await page.locator("pre", { hasText: "Redistribution" }).first().waitFor();
  await look("14 about");
}
