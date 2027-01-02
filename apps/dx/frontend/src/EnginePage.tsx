import { Chain } from "./Chain";
import type { HeldFaultCode } from "./contracts.generated";
import { FuelTrim } from "./FuelTrim";
import { Misfire } from "./Misfire";
import { ENGINE_CHECKS, ENGINE_NAMES, type EngineCheck } from "./pages";
import { Head, Views, type Go } from "./parts";
import type { SessionState } from "./session";
import type { View } from "./view";
import { T } from "./words";

export interface EnginePageProps {
  state: SessionState;
  view: View;
  go: Go;
  /** Which of its checks is open, and which of them has nothing to show for this car or not yet. */
  check: EngineCheck;
  isClosed: (check: EngineCheck) => boolean;
  onCheck: (check: EngineCheck) => void;
  onBegin: () => void;
  onStop: () => void;
  onCauses: (codes: HeldFaultCode[]) => void;
  onReport: (opener: HTMLElement) => void;
}

/**
 * «Двигун» (the owner, 2027-01-02): the three checks made of the engine itself, each a view of one page. One engine has the
 * misfires and the mixture and another the chain; the keys keep their places, and one that is not for this engine has the
 * menu's lock and says why.
 */
export function EnginePage({ check, isClosed, onCheck, onCauses, onReport, ...rest }: EnginePageProps) {
  const keys = (
    <Views label={T("Перевірки двигуна")} views={ENGINE_CHECKS.map((id) => ({ id, name: T(ENGINE_NAMES[id].key), isClosed: isClosed(id) }))} open={check} onOpen={onCheck} />
  );
  return (
    <>
      <Head page="engine" go={rest.go} />
      {check === "misfire" ? (
        <Misfire {...rest} keys={keys} onCauses={onCauses} />
      ) : check === "fueltrim" ? (
        <FuelTrim {...rest} keys={keys} onReport={onReport} />
      ) : (
        <Chain {...rest} keys={keys} onReport={onReport} />
      )}
    </>
  );
}
