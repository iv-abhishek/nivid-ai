import { type FormEvent, useEffect, useState } from "react";
import { type Saved, ask } from "../engine";
import { Confirm, Input, Notice, said, Title, toTitle } from "../parts";
import { t } from "../text";

/** The storage keeps the time in UTC. */
const when = (utc: string) => new Date(`${utc.replace(" ", "T")}Z`).toLocaleString("en-IN", { dateStyle: "medium", timeStyle: "short" });

export function ProjectsPage({ open, onDeleted }: { open: (name: string, values: unknown) => Promise<void>; onDeleted: (id: string) => void }) {
  const [list, setList] = useState<Saved[] | null>(null);
  const [title, setTitle] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [gone, setGone] = useState<Saved | null>(null);
  const fail = (e: unknown) => setError(said(e));
  useEffect(() => void ask<Saved[]>("projects").then(setList).catch(fail), []);
  const [busy, setBusy] = useState(false);
  const start = (e: FormEvent) => {
    e.preventDefault();
    if (busy) return;
    setBusy(true);
    open("new_project", { title }).catch(fail).finally(() => setBusy(false));
  };
  const remove = (p: Saved) => {
    setGone(null);
    ask<Saved[]>("delete_project", { id: p.id }).then((l) => { setList(l); onDeleted(p.id); toTitle(); }).catch(fail);
  };
  return (
    <>
      <Title>{t("projects.title")}</Title>
      {error && <Notice kind="error">{error}</Notice>}
      {list?.length === 0 && <p>{t("projects.none")}</p>}
      <ul className="cards">
        {list?.map((p) => (
          <li key={p.id} className="card row">
            <div className="grow">
              <h2 id={p.id}>{p.title}</h2>
              <p className="small">{t("projects.changed", { when: when(p.changed) })}</p>
            </div>
            <button type="button" className="main" aria-describedby={p.id} onClick={() => open("open_project", { id: p.id }).catch(fail)}>{t("projects.open")}</button>
            <button type="button" aria-describedby={p.id} onClick={() => setGone(p)}>{t("delete")}</button>
          </li>
        ))}
      </ul>
      <form className="card" onSubmit={start}>
        <h2>{t("projects.new")}</h2>
        <Input label={t("projects.name")} help={t("projects.name.help")} value={title} onChange={setTitle} />
        <button type="submit" className="main" disabled={busy}>{t("projects.start")}</button>
      </form>
      {gone && <Confirm title={t("projects.delete.title")} text={t("projects.delete.text", { title: gone.title })} yes={t("projects.delete.yes")} onYes={() => remove(gone)} onNo={() => setGone(null)} />}
    </>
  );
}
