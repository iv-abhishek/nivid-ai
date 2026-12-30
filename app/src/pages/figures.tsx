import { useState } from "react";
import type { PageProps } from "../app";
import { Check, Field, Findings, Notes, Notice, said, Title } from "../parts";
import { maybe, t } from "../text";

export function FiguresPage({ project, run, go }: PageProps) {
  const f = project.figures;
  const [error, setError] = useState<string | null>(null);
  const ratio = (formula: string) => (value: unknown) => run("set_ratio", { formula, value });
  const change = (what: Promise<void>) => { setError(null); what.catch((e: unknown) => setError(said(e))); };
  return (
    <>
      <Title>{t("figures.title")}</Title>
      {error && <Notice kind="error">{error}</Notice>}
      {!f && <Notice>{t("figures.wait")}</Notice>}
      {f && (
        <>
          <section className="card">
            <h2>{t("figures.size")}</h2>
            <p>{t("figures.pages", { label: f.tier.label, output: f.tier.output, from: f.tier.pages[0], to: f.tier.pages[1] })}</p>
          </section>
          <section className="card">
            <h2>{t("figures.security")}</h2>
            {f.securities.map((s) => (
              <div key={s.name} className="filled">
                <p><strong>{s.name}</strong>: {s.words}</p>
                {s.validity.map((v) => <p key={v}>{t("figures.valid", { words: v })}</p>)}
                <Notes list={s.notes} />
                {s.source && <p className="small">{t("source", { source: s.source })}</p>}
              </div>
            ))}
          </section>
          {f.to_set.length > 0 && (
            <section className="card">
              <h2>{t("figures.to_set")}</h2>
              {f.to_set.map((x) => <Field key={x.id} label={x.label} help={x.allowed.length > 0 ? t("figures.to_set.usual", { list: x.allowed.join(", ") }) : null} takes="number" value={null} onSave={ratio(x.id)} />)}
            </section>
          )}
          <section className="card">
            <h2>{t("figures.numbers")}</h2>
            <Check label={t("figures.round_down")} value={f.round_down} onChange={(on) => change(run("round_down", { on }))} />
            <p className="small">{t("figures.round_down.help")}</p>
            <table>
              <thead><tr><th scope="col">{t("figures.what")}</th><th scope="col">{t("figures.value")}</th><th scope="col">{t("figures.ratio")}</th><th scope="col">{t("figures.from")}</th></tr></thead>
              <tbody>
                {f.numbers.map((n, i) => (
                  <tr key={`${n.id} ${n.item ?? ""}`}>
                    <th scope="row">{n.label}</th>
                    <td data-label={t("figures.value")}>{n.value}</td>
                    <td data-label={t("figures.ratio")}>
                      {/* One ratio counts for all items, so it is changed in one place. */}
                      {f.numbers.findIndex((x) => x.id === n.id) === i ? <Field label={t("figures.ratio.of", { label: n.label })} takes="number" value={n.ratio} onSave={ratio(n.id)} /> : n.ratio}
                    </td>
                    <td data-label={t("figures.from")}>
                      {maybe(`figures.from.${n.from}`)}
                      {n.own && <> <button type="button" className="quiet" onClick={() => change(ratio(n.id)(null))}>{t("figures.usual")}</button></>}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>
          <section>
            <h2>{t("figures.points")}</h2>
            {f.findings.length === 0 ? <p>{t("figures.none")}</p> : <Findings list={f.findings} />}
          </section>
        </>
      )}
      <button type="button" className="main" onClick={() => go("draft")}>{t("next", { page: t("nav.draft") })}</button>
    </>
  );
}
