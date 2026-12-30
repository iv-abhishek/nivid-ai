import { useState } from "react";
import type { PageProps } from "../app";
import type { Route } from "../engine";
import { Check, Findings, Notes, Notice, said, Title } from "../parts";
import { maybe, t } from "../text";

export function RoutePage({ project, run, go }: PageProps) {
  const [error, setError] = useState<string | null>(null);
  const { route, modules } = project;
  const change = (name: string, values: unknown) => { setError(null); run(name, values).catch((e: unknown) => setError(said(e))); };
  const possible = (r: Route) => r.status !== "not_allowed";
  // Those that can be chosen first. Their order is that of the engine.
  const routes = [...route.routes.filter(possible), ...route.routes.filter((r) => !possible(r))];
  return (
    <>
      <Title>{t("route.title")}</Title>
      {route.routes.length === 0 && <Notice>{t("route.none")}</Notice>}
      {route.reset && <Notice>{t("route.reset")}</Notice>}
      {error && <Notice kind="error">{error}</Notice>}
      <Notes list={route.notes} />
      {route.conflicts.map((c) => <Notice key={`${c.row} ${c.against}`}>{t("route.conflict", c)}</Notice>)}
      <ul className="cards">
        {routes.map((r) => (
          <li key={r.id} className={`card ${r.id === route.chosen ? "chosen" : ""}`}>
            <h2 id={`route-${r.id}`}>{r.label}</h2>
            <p>
              <span className={`tag ${r.status}`}>{maybe(`route.status.${r.status}`) ?? r.status}</span>
              {r.id === route.suggested && <span className="tag">{t("route.suggested")}</span>}
              {r.id === route.chosen && <span className="tag strong">✓ {t("route.chosen")}</span>}
              {r.exception && <span className="tag">{t("route.exception")}</span>}
            </p>
            <Notes list={r.reasons} />
            {r.guidance_only && <p>{t("route.guidance")}</p>}
            {r.conditions.length > 0 && <p>{t("route.conditions")}</p>}
            <Notes list={r.conditions} />
            {r.more_competitive && <p>{t("route.better")} {r.more_competitive}</p>}
            {r.rules.length > 0 && (
              <details>
                <summary>{t("route.rules", { n: r.rules.length })}</summary>
                <Findings list={r.rules} />
              </details>
            )}
            {possible(r) && r.id !== route.chosen && <button type="button" aria-describedby={`route-${r.id}`} onClick={() => change("choose_route", { id: r.id })}>{t("route.choose")}</button>}
          </li>
        ))}
      </ul>
      {route.types.length > 0 && (
        <fieldset className="card">
          <legend>{t("route.type")}</legend>
          {route.types.map((x) => (
            <div key={x.id}>
              <label className="choice">
                <input type="radio" name="type" checked={x.id === route.type} aria-describedby={`type-${x.id}`} onChange={() => change("choose_type", { id: x.id })} /> {x.label}
              </label>
              <p className="small indent" id={`type-${x.id}`}>{x.reason} {t("route.type.method", { method: x.method })}</p>
            </div>
          ))}
        </fieldset>
      )}
      {route.routes.length > 0 && (
        <fieldset className="card">
          <legend>{t("route.modules")}</legend>
          <p className="small">{t("route.modules.help")}</p>
          {modules.map((m) => <Check key={m.id} label={m.label} value={m.on} onChange={(is) => change("set_module", { id: m.id, on: is })} />)}
        </fieldset>
      )}
      {route.documents.length > 0 && (
        <section className="card">
          <h2>{t("route.documents")}</h2>
          <ul>{route.documents.map((d) => <li key={d.id}>{d.label}{d.note && <span className="small"> {d.note}</span>}</li>)}</ul>
        </section>
      )}
      {route.findings.length > 0 && <section><h2>{t("route.points")}</h2><Findings list={route.findings} /></section>}
      <button type="button" className="main" onClick={() => go("items")}>{t("next", { page: t("nav.items") })}</button>
    </>
  );
}
