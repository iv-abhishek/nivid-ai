import { type ReactNode, useEffect, useId, useRef, useState } from "react";
import type { Answer, Choice, Finding, Takes } from "./engine";
import { maybe, t } from "./text";

export const said = (e: unknown): string => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));

/** The storage keeps the time in UTC. */
export const when = (utc: string): string => new Date(`${utc.replace(" ", "T")}Z`).toLocaleString("en-IN", { dateStyle: "medium", timeStyle: "short" });

/** A message that needs attention. The word or sign in front says so, not only the colour. */
export function Notice({ kind = "info", children }: { kind?: "info" | "error" | "good"; children: ReactNode }) {
  const sign = { info: "i", error: "!", good: "✓" }[kind];
  return (
    <div className={`notice ${kind}`} role={kind === "error" ? "alert" : "status"}>
      <span className="sign" aria-hidden="true">{sign}</span>
      <div className="lines">{children}</div>
    </div>
  );
}

export function Notes({ list }: { list: string[] }) {
  return list.length === 0 ? null : <ul className="notes">{list.map((n, i) => <li key={i}>{n}</li>)}</ul>;
}

export function Findings({ list }: { list: Finding[] }) {
  return (
    <ul className="findings">
      {list.map((f, n) => (
        <li key={`${f.rule} ${n}`} className={`finding ${f.severity}`}>
          <p>
            <strong className="severity">{maybe(`severity.${f.severity}`) ?? f.severity}</strong> <span>{f.message}</span>
          </p>
          {f.detail && <p className="detail">{f.detail}</p>}
          <p className="small">
            {t("source", { source: f.source })} · {f.rule}
            {f.blocks && <> · {t("finding.blocks")}</>}
          </p>
        </li>
      ))}
    </ul>
  );
}

/** The heading of a page or of a step. The keyboard and a screen reader start there. */
export function Title({ children }: { children: ReactNode }) {
  const head = useRef<HTMLHeadingElement>(null);
  useEffect(() => head.current?.focus(), []);
  return <h1 ref={head} tabIndex={-1}>{children}</h1>;
}

/** After the thing with the focus is gone, for example a deleted project. */
export const toTitle = (): void => document.querySelector("h1")?.focus();

/** A question before something is lost. The keyboard starts on the harmless button, and Escape means no. */
export function Confirm({ title, text, yes, no = t("cancel"), onYes, onNo }: { title: string; text: string; yes: string; no?: string; onYes: () => void; onNo: () => void }) {
  const box = useRef<HTMLDialogElement>(null);
  const id = useId();
  useEffect(() => {
    const before = document.activeElement;
    box.current?.showModal();
    return () => {
      if (before instanceof HTMLElement && before.isConnected) before.focus();
    };
  }, []);
  return (
    <dialog ref={box} aria-labelledby={`${id}t`} aria-describedby={`${id}d`} onCancel={(e) => { e.preventDefault(); onNo(); }}>
      <h2 id={`${id}t`}>{title}</h2>
      <p id={`${id}d`}>{text}</p>
      <div className="row">
        <button type="button" autoFocus onClick={onNo}>{no}</button>
        <button type="button" className="danger" onClick={onYes}>{yes}</button>
      </div>
    </dialog>
  );
}

const YES_NO = (): Choice[] => [{ id: "yes", label: t("yes") }, { id: "no", label: t("no") }];
/** What the engine calls yes and no in a blank, and what the page shows. */
const plain = (v: Answer): Answer => (v === "true" ? "yes" : v === "false" ? "no" : v);
const same = (a: Answer, b: Answer): boolean => JSON.stringify(a ?? "") === JSON.stringify(b ?? "");

/** The fields with a text that is not saved, because it was refused or because it is still typed. */
const unsaved = new Set<string>();
export const allSaved = (): boolean => unsaved.size === 0;

export interface FieldProps {
  label: string; help?: string | null | undefined; takes: Takes; choices?: Choice[]; unit?: string | null; value: Answer;
  /** Saves the answer. If it fails, the text stays in the field with the message. */
  onSave: (value: Answer) => Promise<unknown>;
  children?: ReactNode;
}

/** One question whose answer is saved at once: a choice when it is made, a text when the officer leaves the field. */
export function Field({ label, help, takes, choices = [], unit, value, onSave, children }: FieldProps) {
  const id = useId();
  const kept = plain(value);
  const [typed, setTyped] = useState<Answer>(kept);
  const [error, setError] = useState<string | null>(null);
  const [state, setState] = useState<"" | "saving" | "saved">("");
  // What the field holds now, what was last sent or taken over, and what the engine last gave.
  const now = useRef<Answer>(kept);
  const sent = useRef<Answer>(kept);
  const given = useRef<Answer>(kept);
  const there = useRef(false);
  const mark = (open: boolean) => { if (open && there.current) unsaved.add(id); else unsaved.delete(id); };
  useEffect(() => {
    there.current = true;
    return () => {
      there.current = false;
      unsaved.delete(id);
    };
  }, [id]);
  // The engine can change an answer, for example when another one no longer fits. It never
  // replaces what the officer has typed since.
  useEffect(() => {
    // While a save runs, the value can still be that of the answer before.
    if (state === "saving") return;
    // After a save the field shows what counts now: a ratio that was taken out is the usual one again.
    if (same(given.current, kept) && (state !== "saved" || same(now.current, kept))) return;
    given.current = kept;
    if (!same(now.current, sent.current)) return;
    now.current = sent.current = kept;
    setTyped(kept);
    setError(null);
    unsaved.delete(id);
  }, [kept, state, id]);

  const type = (v: Answer) => {
    now.current = v;
    setTyped(v);
    setState("");
    mark(!same(v, sent.current));
  };
  const save = async (v: Answer) => {
    if (same(v, sent.current) && error === null) return;
    sent.current = v;
    setState("saving");
    try {
      await onSave(v === "" ? null : v);
      if (!same(sent.current, v)) return;
      setError(null);
      setState("saved");
      mark(!same(now.current, v));
    } catch (e) {
      if (!same(sent.current, v)) return;
      setError(said(e));
      setState("");
      mark(true);
    }
  };
  const choose = (v: Answer) => {
    type(v);
    void save(v);
  };
  /** The officer leaves the field. A date that is not complete has no value at all, so it must not count as "taken back". */
  const leave = (at: HTMLInputElement | HTMLTextAreaElement) => {
    if (!at.validity.badInput) return void save(at.value);
    setError(t("date.wrong"));
    setState("");
    mark(true);
  };
  const told = `${help ? `${id}h ` : ""}${error ? `${id}e` : ""}`.trim() || undefined;
  const common = { "aria-describedby": told, "aria-invalid": error !== null };
  const text = typeof typed === "string" ? typed : "";
  const options = takes === "yes_no" && choices.length === 0 ? YES_NO() : choices.map((c) => ({ ...c, id: String(plain(c.id)) }));
  // Yes stands before no, everywhere.
  if (takes === "yes_no") options.sort((a, b) => b.id.localeCompare(a.id));
  const listed = takes === "yes_no" || takes === "choice" || takes === "after_or_alongside" || takes === "many";

  let control: ReactNode;
  if (listed && takes !== "many" && options.length > 5) {
    control = (
      <select id={id} value={text} onChange={(e) => choose(e.target.value)} {...common}>
        <option value="">{t("choose")}</option>
        {options.map((c) => <option key={c.id} value={c.id}>{c.label}</option>)}
      </select>
    );
  } else if (listed) {
    const many = takes === "many";
    const chosen = Array.isArray(typed) ? typed : [];
    control = (
      <div className="choices">
        {options.map((c) => (
          <label key={c.id} className="choice">
            <input
              type={many ? "checkbox" : "radio"} name={id}
              checked={many ? chosen.includes(c.id) : text === c.id}
              onChange={(e) => choose(many ? (e.target.checked ? [...chosen, c.id] : chosen.filter((x) => x !== c.id)) : c.id)}
            />
            {c.label}
          </label>
        ))}
        {many && (
          <label className="choice">
            <input type="checkbox" checked={typed !== null && chosen.length === 0} onChange={(e) => choose(e.target.checked ? [] : null)} />
            {t("none_of_these")}
          </label>
        )}
        {!many && text !== "" && (
          <button type="button" className="quiet" onClick={(e) => { e.currentTarget.parentElement?.querySelector("input")?.focus(); choose(null); }}>{t("clear")}</button>
        )}
      </div>
    );
  } else if (takes === "lines" || takes === "numbers") {
    control = <textarea id={id} rows={3} value={text} onChange={(e) => type(e.target.value)} onBlur={(e) => leave(e.currentTarget)} {...common} />;
  } else {
    control = (
      <span className="with-unit">
        <input
          id={id} type={takes === "date" ? "date" : "text"} inputMode={takes === "number" || takes === "whole" ? "decimal" : undefined}
          className={takes === "text" ? "wide" : ""} value={text} autoComplete="off" spellCheck={takes === "text"}
          onChange={(e) => type(e.target.value)} onBlur={(e) => leave(e.currentTarget)} onKeyDown={(e) => { if (e.key === "Enter") leave(e.currentTarget); }} {...common}
        />
        {unit && <span className="unit">{unit}</span>}
      </span>
    );
  }
  const status = <span className="state" role="status">{state === "saving" ? t("saving") : state === "saved" ? t("saved") : ""}</span>;
  const after = (
    <>
      {help && <p className="small" id={`${id}h`}>{help}</p>}
      {error && <p className="error lines" id={`${id}e`} role="alert"><strong>{t("error")}</strong> {error}</p>}
      {children}
    </>
  );
  return listed && options.length <= 5 || takes === "many" ? (
    <fieldset className="field" aria-describedby={told}>
      <legend>{label} {status}</legend>
      {control}
      {after}
    </fieldset>
  ) : (
    <div className="field">
      <label htmlFor={id}>{label}</label> {status}
      {control}
      {after}
    </div>
  );
}

/** A field of a form that has its own button to save. */
export function Input({ label, help, value, onChange, choices, many, date, secret }: { label: string; help?: string; value: string | null; onChange: (v: string) => void; choices?: Choice[]; many?: boolean; date?: boolean; secret?: boolean }) {
  const id = useId();
  const common = { id, value: value ?? "", "aria-describedby": help ? `${id}h` : undefined };
  return (
    <div className="field">
      <label htmlFor={id}>{label}</label>
      {choices ? (
        <select {...common} onChange={(e) => onChange(e.target.value)}>
          <option value="">{t("choose")}</option>
          {choices.map((c) => <option key={c.id} value={c.id}>{c.label}</option>)}
        </select>
      ) : many ? (
        <textarea rows={3} {...common} onChange={(e) => onChange(e.target.value)} />
      ) : (
        <input type={secret ? "password" : date ? "date" : "text"} className={date ? "" : "wide"} autoComplete={secret ? "new-password" : "off"} {...common} onChange={(e) => onChange(e.target.value)} />
      )}
      {help && <p className="small" id={`${id}h`}>{help}</p>}
    </div>
  );
}

export function Check({ label, value, onChange }: { label: string; value: boolean; onChange: (v: boolean) => void }) {
  return (
    <label className="choice">
      <input type="checkbox" checked={value} onChange={(e) => onChange(e.target.checked)} /> {label}
    </label>
  );
}
