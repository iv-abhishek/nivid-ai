import { invoke } from "@tauri-apps/api/core";

export interface Choice { id: string; label: string }
export type Takes = "text" | "number" | "whole" | "yes_no" | "choice" | "after_or_alongside" | "lines" | "numbers" | "many" | "date";
export type Answer = string | string[] | null;

export interface Question { id: string; text: string; help: string | null; choices: Choice[]; takes: Takes; value: Answer; needed: boolean }
export interface Blank {
  slot: string; label: string; question: string; takes: Takes | null; unit: string | null; choices: Choice[]; value: string | null;
  usual: boolean; remembered: boolean;
  ask?: "first" | "this_bid" | "usual"; sections?: string[];
  shown?: string; origin?: string; source?: string | null; verified?: boolean;
}
export interface Elsewhere { slot: string; label: string; question: string; sections: string[]; page: "department" | "items" | "word" }
export interface Finding { rule: string; severity: string; message: string; detail: string; source: string; verified: boolean | null; blocks: boolean }
export interface Route {
  id: string; label: string; status: string; reasons: string[]; conditions: string[]; more_competitive: string | null;
  guidance_only: boolean; exception: boolean; rules: Finding[];
}
export type Compare = "at_least" | "at_most" | "range";
export interface Line { id: string; label: string; suggestion: string | null; words: string | null; value: string | null; unit: string | null; compare: Compare | null; seen: string | null; used: boolean }
export interface Row { label: string; value: string | null; unit: string | null; compare: Compare | null }
export interface Item {
  name: string; quantity: string; unit: string | null; library: string | null; library_name: string | null; library_unit: string | null;
  confirmed: boolean; changed: boolean; one_source: boolean; note: string | null; lines: Line[]; rows: Row[];
}
export interface LibraryItem { id: string; name: string; unit: string; note: string | null; one_source: boolean; lines: Line[] }
export interface Library { groups: { label: string; items: LibraryItem[] }[]; units: string[] }
export interface Figures {
  tier: { id: string; label: string; output: string; pages: [number, number] };
  numbers: { id: string; item: string | null; label: string; ratio: string; value: string; from: string; own: boolean }[];
  to_set: { id: string; label: string; allowed: number[] }[];
  securities: { name: string; words: string; source: string | null; validity: string[]; notes: string[] }[];
  round_down: boolean; findings: Finding[];
}
export interface Project {
  id: string; title: string; department: string | null; problem: string | null; can_draft: boolean; not_covered: string | null; notes: string[];
  questions: Question[];
  route: {
    routes: Route[]; suggested: string | null; chosen: string | null; reset: boolean;
    types: { id: string; label: string; method: string; reason: string }[]; type: string | null;
    documents: { id: string; label: string; note: string | null }[]; findings: Finding[]; notes: string[];
    conflicts: { row: string; against: string }[];
  };
  modules: { id: string; label: string; on: boolean }[];
  items: Item[];
  blanks: { open: Blank[]; done: Blank[]; filled: Blank[]; optional: Blank[]; elsewhere: Elsewhere[] };
  figures: Figures | null;
  blocked: string[] | null;
}
export interface Officer { id?: string; name: string | null; designation: string; office: string | null; signs: boolean }
export interface Profile {
  name: string; rule_set: string; entity_type: string | null; gfr_adoption: { document: string; date: string } | null; under_state_department: boolean | null; state_department: string | null;
  office: string | null; address: string | null; issuing_level: string | null; state: string | null; district: string | null; head_office_city: string | null; principal_place: string | null;
  header: string | null; footer: string | null; watermark: string | null; title_format: string | null; officers: Officer[]; show_officer_names: boolean;
}
export interface Department {
  profile: Profile | null; logo: string | null; missing: string[]; notes: string[]; findings: Finding[];
  usual: { slot: string; label: string; value: string }[]; others: number;
  rule_sets: Choice[]; entity_types: Choice[]; states: string[];
}
export interface Start { state: "new" | "unconfirmed" | "locked" | "broken" | "ready"; message: string | null; folder: string }
export interface Saved { id: string; title: string; changed: string }
/** A Word file that came back, as it is now. */
export interface Point { rule: string; severity: string; message: string; detail: string; source: string; clause: string; status: string; decision: string; reason: string | null; words: string }
export interface Paper {
  file: string; name: string; known: boolean; project: string | null; kind: string | null; types: Choice[]; old_answers: boolean;
  points: Point[]; comments: string[]; changes: { kind: string; words: string }[]; notes: string[]; stops: string[];
}
export interface Version { number: number; saved: string; now: boolean; differs: number }
export interface Backup { file: string; projects: number; profiles: number; records: number; password: string | null }
export interface Restored { projects: number; updated: number; profiles: number; records: number; copies: number; notes: string[] }
export interface About { version: string; rules: { name: string; date: string }[]; licences: string[] }

/** One call after the other: an answer never overtakes the one before it. */
let last: Promise<unknown> = Promise.resolve();

export function call<T>(command: string, args: Record<string, unknown>): Promise<T> {
  const next = last.then(() => invoke<T>(command, args));
  last = next.catch(() => undefined);
  return next;
}

/** Asks the engine. If it refuses, the promise fails with its message, which is for the officer. */
export const ask = <T>(name: string, values: unknown = null): Promise<T> => call<T>("ask", { name, with: values });

/** Done when every call that was started has its answer. */
export async function settled(): Promise<void> {
  let seen;
  do {
    seen = last;
    await seen;
  } while (seen !== last);
  // The fields hear of their own answer just after that.
  await new Promise((done) => setTimeout(done));
}
