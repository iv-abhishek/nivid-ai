import { useEffect, useState } from "react";
import { type About, ask } from "../engine";
import { Notice, said, Title } from "../parts";
import { t } from "../text";

export function AboutPage() {
  const [about, setAbout] = useState<About | null>(null);
  const [texts, setTexts] = useState<Record<string, string>>({});
  const [error, setError] = useState<string | null>(null);
  const fail = (e: unknown) => setError(said(e));
  useEffect(() => void ask<About>("about").then(setAbout).catch(fail), []);
  const show = (name: string) => {
    if (!(name in texts)) ask<string>("licence", { name }).then((text) => setTexts((all) => ({ ...all, [name]: text }))).catch(fail);
  };
  return (
    <>
      <Title>{t("about.title")}</Title>
      {error && <Notice kind="error">{error}</Notice>}
      {about && (
        <>
          <p>{t("about.version", { version: about.version })}</p>
          <p>{t("about.advice")}</p>
          <section className="card">
            <h2>{t("about.rules")}</h2>
            <table>
              <thead><tr><th scope="col">{t("about.rules.table")}</th><th scope="col">{t("about.rules.date")}</th></tr></thead>
              <tbody>{about.rules.map((r) => <tr key={r.name}><th scope="row">{r.name}</th><td data-label={t("about.rules.date")}>{r.date}</td></tr>)}</tbody>
            </table>
          </section>
          <section className="card">
            <h2>{t("about.licences")}</h2>
            <p>{t("about.licences.text")}</p>
            {about.licences.map((name) => (
              <details key={name} onToggle={(e) => { if (e.currentTarget.open) show(name); }}>
                <summary>{t("about.licences.show", { name })}</summary>
                <pre tabIndex={0}>{texts[name] ?? t("wait")}</pre>
              </details>
            ))}
          </section>
        </>
      )}
    </>
  );
}
