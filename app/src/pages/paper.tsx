import { useEffect, useState } from "react";
import { type Paper, type Point, type Saved, ask, call } from "../engine";
import { Confirm, Input, Notes, Notice, said, Title, toTitle, when } from "../parts";
import { maybe, t } from "../text";

type What = "review" | "final" | "summary" | "public";
const OUTPUTS: What[] = ["review", "final", "summary", "public"];

/** The Word file that comes back: what was decided, what is still open, and the files that follow from it. */
export function PaperPage() {
  const [paper, setPaper] = useState<Paper | null>(null);
  const [projects, setProjects] = useState<Saved[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [saved, setSaved] = useState<{ file: string; notes: string[] } | null>(null);
  const [stops, setStops] = useState<string[] | null>(null);
  const [question, setQuestion] = useState(false);
  const work = (what: Promise<unknown>) => {
    setBusy(true);
    setError(null);
    setSaved(null);
    setStops(null);
    what.catch((e: unknown) => setError(said(e))).finally(() => setBusy(false));
  };
  useEffect(() => work(Promise.all([ask<Paper | null>("paper").then(setPaper), ask<Saved[]>("projects").then(setProjects)])), []);
  const choose = () => work(call<Paper | null>("choose_paper", {}).then((p) => { if (p) setPaper(p); }));
  const change = (kind: string, project: string) => work(ask<Paper>("set_paper", { kind: kind === "" ? null : kind, project: project === "" ? null : project }).then(setPaper));
  const save = (what: What, agreed: string[] = []) =>
    call<{ file?: string; notes?: string[]; stops?: string[] } | null>("save_paper", { what, agreed }).then(async (r) => {
      if (r?.file) setSaved({ file: r.file, notes: r.notes ?? [] });
      if (r?.stops) setStops(r.stops);
      // The officer can have changed the file in Word in the meantime.
      if (r) setPaper(await ask<Paper | null>("paper"));
    });
  const make = (what: What, agreed?: string[]) => work(save(what, agreed));
  /** The question names the comments that are in the file now, not those of the last look. */
  const publish = () => work(
    ask<Paper | null>("paper").then((p) => {
      setPaper(p);
      if (p && p.comments.length > 0) setQuestion(true);
      else return save("public");
    }),
  );
  return (
    <>
      <Title>{t("paper.title")}</Title>
      <p>{t("paper.intro")}</p>
      <div className="row">
        <button type="button" className={paper ? "" : "main"} disabled={busy} onClick={choose}>{paper ? t("paper.choose.other") : t("paper.choose")}</button>
        {paper && <button type="button" disabled={busy} onClick={() => work(ask<Paper | null>("paper").then(setPaper))}>{t("paper.again")}</button>}
      </div>
      {busy && <p role="status">{t("wait")}</p>}
      {error && <Notice kind="error">{error}</Notice>}
      {paper && (
        <>
          <h2>{paper.name}</h2>
          <p className="path small">{paper.file}</p>
          {paper.known
            ? <p>{t("paper.known", { title: projects.find((p) => p.id === paper.project)?.title ?? t("paper.no_project") })}</p>
            : <Unknown paper={paper} projects={projects} change={change} />}
          {paper.old_answers && <Notice>{t("paper.old_answers")}</Notice>}
          <Notes list={paper.notes} />
          <section className="card">
            <h2>{t("paper.next")}</h2>
            <ul className="spec">
              {OUTPUTS.map((o) => (
                <li key={o} className="row">
                  <div className="grow" id={`o-${o}`}><strong>{t(`paper.make.${o}`)}</strong><p className="small">{t(`paper.make.${o}.text`)}</p></div>
                  <button type="button" aria-describedby={`o-${o}`} disabled={busy} onClick={() => (o === "public" ? publish() : make(o))}>{t("paper.save")}</button>
                </li>
              ))}
            </ul>
            {saved && <Notice kind="good"><p>{t("paper.saved")}</p><p className="path">{saved.file}</p>{saved.notes.length > 0 && <><p>{t("paper.look")}</p><Notes list={saved.notes} /></>}</Notice>}
            {stops && <Notice kind="error"><p>{t("paper.stopped")}</p><Notes list={stops} /></Notice>}
          </section>
          {!stops && paper.stops.length > 0 && <details><summary>{t("paper.stops", { n: paper.stops.length })}</summary><Notes list={paper.stops} /></details>}
          <Points title={t("paper.open", { n: paper.points.filter(isOpen).length })} none={t("paper.open.none")} list={paper.points.filter(isOpen)} />
          <Points title={t("paper.decided", { n: paper.points.filter((p) => !isOpen(p)).length })} none={t("paper.decided.none")} list={paper.points.filter((p) => !isOpen(p))} />
          {paper.comments.length > 0 && <section><h2>{t("paper.comments")}</h2><Notes list={paper.comments} /></section>}
          {paper.changes.length > 0 && (
            <section>
              <h2>{t("paper.changes")}</h2>
              <ul className="notes">{paper.changes.map((c, n) => <li key={n}>{c.kind}{c.words && <>: “{c.words}”</>}</li>)}</ul>
            </section>
          )}
        </>
      )}
      <Loose key={saved?.file ?? ""} onGone={() => work(ask<Paper | null>("paper").then(setPaper))} />
      {question && (
        <Confirm
          title={t("paper.leave_out")} text={t("paper.leave_out.text", { n: paper?.comments.length ?? 0 })} yes={t("paper.leave_out.yes")}
          onYes={() => { setQuestion(false); make("public", paper?.comments); }} onNo={() => setQuestion(false)}
        />
      )}
    </>
  );
}

const isOpen = (p: Point) => p.status === "pending";

/** For a file that Nivid does not know. The officer says what it is. */
function Unknown({ paper, projects, change }: { paper: Paper; projects: Saved[]; change: (kind: string, project: string) => void }) {
  return (
    <section className="card">
      <h2>{t("paper.unknown")}</h2>
      <p>{t("paper.unknown.text")}</p>
      <Input label={t("paper.project")} help={t("paper.project.help")} value={paper.project} choices={projects.map((p) => ({ id: p.id, label: p.title }))} onChange={(p) => change("", p)} />
      <Input label={t("paper.kind")} value={paper.kind} choices={paper.types} onChange={(k) => change(k, paper.project ?? "")} />
    </section>
  );
}

function Points({ title, none, list }: { title: string; none: string; list: Point[] }) {
  return (
    <section>
      <h2>{title}</h2>
      {list.length === 0 && <p>{none}</p>}
      <ul className="findings">
        {list.map((p, n) => (
          <li key={`${p.rule} ${n}`} className={`finding ${p.severity}`}>
            <p><strong className="severity">{maybe(`severity.${p.severity}`) ?? p.severity}</strong> <span>{p.message}</span></p>
            {p.detail && <p className="detail">{p.detail}</p>}
            {!isOpen(p) && <p><strong>{t("paper.decision", { decision: p.decision })}</strong>{p.reason && <> · {t("paper.reason", { reason: p.reason })}</>}</p>}
            <p className="small">{p.clause && <>{p.clause} · </>}{p.source && <>{t("source", { source: p.source })} · </>}{p.rule}</p>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** Reviews of files that belong to no project. They hold words of those files, so the officer can delete them. */
function Loose({ onGone }: { onGone: () => void }) {
  const [list, setList] = useState<Saved[]>([]);
  const [gone, setGone] = useState<Saved | null>(null);
  const [error, setError] = useState<string | null>(null);
  const load = (what: Promise<Saved[]>, then = () => {}) => what.then((l) => { setList(l); setError(null); then(); }).catch((e: unknown) => setError(said(e)));
  useEffect(() => void load(ask<Saved[]>("loose_records")), []);
  if (list.length === 0 && !error) return null;
  return (
    <section className="card">
      <h2>{t("paper.loose")}</h2>
      <p>{t("paper.loose.text")}</p>
      {error && <Notice kind="error">{error}</Notice>}
      <ul className="spec">
        {list.map((r) => (
          <li key={r.id} className="row">
            <span className="grow" id={`r-${r.id}`}>{r.title === "" ? t("paper.no_title") : r.title} · {when(r.changed)}</span>
            <button type="button" aria-describedby={`r-${r.id}`} onClick={() => setGone(r)}>{t("delete")}</button>
          </li>
        ))}
      </ul>
      {gone && <Confirm title={t("paper.loose.ask")} text={t("paper.loose.ask.text")} yes={t("delete")} onYes={() => { setGone(null); void load(ask<Saved[]>("delete_record", { id: gone.id }), () => { onGone(); toTitle(); }); }} onNo={() => setGone(null)} />}
    </section>
  );
}
