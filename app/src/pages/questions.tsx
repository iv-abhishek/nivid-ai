import type { PageProps } from "../app";
import { Field, Notice, Title } from "../parts";
import { t } from "../text";

/** Which questions stand together. One that is in no group stands in the last. */
const GROUPS = {
  need: ["what", "kind", "item_class", "parts", "frequency"],
  buyer: ["rule_set", "entity_type"],
  size: ["quantity", "value_cr", "yearly_value_cr", "date", "delivery_days"],
  how: [] as string[],
} as const;
type Group = keyof typeof GROUPS;
const NAMES = Object.keys(GROUPS) as Group[];
const groupOf = (id: string): Group => NAMES.find((g) => (GROUPS[g] as readonly string[]).includes(id)) ?? "how";

export function QuestionsPage({ project, run, go }: PageProps) {
  return (
    <>
      <Title>{t("questions.title")}</Title>
      <p>{t("questions.intro")}</p>
      {project.route.reset && <Notice>{t("route.reset")}</Notice>}
      {NAMES.map((g) => {
        const list = project.questions.filter((q) => groupOf(q.id) === g);
        return list.length === 0 ? null : (
          <section className="card" key={g}>
            <h2>{t(`questions.group.${g}`)}</h2>
            {list.map((q) => (
              <Field key={q.id} label={q.text} help={q.takes === "date" ? t("questions.date.help") : q.help} takes={q.takes} choices={q.choices} value={q.value} onSave={(value) => run("answer", { question: q.id, value })}>
                {q.needed && <p className="small needed">{t("needed")}</p>}
              </Field>
            ))}
          </section>
        );
      })}
      <button type="button" className="main" onClick={() => go("route")}>{t("next", { page: t("nav.route") })}</button>
    </>
  );
}
