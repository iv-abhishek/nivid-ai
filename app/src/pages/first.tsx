import { type FormEvent, useState } from "react";
import { type Start, ask } from "../engine";
import { Notice, said, Title } from "../parts";
import { t } from "../text";

/** Until the storage is open: the first start, the recovery code, or why it cannot be opened. */
export function FirstStart({ start, onChange, onAgain }: { start: Start; onChange: (s: Start) => void; onAgain: () => void }) {
  if (start.state === "locked") return <Locked onChange={onChange} />;
  if (start.state === "broken") {
    return (
      <>
        <Title key="1">{t("broken.title")}</Title>
        <Notice kind="error">{start.message}</Notice>
        <p>{t("broken.safe")}</p>
        <p className="path">{start.folder}</p>
        <button type="button" className="main" onClick={onAgain}>{t("broken.again")}</button>
      </>
    );
  }
  return <New again={start.state === "unconfirmed"} onChange={onChange} />;
}

function New({ again, onChange }: { again: boolean; onChange: (s: Start) => void }) {
  const [made, setMade] = useState<{ code: string; ask: number[] } | null>(null);
  const [written, setWritten] = useState(false);
  const [typed, setTyped] = useState(["", ""]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const work = (what: Promise<unknown>) => {
    setBusy(true);
    setError(null);
    what.catch((e: unknown) => setError(said(e))).finally(() => setBusy(false));
  };
  const confirm = (e: FormEvent) => {
    e.preventDefault();
    work(ask<Start>("confirm", { typed }).then(onChange));
  };
  if (!made) {
    return (
      <>
        <Title key="2">{t("first.title")}</Title>
        {again && <Notice>{t("first.again")}</Notice>}
        <h2>{t("first.what")}</h2>
        <ul>
          <li>{t("first.does.1")}</li>
          <li>{t("first.does.2")}</li>
          <li>{t("first.does.3")}</li>
          <li>{t("first.does.4")}</li>
        </ul>
        <h2>{t("first.moved")}</h2>
        <p>{t("first.moved.text")}</p>
        <h2>{t("first.code")}</h2>
        <p>{t("first.code.why")}</p>
        {error && <Notice kind="error">{error}</Notice>}
        <button type="button" className="main" disabled={busy} onClick={() => work(ask<{ code: string; ask: number[] }>("begin").then(setMade))}>{t("first.begin")}</button>
      </>
    );
  }
  if (!written) {
    return (
      <>
        <Title key="3">{t("first.code")}</Title>
        <p>{t("first.write")}</p>
        <ol className="code">{made.code.split("-").map((part, n) => <li key={n}>{part}</li>)}</ol>
        <div className="row">
          <button type="button" className="main" onClick={() => setWritten(true)}>{t("first.written")}</button>
          <button type="button" onClick={() => window.print()}>{t("first.print")}</button>
        </div>
      </>
    );
  }
  return (
    <form onSubmit={confirm}>
      <Title key="4">{t("first.code")}</Title>
      <p>{t("first.check")}</p>
      {made.ask.map((part, n) => (
        <div className="field" key={part}>
          <label htmlFor={`part${n}`}>{t("first.part", { n: part })}</label>
          <input id={`part${n}`} autoComplete="off" spellCheck={false} className="code-part" value={typed[n]} onChange={(e) => setTyped(typed.map((x, i) => (i === n ? e.target.value : x)))} />
        </div>
      ))}
      {error && <Notice kind="error">{error}</Notice>}
      <div className="row">
        <button type="submit" className="main" disabled={busy}>{t("first.confirm")}</button>
        <button type="button" onClick={() => { setWritten(false); setError(null); }}>{t("first.look")}</button>
      </div>
    </form>
  );
}

function Locked({ onChange }: { onChange: (s: Start) => void }) {
  const [code, setCode] = useState("");
  const [error, setError] = useState<string | null>(null);
  const open = (e: FormEvent) => {
    e.preventDefault();
    ask<Start>("unlock", { code }).then(onChange).catch((x: unknown) => setError(said(x)));
  };
  return (
    <form onSubmit={open}>
      <Title key="5">{t("locked.title")}</Title>
      <p>{t("locked.text")}</p>
      <div className="field">
        <label htmlFor="code">{t("locked.code")}</label>
        <input id="code" className="wide code-part" autoComplete="off" spellCheck={false} value={code} onChange={(e) => setCode(e.target.value)} />
      </div>
      {error && <Notice kind="error">{error}</Notice>}
      <button type="submit" className="main">{t("locked.open")}</button>
    </form>
  );
}
