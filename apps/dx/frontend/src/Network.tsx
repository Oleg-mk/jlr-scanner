import { LineSays } from "./Overview";
import { Empty, FaultCard, Head, Legend, type Go } from "./parts";
import { gatewaysOf, unitText } from "./sayings";
import { isConfigurationTold, type SessionState } from "./session";
import { ANSWERED, answerText, blockTitleOf, lineName, linesOf, presenceText, type Block, type BlockState, type View } from "./view";
import { blocks as blocksWord, T, whole } from "./words";

export interface NetworkProps {
  state: SessionState;
  view: View | null;
  go: Go;
  chosen: string | null;
  onChoose: (block: string | null) => void;
  onReadBehind: (opener: HTMLElement, line: string) => void;
  onStopBehind: () => void;
}

const TONE: Partial<Record<BlockState, string>> = {
  ok: "green",
  codes: "amber",
  okout: "amber",
  mute: "green",
  must: "red",
  in: "amber",
  bus: "amber",
  fail: "amber",
  out: "muted",
  unk: "muted",
  unseen: "muted",
  gate: "muted",
  notread: "muted",
  pending: "muted",
};

const Notice = ({ inside }: { inside?: boolean }) => (
  <div className={inside ? "notice in" : "notice"}>
    {T("Схема побудована за VIN: усі блоки, які дані знають для цієї моделі й року. Наявність необов’язкових блоків — за конфігурацією авто.")}
  </div>
);

export function Network({ state, view, go, chosen, onChoose, onReadBehind, onStopBehind }: NetworkProps) {
  if (view === null) {
    return (
      <>
        <Head page="network" go={go} />
        <div className="panel">
          <Empty />
        </div>
      </>
    );
  }
  return (
    <>
      <Head page="network" go={go} />
      <div className="split netsplit">
        <div className="panel">
          <div className="panelhead">
            <h3>{T("Блоки й лінії")}</h3>
            <span className="muted" style={{ fontSize: 12 }}>
              {blocksWord(view.blocks.length)}
            </span>
          </div>
          <div className="net">
            <div className="port">{T("Діагностичний роз’єм")}</div>
            {linesOf(view.blocks).map((line) => {
              const on = view.blocks.filter((block) => block.line === line);
              return (
                <div className="bus" key={line}>
                  <div className="lbl">
                    <b>{lineName(line)}</b>
                    <span>
                      <LineSays on={on} />
                    </span>
                  </div>
                  <div className="nodes">
                    {on.map((block) => (
                      <button
                        className={`node st-${block.state}`}
                        type="button"
                        key={block.id}
                        aria-pressed={chosen === block.id}
                        title={blockTitleOf(block)}
                        onClick={() => onChoose(chosen === block.id ? null : block.id)}
                      >
                        <i className="ndot" aria-hidden="true" />
                        <span className="ntext">
                          <b>{block.id}</b>
                          <span className="nname">{block.name}</span>
                        </span>
                        <span className="sr">{answerText(block)}</span>
                      </button>
                    ))}
                  </div>
                  <Gateway state={state} on={on} line={line} onRead={onReadBehind} onStop={onStopBehind} />
                </div>
              );
            })}
            <Notice inside />
          </div>
          <Legend view={view} />
        </div>
        <div className="panel blockpanel" aria-live="polite">
          <Details block={view.blocks.find((block) => block.id === chosen)} state={state} go={go} onClose={() => onChoose(null)} />
        </div>
      </div>
      <Notice />
    </>
  );
}

function Details({ block, state, go, onClose }: { block: Block | undefined; state: SessionState; go: Go; onClose: () => void }) {
  if (block === undefined) {
    return (
      <>
        <div className="panelhead">
          <h3>{T("Обраний блок")}</h3>
        </div>
        <Empty>{T("Оберіть блок на схемі, щоб побачити подробиці.")}</Empty>
      </>
    );
  }
  const facts: Array<[name: string, value: string, tone?: string]> = [
    [T("Лінія"), lineName(block.line)],
    [T("Наявність"), presenceText(block, isConfigurationTold(state.configuration))],
    [T("Відповідь"), answerText(block), TONE[block.state]],
  ];
  if (block.mileage !== null && state.stage === 3) {
    const { value, unit: of, compared } = block.mileage;
    facts.push([T("Пробіг"), compared ? `${whole(value)} ${unitText(of)}` : whole(value)]);
  }
  return (
    <>
      <div className="panelhead">
        <h3>{block.id}</h3>
        <button className="pickclose" type="button" aria-label={T("Зняти вибір блоку")} onClick={onClose}>
          ×
        </button>
      </div>
      <div className="bname">{block.name}</div>
      <dl className="bfacts">
        {facts.map(([name, value, tone]) => [
          <dt key={name}>{name}</dt>,
          <dd key={`${name} is`} className={tone}>
            {value}
          </dd>,
        ])}
      </dl>
      {block.codes.length ? (
        <div className="bcodes">
          <div className="eyebrow">
            {T("Коди")} · {block.codes.length}
          </div>
          {block.codes.map((fault, at) => (
            <FaultCard key={`${fault.code} ${at}`} fault={fault} />
          ))}
          <button className="tilelink" type="button" onClick={() => go("faults")}>
            {T("До несправностей →")}
          </button>
        </div>
      ) : null}
    </>
  );
}

/**
 * The blocks behind a gateway that passes a request on only when told to: no
 * check reaches them, and the button under their line reads them one by one.
 */
function Gateway({
  state,
  on,
  line,
  onRead,
  onStop,
}: {
  state: SessionState;
  on: Block[];
  line: string;
  onRead: NetworkProps["onReadBehind"];
  onStop: () => void;
}) {
  const behind = on.filter((block) => block.gateway !== null);
  if (behind.length === 0 || state.stage !== 3) return null;
  const gateway = gatewaysOf(behind);
  const run = state.gateway?.subNetwork === line ? state.gateway : null;
  const tried = behind.filter((block) => block.viaGateway || block.gatewaySilent);
  const seen = tried.filter((block) => block.viaGateway && block.state !== "unseen");
  const says =
    run !== null
      ? run.snapshot?.current
        ? T("Читання {block} через {gateway}…", { block: run.snapshot.current, gateway })
        : (run.snapshot?.asked ?? 0) === 0
          ? T("Питаю {gateway}, які блоки він бачить…", { gateway })
          : ""
      : tried.length === 0
        ? ""
        : tried.every((block) => block.gatewaySilent)
          ? T("{gateway} не відповів, блоки за ним не прочитано.", { gateway })
          : T("{gateway} бачить у своїй мережі {seen} із {asked} блоків, відповіли {answered}.", {
              gateway,
              seen: seen.length,
              asked: tried.length,
              answered: tried.filter((block) => ANSWERED.has(block.state)).length,
            });
  return (
    <div className="gateop">
      <p className="lanenote">
        {T("Ці блоки стоять за {gateway}, який передає запит далі лише за командою. Їх читають окремо від перевірки.", { gateway })}
      </p>
      {run !== null ? (
        <button className="secondary" type="button" disabled={run.stopping} onClick={onStop}>
          {T("Зупинити після цього блоку ({done}/{total})", {
            done: run.snapshot?.asked ?? 0,
            total: run.snapshot?.planned || behind.length,
          })}
        </button>
      ) : (
        <button
          className="secondary"
          type="button"
          disabled={state.gateway !== null || !state.connected || !state.here}
          onClick={(event) => onRead(event.currentTarget, line)}
        >
          {T("Прочитати ці блоки ({count})", { count: behind.length })}
        </button>
      )}
      <span className="gatesay" role="status">
        {says}
      </span>
    </div>
  );
}
