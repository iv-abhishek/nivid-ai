// Every text of the pages stands in the language file, and every text in the file is used.
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { parseAst } from "rolldown/parseAst";

const src = join(import.meta.dirname, "../src");
const texts = JSON.parse(readFileSync(join(src, "text/en.json"), "utf8"));
const files = readdirSync(src, { recursive: true }).filter((f) => /\.tsx?$/.test(f));
/** Attributes that a person sees or hears. */
const SAID = new Set(["title", "alt", "placeholder", "label", "help", "text", "yes", "no", "unit", "aria-label", "aria-description"]);
const letters = /\p{L}/u;

function* nodes(n) {
  if (Array.isArray(n)) for (const x of n) yield* nodes(x);
  else if (n && typeof n === "object") {
    if (n.type) yield n;
    for (const v of Object.values(n)) yield* nodes(v);
  }
}

/** Literal texts in a value that is shown: "a", x ? "a" : "b", `a ${x}`. */
const literal = (n) => {
  if (!n) return [];
  if (n.type === "Literal") return typeof n.value === "string" && letters.test(n.value) ? [n.value] : [];
  if (n.type === "ConditionalExpression") return [...literal(n.consequent), ...literal(n.alternate)];
  if (n.type === "LogicalExpression") return [...literal(n.left), ...literal(n.right)];
  if (n.type === "TemplateLiteral") return n.quasis.map((q) => q.value.cooked).filter((s) => letters.test(s));
  if (n.type === "JSXExpressionContainer") return literal(n.expression);
  return [];
};

const parsed = files.map((f) => ({ f, tree: parseAst(readFileSync(join(src, f), "utf8"), { lang: f.endsWith("x") ? "tsx" : "ts" }) }));

test("no text of a page stands in the program", () => {
  for (const { f, tree } of parsed) {
    for (const n of nodes(tree)) {
      if (n.type === "JSXText") assert.ok(!letters.test(n.value), `${f}: ${n.value.trim()}`);
      if (n.type === "JSXElement" || n.type === "JSXFragment") for (const c of n.children) assert.deepEqual(literal(c), [], f);
      if (n.type === "JSXAttribute" && SAID.has(n.name.name ?? `${n.name.namespace?.name}`)) assert.deepEqual(literal(n.value), [], `${f}: ${n.name.name}`);
    }
  }
});

test("every key has a text, and every text has a use", () => {
  const used = new Set();
  const starts = [];
  for (const { f, tree } of parsed) {
    for (const n of nodes(tree)) {
      if (n.type !== "CallExpression" || !["t", "maybe"].includes(n.callee.name)) continue;
      const key = n.arguments[0];
      if (key.type === "Literal") {
        assert.ok(key.value in texts, `${f}: there is no text '${key.value}'`);
        used.add(key.value);
      } else if (key.type === "TemplateLiteral") {
        starts.push(key.quasis[0].value.cooked);
      } else if (f !== "text/index.ts") assert.fail(`${f}: a key that cannot be checked`);
    }
  }
  const idle = Object.keys(texts).filter((k) => !used.has(k) && !starts.some((s) => k.startsWith(s)));
  assert.deepEqual(idle, [], "texts without a use");
});

test("the texts keep the rules of the project", () => {
  for (const [key, text] of Object.entries(texts)) {
    assert.ok(text.trim() === text && text !== "", key);
    assert.ok(!text.includes("₹"), `${key}: use Rs.`);
  }
});
