import { type FormEvent, useEffect, useState } from "react";
import { type Department, type Officer, type Profile, ask, call } from "../engine";
import { Check, Findings, Input, Notes, Notice, said, Title } from "../parts";
import { t } from "../text";

const EMPTY: Profile = {
  name: "", rule_set: "", entity_type: null, gfr_adoption: null, under_state_department: null, state_department: null, office: null, address: null, issuing_level: null, state: null,
  district: null, head_office_city: null, principal_place: null, header: null, footer: null, watermark: null, title_format: null, officers: [], show_officer_names: false,
};

export function DepartmentPage({ unsaved }: { unsaved: (is: boolean) => void }) {
  const [known, setKnown] = useState<Department | null>(null);
  const [form, setForm] = useState<Profile>(EMPTY);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const fail = (e: unknown) => { setSaved(false); setError(said(e)); };
  const show = (d: Department | null, whole = true) => {
    if (!d) return;
    setKnown(d);
    setError(null);
    if (whole) setForm(d.profile ?? EMPTY);
  };
  useEffect(() => void ask<Department>("department").then(show).catch(fail), []);
  if (!known) return error ? <Notice kind="error">{error}</Notice> : <p>{t("wait")}</p>;

  const set = (change: Partial<Profile>) => { setForm({ ...form, ...change }); setSaved(false); unsaved(true); };
  type Text = { [K in keyof Profile]: Profile[K] extends string | null ? K : never }[keyof Profile];
  const text = (key: Text, more: { help?: string; many?: boolean } = {}) => <Input label={t(`department.${key}`)} value={form[key]} onChange={(v) => set({ [key]: v })} {...more} />;
  const officer = (n: number, change: Partial<Officer>) => set({ officers: form.officers.map((o, i) => (i === n ? { ...o, ...change } : o)) });
  const order = (change: Partial<{ document: string; date: string }>) => {
    const next = { document: "", date: "", ...form.gfr_adoption, ...change };
    set({ gfr_adoption: next.document || next.date ? next : null });
  };
  const save = (e: FormEvent) => {
    e.preventDefault();
    ask<Department>("save_department", { profile: form }).then((d) => { show(d); unsaved(false); setSaved(true); }).catch(fail);
  };
  const over = form.under_state_department;
  return (
    <>
      <Title>{t("department.title")}</Title>
      <p>{t("department.intro")}</p>
      {known.others > 0 && <Notice>{t("department.others", { n: known.others })}</Notice>}
      <form onSubmit={save}>
        <section className="card">
          <h2>{t("department.group.name")}</h2>
          {text("name")}
          <Input label={t("department.rule_set")} value={form.rule_set} choices={known.rule_sets} onChange={(v) => set({ rule_set: v })} />
          <Input label={t("department.entity_type")} value={form.entity_type} choices={known.entity_types} onChange={(v) => set({ entity_type: v })} />
          <Input label={t("department.under_state_department")} value={over === null ? null : over ? "yes" : "no"} choices={[{ id: "yes", label: t("yes") }, { id: "no", label: t("no") }]} onChange={(v) => set({ under_state_department: v === "" ? null : v === "yes", ...(v === "yes" ? {} : { state_department: null }) })} />
          {over && text("state_department")}
          <Input label={t("department.gfr_document")} value={form.gfr_adoption?.document ?? ""} onChange={(document) => order({ document })} />
          {form.gfr_adoption && <Input label={t("department.gfr_date")} date value={form.gfr_adoption.date} onChange={(date) => order({ date })} />}
        </section>
        <section className="card">
          <h2>{t("department.group.place")}</h2>
          {text("office")}
          {text("address", { many: true })}
          <Input label={t("department.issuing_level")} value={form.issuing_level} choices={(["district", "state", "central"] as const).map((id) => ({ id, label: t(`department.level.${id}`) }))} onChange={(v) => set({ issuing_level: v })} />
          <Input label={t("department.state")} value={form.state} choices={known.states.map((s) => ({ id: s, label: s }))} onChange={(v) => set({ state: v })} />
          {text("district")}
          {text("head_office_city")}
          {text("principal_place", { help: t("department.principal_place.help") })}
        </section>
        <section className="card">
          <h2>{t("department.officers")}</h2>
          {form.officers.map((o, n) => (
            <fieldset key={o.id ?? `new ${n}`} className="part">
              <legend>{t("department.officer", { n: n + 1 })}</legend>
              <Input label={t("department.officer.designation")} value={o.designation} onChange={(designation) => officer(n, { designation })} />
              <Input label={t("department.officer.name")} value={o.name} onChange={(name) => officer(n, { name })} />
              <Input label={t("department.officer.office")} value={o.office} onChange={(office) => officer(n, { office })} />
              <Check label={t("department.officer.signs")} value={o.signs} onChange={(signs) => officer(n, { signs })} />
              <button type="button" className="quiet" onClick={() => set({ officers: form.officers.filter((_, i) => i !== n) })}>{t("remove")}</button>
            </fieldset>
          ))}
          <button type="button" onClick={() => set({ officers: [...form.officers, { name: null, designation: "", office: null, signs: false }] })}>{t("department.officer.add")}</button>
          <Check label={t("department.show_names")} value={form.show_officer_names} onChange={(show_officer_names) => set({ show_officer_names })} />
        </section>
        <section className="card">
          <h2>{t("department.group.page")}</h2>
          {text("title_format", { help: t("department.title_format.help") })}
          {text("header")}
          {text("footer")}
          {text("watermark")}
        </section>
        {error && <Notice kind="error">{error}</Notice>}
        {saved && <Notice kind="good">{t("saved")}</Notice>}
        <button type="submit" className="main">{t("department.save")}</button>
      </form>
      {known.profile && (
        <>
          <section className="card">
            <h2>{t("department.logo")}</h2>
            {known.logo ? <img src={known.logo} alt={t("department.logo.alt")} className="logo" /> : <p>{t("department.logo.none")}</p>}
            <div className="row">
              <button type="button" onClick={() => call<Department | null>("choose_logo", {}).then((d) => show(d, false)).catch(fail)}>{t("department.logo.choose")}</button>
              {known.logo && <button type="button" onClick={() => ask<Department>("remove_logo").then((d) => show(d, false)).catch(fail)}>{t("department.logo.remove")}</button>}
            </div>
          </section>
          <section className="card">
            <h2>{t("department.usual")}</h2>
            {known.usual.length === 0 && <p>{t("department.usual.none")}</p>}
            <dl className="pairs">
              {known.usual.map((u) => (
                <div key={u.slot}>
                  <dt id={u.slot}>{u.label}</dt>
                  <dd className="lines">{u.value}</dd>
                  <dd><button type="button" className="quiet" aria-describedby={u.slot} onClick={() => ask<Department>("forget_usual", { slot: u.slot }).then((d) => show(d, false)).catch(fail)}>{t("department.usual.forget")}</button></dd>
                </div>
              ))}
            </dl>
          </section>
          <Notes list={known.notes} />
          <Findings list={known.findings} />
          {known.missing.length > 0 && (
            <section>
              <h2>{t("department.missing")}</h2>
              <p>{t("department.missing.text")}</p>
              <Notes list={known.missing} />
            </section>
          )}
        </>
      )}
    </>
  );
}
