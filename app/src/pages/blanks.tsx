import { useEffect, useRef, useState } from "react";
import type { PageProps } from "../app";
import type { Blank, Elsewhere } from "../engine";
import { Field, Notice, said, Title } from "../parts";
import { maybe, t } from "../text";

const GROUPS = ["first", "this_bid", "usual", "done", "filled", "optional"] as const;
type Group = (typeof GROUPS)[number];

export function BlanksPage({ project, run, go }: PageProps) {
  // An answered blank stays where it is until the officer comes back to this page. Otherwise the
  // page would jump under the keyboard.
  const place = useRef(new Map<string, Group>());
  const [error, setError] = useState<string | null>(null);
  const { blanks } = project;
  const now = new Map<string, Blank>();
  const add = (group: Group, b: Blank) => {
    now.set(b.slot, b);
    if (!place.current.has(b.slot)) place.current.set(b.slot, group);
  };
  blanks.open.forEach((b) => add(b.ask ?? "this_bid", b));
  blanks.done.forEach((b) => add("done", b));
  blanks.filled.forEach((b) => add("filled", b));
  blanks.optional.forEach((b) => add("optional", b));
  const remember = (slot: string) => { setError(null); run("remember", { slot }).catch((e: unknown) => setError(said(e))); };
  return (
    <>
      <Title>{t("blanks.title")}</Title>
      <p>{t("blanks.intro")}</p>
      {!project.can_draft && !project.not_covered && <Notice>{t("blanks.wait")}</Notice>}
      {error && <Notice kind="error">{error}</Notice>}
      {project.can_draft && blanks.open.length === 0 && blanks.elsewhere.length === 0 && <Notice kind="good">{t("blanks.nothing")}</Notice>}
      {blanks.elsewhere.length > 0 && (
        <section className="card">
          <h2>{t("blanks.elsewhere")}</h2>
          <ul>{blanks.elsewhere.map((e, n) => <Other key={`${e.slot} ${n}`} at={e} go={go} />)}</ul>
        </section>
      )}
      {GROUPS.map((g) => {
        const list = [...place.current].filter(([slot, group]) => group === g && now.has(slot)).map(([slot]) => now.get(slot) as Blank);
        return list.length === 0 ? null : (
          <section className="card" key={g}>
            <h2>{t(`blanks.${g}`)}</h2>
            {g === "filled" && <p className="small">{t("blanks.filled.help")}</p>}
            {list.map((b) => <One key={b.slot} blank={b} save={(value) => run("set", { slot: b.slot, value })} remember={remember} />)}
          </section>
        );
      })}
      <button type="button" className="main" onClick={() => go("figures")}>{t("next", { page: t("nav.figures") })}</button>
    </>
  );
}

function Other({ at, go }: { at: Elsewhere; go: PageProps["go"] }) {
  const { page } = at;
  return (
    <li>
      <strong>{at.label}</strong>: {at.question}{" "}
      {page === "word" ? <span className="small">{t("blanks.elsewhere.word")}</span> : <button type="button" className="quiet" onClick={() => go(page)}>{t(`blanks.elsewhere.${page}`)}</button>}
    </li>
  );
}

function One({ blank: b, save, remember }: { blank: Blank; save: (v: unknown) => Promise<void>; remember: (slot: string) => void }) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (open) box.current?.querySelector<HTMLElement>("input, select, textarea")?.focus();
  }, [open]);
  const field = b.takes && (
    <Field
      label={b.shown === undefined ? b.question : b.label} takes={b.takes} choices={b.choices} value={b.value} unit={b.unit && maybe(`blanks.unit.${b.unit}`)}
      help={b.takes === "lines" || b.takes === "numbers" ? t("blanks.lines") : b.shown === undefined ? null : b.question} onSave={save}
    >
      {b.sections && b.sections.length > 0 && <p className="small">{t("blanks.sections", { sections: b.sections.join(", ") })}</p>}
      {b.value !== null && b.usual && (b.remembered ? <p className="small">✓ {t("blanks.remembered")}</p> : <button type="button" className="quiet" onClick={() => remember(b.slot)}>{t("blanks.remember")}</button>)}
    </Field>
  );
  const filled = b.shown !== undefined;
  return (
    <div ref={box} className={filled ? "filled" : ""}>
      {filled && (
        <>
          <p><strong>{b.label}</strong></p>
          <p className="lines">{b.shown}</p>
          <p className="small">
            {maybe(`blanks.origin.${b.origin}`)}
            {b.source && <> · {t("source", { source: b.source })}</>}
          </p>
        </>
      )}
      {filled && b.takes && !open && <button type="button" className="quiet" aria-label={`${t("change")}: ${b.label}`} onClick={() => setOpen(true)}>{t("change")}</button>}
      {(open || !filled) && field}
    </div>
  );
}
