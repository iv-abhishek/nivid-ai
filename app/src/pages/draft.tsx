import { useEffect, useState } from "react";
import type { PageProps } from "../app";
import { type Finding, ask, call } from "../engine";
import { Findings, Notes, Notice, said, Title } from "../parts";
import { t } from "../text";

export function DraftPage({ project, go }: PageProps) {
  const [found, setFound] = useState<{ findings: Finding[]; open: string[]; notes: string[] } | null>(null);
  const [saved, setSaved] = useState<{ file: string; comments: number } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const can = project.can_draft;
  useEffect(() => {
    if (can) ask<typeof found>("check").then(setFound).catch((e: unknown) => setError(said(e)));
  }, [can]);
  if (!can) return <><Title>{t("draft.title")}</Title><Notice>{t("draft.wait")}</Notice></>;
  const save = () => {
    setBusy(true);
    setError(null);
    call<typeof saved>("save_word", {}).then((s) => { if (s) setSaved(s); }).catch((e: unknown) => { setSaved(null); setError(said(e)); }).finally(() => setBusy(false));
  };
  return (
    <>
      <Title>{t("draft.title")}</Title>
      <p>{t("draft.intro")}</p>
      <div className="row"><button type="button" className="main" disabled={busy} onClick={save}>{t("draft.save")}</button></div>
      {busy && <p role="status">{t("draft.saving")}</p>}
      {error && <Notice kind="error">{error}</Notice>}
      {saved && <Notice kind="good"><p>{t("draft.saved")}</p><p className="path">{saved.file}</p><p>{t("draft.comments", { n: saved.comments })}</p><p>{t("draft.then")}</p><p><button type="button" onClick={() => go("paper")}>{t("nav.paper")}</button></p></Notice>}
      {!found && !error && <p role="status">{t("draft.checking")}</p>}
      {found && (
        <>
          {found.open.length > 0 && <section className="card"><h2>{t("draft.blocked")}</h2><Notes list={found.open} /></section>}
          <Notes list={found.notes} />
          <section>
            <h2>{t("draft.points", { n: found.findings.length })}</h2>
            {found.findings.length === 0 ? <p>{t("draft.none")}</p> : <Findings list={found.findings} />}
          </section>
        </>
      )}
    </>
  );
}
