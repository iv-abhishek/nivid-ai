import { type FormEvent, useEffect, useState } from "react";
import type { PageProps } from "../app";
import { type Compare, type Item, type Library, type Line, type Row, ask } from "../engine";
import { Check, Confirm, Input, Notice, said, Title, toTitle } from "../parts";
import { t } from "../text";

interface Form { old: string | null; name: string; quantity: string; library: string; unit: string; confirmed: boolean; lines: Line[]; rows: Row[] }

const COMPARE = (): { id: Compare; label: string }[] => (["at_least", "at_most", "range"] as const).map((id) => ({ id, label: t(`items.compare.${id}`) }));

export function ItemsPage(props: PageProps) {
  const { project, run, go } = props;
  const [library, setLibrary] = useState<Library | null>(null);
  const [form, setForm] = useState<Form | null>(null);
  const [gone, setGone] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => void ask<Library>("library").then(setLibrary).catch((e: unknown) => setError(said(e))), []);
  const edit = (i: Item) => setForm({ old: i.name, name: i.name, quantity: i.quantity, library: i.library ?? "", unit: i.unit ?? "", confirmed: i.confirmed && i.library !== null, lines: i.lines, rows: i.rows });
  if (form && library) return <ItemForm {...props} start={form} library={library} done={() => { props.unsaved(false); setForm(null); }} />;
  return (
    <>
      <Title>{t("items.title")}</Title>
      <p>{t("items.intro")}</p>
      {error && <Notice kind="error">{error}</Notice>}
      {project.items.length === 0 && <p>{t("items.none")}</p>}
      <ul className="cards">
        {project.items.map((i) => (
          <li key={i.name} className="card row">
            <div className="grow">
              <h2 id={`item ${i.name}`}>{i.name}</h2>
              <p>{t("items.count", { quantity: i.quantity, unit: i.unit ?? i.library_unit ?? "" })}</p>
              {i.library && <p className="small">{i.library_name} · {i.confirmed ? `✓ ${t("items.confirmed")}` : t("items.unconfirmed")}</p>}
              {i.changed && <p className="small">{t("items.changed")}</p>}
            </div>
            <button type="button" aria-describedby={`item ${i.name}`} onClick={() => edit(i)}>{t("change")}</button>
            <button type="button" aria-describedby={`item ${i.name}`} onClick={() => setGone(i.name)}>{t("remove")}</button>
          </li>
        ))}
      </ul>
      <div className="row">
        <button type="button" onClick={() => setForm({ old: null, name: "", quantity: "", library: "", unit: "", confirmed: false, lines: [], rows: [] })}>{t("items.add")}</button>
        <button type="button" className="main" onClick={() => go("blanks")}>{t("next", { page: t("nav.blanks") })}</button>
      </div>
      {gone !== null && (
        <Confirm title={t("items.remove.title")} text={t("items.remove.text", { name: gone })} yes={t("remove")} onNo={() => setGone(null)}
          onYes={() => { setGone(null); run("remove_item", { name: gone }).then(toTitle).catch((e: unknown) => setError(said(e))); }} />
      )}
    </>
  );
}

function ItemForm({ start, library, run, unsaved, done }: PageProps & { start: Form; library: Library; done: () => void }) {
  const [form, setForm] = useState(start);
  const [error, setError] = useState<string | null>(null);
  const set = (change: Partial<Form>) => { setForm({ ...form, ...change }); unsaved(true); };
  const all = library.groups.flatMap((g) => g.items);
  const entry = all.find((i) => i.id === form.library);
  const choose = (id: string) => {
    const next = all.find((i) => i.id === id);
    // The name is taken over only if the officer has not typed another one.
    const own = form.name !== "" && form.name !== entry?.name;
    set({ library: id, lines: next?.lines ?? [], confirmed: false, name: own ? form.name : (next?.name ?? "") });
  };
  // A new value must be looked at again.
  const line = (id: string, change: Partial<Line>) => set({ confirmed: false, lines: form.lines.map((l) => (l.id === id ? { ...l, ...change } : l)) });
  const row = (n: number, change: Partial<Row>) => set({ rows: form.rows.map((r, i) => (i === n ? { ...r, ...change } : r)) });
  const save = (e: FormEvent) => {
    e.preventDefault();
    const values = Object.fromEntries(form.lines.filter((l) => l.value).map((l) => [l.id, l.value]));
    const sent = { old: form.old, name: form.name, quantity: form.quantity, library: form.library || null, unit: form.unit || null, confirmed: form.confirmed, values, leave_out: form.lines.filter((l) => !l.used).map((l) => l.id), rows: form.rows };
    run("save_item", sent).then(done).catch((x: unknown) => setError(said(x)));
  };
  return (
    <form onSubmit={save}>
      <Title>{form.old === null ? t("items.add") : t("items.edit")}</Title>
      <section className="card">
        <div className="field">
          <label htmlFor="library">{t("items.library")}</label>
          <select id="library" value={form.library} onChange={(e) => choose(e.target.value)}>
            <option value="">{t("items.library.own")}</option>
            {library.groups.map((g) => <optgroup key={g.label} label={g.label}>{g.items.map((i) => <option key={i.id} value={i.id}>{i.name}</option>)}</optgroup>)}
          </select>
        </div>
        {entry?.note && <p className="small">{entry.note}</p>}
        <Input label={t("items.name")} value={form.name} onChange={(name) => set({ name })} />
        <Input label={t("items.quantity")} value={form.quantity} onChange={(quantity) => set({ quantity })} />
        <Input label={t("items.unit")} value={form.unit} help={entry && t("items.unit.library", { unit: entry.unit })} choices={library.units.map((u) => ({ id: u, label: u }))} onChange={(unit) => set({ unit })} />
      </section>
      {form.lines.length > 0 && (
        <section className="card">
          <h2>{t("items.lines")}</h2>
          {entry?.one_source && <Notice>{t("items.one_source")}</Notice>}
          <ul className="spec">
            {form.lines.map((l) => (
              <li key={l.id}>
                <Check label={t("items.line.use", { label: l.label })} value={l.used} onChange={(used) => line(l.id, { used })} />
                {l.used && (
                  <div className="indent">
                    <p>{l.words ?? t("items.line.empty")}</p>
                    <Input label={t("items.line.value", { label: l.label + (l.compare ? ` (${t(`items.compare.${l.compare}`)}${l.unit ? `, ${l.unit}` : ""})` : "") })} value={l.value} onChange={(value) => line(l.id, { value })} />
                    {l.seen && <p className="small">{t("items.line.seen", { seen: l.seen })}</p>}
                  </div>
                )}
              </li>
            ))}
          </ul>
          <Check label={t("items.confirm")} value={form.confirmed} onChange={(confirmed) => set({ confirmed })} />
        </section>
      )}
      <section className="card">
        <h2>{t("items.rows")}</h2>
        {form.rows.map((r, n) => (
          <fieldset key={n} className="part">
            <legend>{t("items.row", { n: n + 1 })}</legend>
            <Input label={t("items.row.label")} value={r.label} onChange={(label) => row(n, { label })} />
            <div className="field">
              <label htmlFor={`compare${n}`}>{t("items.row.compare")}</label>
              <select id={`compare${n}`} value={r.compare ?? ""} onChange={(e) => row(n, { compare: (e.target.value || null) as Compare | null })}>
                <option value="">{t("items.compare.text")}</option>
                {COMPARE().map((c) => <option key={c.id} value={c.id}>{c.label}</option>)}
              </select>
            </div>
            <Input label={t("items.row.value")} value={r.value} onChange={(value) => row(n, { value })} />
            <Input label={t("items.row.unit")} value={r.unit} onChange={(unit) => row(n, { unit })} />
            <button type="button" className="quiet" onClick={() => set({ rows: form.rows.filter((_, i) => i !== n) })}>{t("remove")}</button>
          </fieldset>
        ))}
        <button type="button" onClick={() => set({ rows: [...form.rows, { label: "", value: null, unit: null, compare: null }] })}>{t("items.row.add")}</button>
      </section>
      {error && <Notice kind="error">{error}</Notice>}
      <div className="row">
        <button type="submit" className="main">{t("items.save")}</button>
        <button type="button" onClick={done}>{t("cancel")}</button>
      </div>
    </form>
  );
}
