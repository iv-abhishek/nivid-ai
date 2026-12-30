import { useEffect, useState } from "react";
import type { PageProps } from "../app";
import { type Version, ask } from "../engine";
import { Confirm, Notice, said, Title, toTitle, when } from "../parts";
import { t } from "../text";

/** The saved versions of the open project. An earlier one comes back as a new one, so nothing is lost. */
export function VersionsPage({ project, run }: PageProps) {
  const [list, setList] = useState<Version[] | null>(null);
  const [back, setBack] = useState<Version | null>(null);
  const [done, setDone] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const fail = (e: unknown) => setError(said(e));
  const id = project.id;
  useEffect(() => void ask<Version[]>("versions").then(setList).catch(fail), [id]);
  const take = (v: Version) => {
    setBack(null);
    setError(null);
    setDone(null);
    run("go_back", { number: v.number }).then(() => ask<Version[]>("versions")).then((l) => { setList(l); setDone(v.number); toTitle(); }).catch(fail);
  };
  return (
    <>
      <Title>{t("versions.title")}</Title>
      <p>{t("versions.intro")}</p>
      {error && <Notice kind="error">{error}</Notice>}
      {done !== null && <Notice kind="good">{t("versions.done", { n: done })}</Notice>}
      <ul className="cards">
        {list?.map((v) => (
          <li key={v.number} className={v.now ? "card row chosen" : "card row"}>
            <div className="grow">
              <h2 id={`v${v.number}`}>{t("versions.one", { n: v.number })}</h2>
              <p className="small">{t("versions.saved", { when: when(v.saved) })}</p>
              <p className="small">{v.now ? t("versions.now") : v.differs === 0 ? t("versions.same") : t("versions.differs", { n: v.differs })}</p>
            </div>
            {!v.now && v.differs > 0 && <button type="button" aria-describedby={`v${v.number}`} onClick={() => setBack(v)}>{t("versions.back")}</button>}
          </li>
        ))}
      </ul>
      {back && <Confirm title={t("versions.ask", { n: back.number })} text={t("versions.ask.text")} yes={t("versions.back")} onYes={() => take(back)} onNo={() => setBack(null)} />}
    </>
  );
}
