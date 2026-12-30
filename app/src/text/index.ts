import en from "./en.json";

export type Key = keyof typeof en;

/** A text of the pages. Every text stands in the file of its language, so that another language is one more file. */
export function t(key: Key, fill: Record<string, string | number> = {}): string {
  return en[key].replace(/\{(\w+)\}/g, (all, name: string) => String(fill[name] ?? all));
}

/** For keys that are put together. Null: there is no such text. */
export function maybe(key: string): string | null {
  return key in en ? en[key as Key] : null;
}
