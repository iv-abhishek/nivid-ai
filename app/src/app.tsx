import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { type Project, type Start, ask, call, settled } from "./engine";
import { AboutPage } from "./pages/about";
import { BackupPage } from "./pages/backup";
import { BlanksPage } from "./pages/blanks";
import { DepartmentPage } from "./pages/department";
import { DraftPage } from "./pages/draft";
import { FiguresPage } from "./pages/figures";
import { FirstStart } from "./pages/first";
import { ItemsPage } from "./pages/items";
import { PaperPage } from "./pages/paper";
import { ProjectsPage } from "./pages/projects";
import { QuestionsPage } from "./pages/questions";
import { RoutePage } from "./pages/route";
import { VersionsPage } from "./pages/versions";
import { allSaved, Confirm, Notes, Notice, said } from "./parts";
import { t } from "./text";

const GENERAL = ["projects", "paper", "department", "backup", "about"] as const;
const STEPS = ["questions", "route", "items", "blanks", "figures", "draft", "versions"] as const;
export type Page = (typeof GENERAL)[number] | (typeof STEPS)[number];

/** What every page of a project gets. `run` asks the engine for a change, and shows the project as it is then. */
export interface PageProps {
  project: Project;
  run: (name: string, values: unknown) => Promise<void>;
  go: (page: Page) => void;
  /** A form with its own button tells here whether it holds something that is not saved. */
  unsaved: (is: boolean) => void;
}

const SIZES = ["100", "125", "150", "200"] as const;

function TextSize() {
  const [size, setSize] = useState(() => localStorage.getItem("text size") ?? "100");
  useEffect(() => {
    document.documentElement.style.fontSize = `${size}%`;
    localStorage.setItem("text size", size);
  }, [size]);
  return (
    <label className="text-size">
      {t("text_size")}{" "}
      <select value={size} onChange={(e) => setSize(e.target.value)}>
        {SIZES.map((s) => <option key={s} value={s}>{t(`text_size.${s}`)}</option>)}
      </select>
    </label>
  );
}

export function App() {
  const [start, setStart] = useState<Start | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [page, setPage] = useState<Page>("projects");
  const [project, setProject] = useState<Project | null>(null);
  const [leave, setLeave] = useState<{ yes: () => void; no?: () => void } | null>(null);
  const dirty = useRef(false);
  /** A page is built again when the officer goes to it, also from itself. */
  const [visit, setVisit] = useState(0);
  const [trouble, setTrouble] = useState<string | null>(null);
  const unsaved = useCallback((is: boolean) => { dirty.current = is; }, []);

  const look = useCallback(() => ask<Start>("start").then((s) => { setStart(s); setFailed(null); }).catch((e: unknown) => setFailed(said(e))), []);
  useEffect(() => void look(), [look]);

  // Before the window closes, the field that the officer is typing in is saved.
  useEffect(() => {
    const off = listen("closing", async () => {
      if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
      await settled();
      const answer = (stay: boolean) => void call("close", { stay });
      if (dirty.current || !allSaved()) {
        await call("close", { stay: true });
        setLeave({ yes: () => answer(false) });
      } else {
        answer(false);
      }
    });
    return () => void off.then((f) => f());
  }, []);

  useEffect(() => { window.scrollTo(0, 0); }, [visit]);
  const go = useCallback(async (to: Page) => {
    const move = () => { dirty.current = false; setTrouble(null); setPage(to); setVisit((n) => n + 1); };
    // The field that was just left can still be refused.
    await settled();
    if (dirty.current || !allSaved()) setLeave({ yes: move });
    else move();
  }, []);
  const run = useCallback(async (name: string, values: unknown) => setProject(await ask<Project>(name, values)), []);
  const open = useCallback(async (name: string, values: unknown) => { await run(name, values); setPage("questions"); }, [run]);
  // The open project can have later answers after a restore, or be gone.
  const restored = useCallback(() => void ask<Project>("project").then(setProject).catch(() => setProject(null)), []);
  // The department can have changed on another page.
  const id = project?.id;
  useEffect(() => {
    if (id !== undefined && (STEPS as readonly string[]).includes(page)) ask<Project>("project").then(setProject).catch((e: unknown) => setTrouble(said(e)));
  }, [page, visit, id]);

  const ready = start?.state === "ready";
  const button = (p: Page, count = 0) => (
    <li key={p}>
      <button type="button" aria-current={page === p ? "page" : undefined} onClick={() => void go(p)}>
        <span>{t(`nav.${p}`)}</span>
        {count > 0 && <span className="count">{t("nav.open", { n: count })}</span>}
      </button>
    </li>
  );
  const counts: Partial<Record<Page, number>> = project ? { questions: project.questions.filter((q) => q.value === null).length, blanks: project.blanks.open.length } : {};
  const props = project && { project, run, go: (to: Page) => void go(to), unsaved };
  return (
    <>
      <header>
        <strong className="brand">{t("app")}</strong>
        <span className="test-version">{t("test_version")}</span>
        <TextSize />
      </header>
      <div className={ready ? "with-nav" : ""}>
        {ready && (
          <nav>
            <ul aria-label={t("nav.main")}>{GENERAL.map((p) => button(p))}</ul>
            {project && (
              <>
                <h2>{project.title}</h2>
                <ul aria-label={t("nav.project")}>{STEPS.map((p) => button(p, counts[p]))}</ul>
              </>
            )}
          </nav>
        )}
        <main key={visit}>
          {failed && <Notice kind="error">{failed}</Notice>}
          {trouble && <Notice kind="error">{trouble}</Notice>}
          {!failed && !start && <p>{t("wait")}</p>}
          {start && !ready && <FirstStart start={start} onChange={setStart} onAgain={look} />}
          {ready && page === "projects" && <ProjectsPage open={open} onDeleted={(gone) => setProject((p) => (p?.id === gone ? null : p))} />}
          {ready && page === "department" && <DepartmentPage unsaved={unsaved} />}
          {ready && page === "paper" && <PaperPage />}
          {ready && page === "backup" && <BackupPage unsaved={unsaved} restored={restored} />}
          {ready && page === "about" && <AboutPage />}
          {ready && props && (STEPS as readonly string[]).includes(page) && (
            <>
              {props.project.problem && <Notice kind="error">{props.project.problem}</Notice>}
              {props.project.not_covered && <Notice>{props.project.not_covered}</Notice>}
              {page === "questions" && <QuestionsPage {...props} />}
              {page === "route" && <RoutePage {...props} />}
              {page === "items" && <ItemsPage {...props} />}
              {page === "blanks" && <BlanksPage {...props} />}
              {page === "figures" && <FiguresPage {...props} />}
              {page === "draft" && <DraftPage {...props} />}
              {page === "versions" && <VersionsPage {...props} />}
              <Notes list={props.project.notes} />
            </>
          )}
        </main>
      </div>
      {leave && (
        <Confirm
          title={t("unsaved.title")} text={t("unsaved.text")} yes={t("unsaved.leave")} no={t("unsaved.stay")}
          onYes={() => { setLeave(null); leave.yes(); }} onNo={() => setLeave(null)}
        />
      )}
    </>
  );
}
