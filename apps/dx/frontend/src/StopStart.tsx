import type { StopStartMark } from "./contracts.generated";
import { isGoing } from "./course";
import { Head, Stat, type Go } from "./parts";
import type { SessionState } from "./session";
import { orderOf, rowOfLine, rowOfReading, tilesOf, type Row } from "./stopStartView";
import { Mark, Quarter } from "./Trial";
import { T, W } from "./words";

export interface StopStartProps {
  state: SessionState;
  go: Go;
  onBegin: () => void;
  onStop: () => void;
}

const NOTICE = W("Їдьте вдвох: водій дивиться на дорогу, ноутбук тримає пасажир. Причіп від’єднайте, зарядний пристрій приберіть.");

const MARK_WORDS: Record<StopStartMark, string | null> = { GOOD: W("у нормі"), BAD: W("заважає"), WAITING: null, SILENT: null };
function RowMark({ mark }: { mark: StopStartMark }) {
  const words = MARK_WORDS[mark];
  return <Mark mark={mark} words={words === null ? null : T(words)} />;
}

/** A panel of rows that keep their places and their height while the car is driven; no rows yet, or none at all. */
function Rows({ title, rows, none }: { title: string; rows: Row[] | null; none: string }) {
  return (
    <div className="panel">
      <div className="panelhead">
        <h3>{title}</h3>
      </div>
      {rows === null || rows.length === 0 ? (
        <div className="empty">{rows === null ? T("Зчитую…") : none}</div>
      ) : (
        <div className="tablewrap">
          <table className="sptable" aria-label={title}>
            <tbody>
              {rows.map((row) => (
                <tr key={row.id} className={row.mark === "BAD" ? "bad" : undefined}>
                  <td className="mk">
                    <RowMark mark={row.mark} />
                  </td>
                  <td className={row.value === null ? "nm wide" : "nm"}>{row.name}</td>
                  {row.value === null ? null : <td className="num">{row.value}</td>}
                  <td className="nt" title={row.note}>
                    {row.note}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}

/**
 * «Стоп-старт» (ADR-0055, the owner's «Так, будуємо» of 2026-12-27): SDD's own check of why the engine does not stop at the
 * lights. What it needs stands on the page while the car stands, and then the car is driven for a minute by four steps the
 * core follows by itself: nobody presses anything on the way.
 */
export function StopStart({ state, go, onBegin, onStop }: StopStartProps) {
  const { stopStart, model, saveFailed } = state;
  const seen = stopStart === "failed" ? null : stopStart;
  const order = orderOf(stopStart, model === null && !saveFailed);
  const lines = (byDriver: boolean) => (seen === null ? null : seen.lines.filter((line) => line.byDriver === byDriver).map(rowOfLine));
  return (
    <>
      <Head page="stopstart" go={go} />
      <div className="stats steady">
        {tilesOf(seen).map((tile) => (
          <Stat key={tile.title} label={tile.title} value={tile.figure} words={[tile.words]} tone={`word ${tile.tone}`.trim()} now={tile.now} />
        ))}
      </div>
      <div className="split rtsplit spsplit">
        <div className="spthree">
          <Rows title={T("Умови")} rows={seen === null ? null : seen.readings.map(rowOfReading)} none="" />
          <Rows title={T("Залежить від водія")} rows={lines(true)} none={T("Про ремінь, двері й капот це авто не каже. Перевірте їх самі.")} />
          <Rows title={T("Вирішує саме авто")} rows={lines(false)} none={T("Своїх причин це авто не називає.")} />
        </div>
        <Quarter order={order} go={go} isGoing={stopStart === null || isGoing(stopStart)} isReady={state.connected && state.here} onBegin={onBegin} onStop={onStop}>
          <div className="notice in">{T(NOTICE)}</div>
        </Quarter>
      </div>
      <div className="notice">{T(NOTICE)}</div>
    </>
  );
}
