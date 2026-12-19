import { t } from "../i18n";
import type { RoutineRunPlan, RoutineStep } from "../routineRun";
import { occasionSentence, stepSentences } from "../routineSteps";

/** One list of steps under its heading; nothing where SDD asks for none. */
function StepList({ title, steps, parked = false }: { title: string; steps: readonly RoutineStep[]; parked?: boolean }) {
  if (steps.length === 0) return null;
  return (
    <div className="routine-steps">
      <p>
        <strong>{title}</strong>
      </p>
      <ol>
        {stepSentences(steps, parked).map((sentence, index) => (
          <li key={`${index}-${sentence}`}>{sentence}</li>
        ))}
      </ol>
    </div>
  );
}

/** What SDD has done after a reset, under the heading the place calls for. */
export function StepsAfter({ title, run }: { title: string; run: RoutineRunPlan }) {
  const parked = (run.before ?? []).includes("GEAR_PARK");
  return <StepList title={title} steps={run.after ?? []} parked={parked} />;
}

/** All of it for the question before a reset. */
export function RoutineSteps({ run }: { run: RoutineRunPlan }) {
  const occasions = run.occasions ?? [];
  return (
    <>
      {occasions.length > 0 ? (
        <div className="routine-steps">
          <p>
            <strong>{t("When it is needed")}</strong>
          </p>
          {occasions.map((occasion) => (
            <p key={occasion}>{occasionSentence(occasion)}</p>
          ))}
        </div>
      ) : null}
      <StepList title={t("Before the reset")} steps={run.before ?? []} />
      <StepsAfter title={t("After the reset")} run={run} />
    </>
  );
}
