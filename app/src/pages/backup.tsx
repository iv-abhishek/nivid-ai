import { type FormEvent, useEffect, useState } from "react";
import { type Backup, type Restored, type Saved, ask, call } from "../engine";
import { Check, Input, Notes, Notice, said, Title } from "../parts";
import { t } from "../text";

type Unsaved = (is: boolean) => void;

export function BackupPage({ unsaved, restored }: { unsaved: Unsaved; restored: () => void }) {
  return (
    <>
      <Title>{t("backup.title")}</Title>
      <p>{t("backup.intro")}</p>
      <Make unsaved={unsaved} />
      <Restore restored={restored} />
    </>
  );
}

function Make({ unsaved }: { unsaved: Unsaved }) {
  const [projects, setProjects] = useState<Saved[]>([]);
  const [project, setProject] = useState("");
  const [own, setOwn] = useState(false);
  const [password, setPassword] = useState("");
  const [again, setAgain] = useState("");
  const [made, setMade] = useState<Backup | null>(null);
  /** The password on the page is not on paper yet. It is shown only once. */
  const [toWrite, setToWrite] = useState(false);
  const waits = (is: boolean) => { setToWrite(is); unsaved(is); };
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const fail = (e: unknown) => setError(said(e));
  useEffect(() => void ask<Saved[]>("projects").then(setProjects).catch(fail), []);
  const save = (e: FormEvent) => {
    e.preventDefault();
    if (busy) return;
    setError(null);
    if (own && password === "") return setError(t("backup.password.empty"));
    setBusy(true);
    setMade(null);
    const values = { password: own ? password : "", again: own ? again : "", project: project === "" ? null : project };
    call<Backup | null>("save_backup", values).then((b) => {
      if (!b) return;
      setMade(b);
      waits(b.password !== null);
      setPassword("");
      setAgain("");
    }).catch(fail).finally(() => setBusy(false));
  };
  return (
    <form className="card" onSubmit={save}>
      <h2>{t("backup.make")}</h2>
      <p>{t("backup.make.text")}</p>
      <div className="field">
        <label htmlFor="what">{t("backup.what")}</label>
        <select id="what" value={project} onChange={(e) => setProject(e.target.value)}>
          <option value="">{t("backup.all")}</option>
          {projects.map((p) => <option key={p.id} value={p.id}>{p.title}</option>)}
        </select>
      </div>
      <fieldset className="field">
        <legend>{t("backup.password")}</legend>
        <div className="choices">
          <label className="choice"><input type="radio" name="password" checked={!own} onChange={() => setOwn(false)} /> {t("backup.password.made")}</label>
          <label className="choice"><input type="radio" name="password" checked={own} onChange={() => setOwn(true)} /> {t("backup.password.own")}</label>
        </div>
      </fieldset>
      {own && (
        <>
          <Input secret label={t("backup.password.type")} help={t("backup.password.help")} value={password} onChange={setPassword} />
          <Input secret label={t("backup.password.again")} value={again} onChange={setAgain} />
        </>
      )}
      <button type="submit" className="main" disabled={busy || toWrite}>{t("backup.save")}</button>
      {busy && <p role="status">{t("wait")}</p>}
      {error && <Notice kind="error">{error}</Notice>}
      {made && (
        <Notice kind="good">
          <p>{t("backup.saved", { projects: made.projects, profiles: made.profiles, records: made.records })}</p>
          <p className="path">{made.file}</p>
          {made.password && <><p>{t("backup.write")}</p><p className="path password">{made.password}</p><Check label={t("backup.written")} value={!toWrite} onChange={(is) => waits(!is)} /></>}
        </Notice>
      )}
    </form>
  );
}

function Restore({ restored }: { restored: () => void }) {
  const [file, setFile] = useState<string | null>(null);
  const [password, setPassword] = useState("");
  const [done, setDone] = useState<Restored | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const work = (what: Promise<unknown>) => {
    setBusy(true);
    setError(null);
    what.catch((e: unknown) => setError(said(e))).finally(() => setBusy(false));
  };
  const choose = () => work(call<{ file: string } | null>("choose_backup", {}).then((c) => { if (c) { setFile(c.file); setDone(null); } }));
  const restore = (e: FormEvent) => {
    e.preventDefault();
    if (!busy) work(ask<Restored>("restore", { password }).then((r) => { restored(); setDone(r); setFile(null); setPassword(""); }));
  };
  return (
    <form className="card" onSubmit={restore}>
      <h2>{t("restore.title")}</h2>
      <p>{t("restore.text")}</p>
      <div className="row"><button type="button" disabled={busy} onClick={choose}>{t("restore.choose")}</button></div>
      {file && (
        <>
          <p className="path">{file}</p>
          <Input secret label={t("restore.password")} value={password} onChange={setPassword} />
          <button type="submit" className="main" disabled={busy}>{t("restore.start")}</button>
        </>
      )}
      {busy && <p role="status">{t("wait")}</p>}
      {error && <Notice kind="error">{error}</Notice>}
      {done && (
        <Notice kind="good">
          <p>{t("restore.done", { projects: done.projects, updated: done.updated, profiles: done.profiles, records: done.records })}</p>
          <Notes list={done.notes} />
          {done.copies > 0 && <p>{t("restore.copies", { n: done.copies })}</p>}
        </Notice>
      )}
    </form>
  );
}
