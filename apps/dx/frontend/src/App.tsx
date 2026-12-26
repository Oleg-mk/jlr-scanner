import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { Battery } from "./Battery";
import type { Car } from "./cars";
import { Configuration, type ConfigTab } from "./Configuration";
import { DialogWindow, type Dialog } from "./Dialogs";
import type { Engine } from "./engines";
import { Faults } from "./Faults";
import { History } from "./History";
import { InWork } from "./InWork";
import { Live } from "./Live";
import { Mileage } from "./Mileage";
import { Network } from "./Network";
import { Overview, type EngineChoice } from "./Overview";
import type { PageId } from "./pages";
import { startScroll, type Scroll } from "./scroll";
import { Service } from "./Service";
import type { CarSession } from "./session";
import type { Sess } from "./sessionsView";
import { Side, type Picking } from "./Side";
import { Plates, TopBar } from "./TopBar";
import { viewOf } from "./view";
import { language, setLanguage, T } from "./words";

/** The application's window over one session (ADR-0049). */
export function App({ session }: { session: CarSession }) {
  const state = useSyncExternalStore(session.subscribe, session.getState);
  const [tongue, setTongue] = useState(language);
  const [page, setPage] = useState<PageId>("overview");
  const [picking, setPicking] = useState<Picking>(null);
  const [unfolded, setUnfolded] = useState(false);
  const [block, setBlock] = useState<string | null>(null);
  const [mileageBlock, setMileageBlock] = useState<string | null>(null);
  const [batteryValue, setBatteryValue] = useState<string | null>(null);
  const [configTab, setConfigTab] = useState<ConfigTab>("cfg");
  const [configRow, setConfigRow] = useState<string | null>(null);
  const [liveBlock, setLiveBlock] = useState<string | null>(null);
  const [sessionRow, setSessionRow] = useState<string | null>(null);
  const [procRow, setProcRow] = useState<string | null>(null);
  const [comparing, setComparing] = useState(false);
  const [liveQuery, setLiveQuery] = useState("");
  const [ticked, setTicked] = useState<ReadonlySet<string>>(new Set());
  const [openFault, setOpenFault] = useState<string | null>(null);
  const [choosing, setChoosing] = useState(false);
  const [peek, setPeek] = useState<Engine | null | undefined>(undefined);
  const [dialog, setDialog] = useState<Dialog | null>(null);
  const [, tick] = useState(0);
  const root = useRef<HTMLDivElement>(null);
  const opener = useRef<HTMLElement | null>(null);
  const scroll = useRef<Scroll | null>(null);

  const view = useMemo(() => {
    // The words of the data are chosen by the language: another one is another view.
    void tongue;
    return viewOf(state);
  }, [state, tongue]);

  useEffect(() => {
    session.start();
    return () => session.stop();
  }, [session]);

  useEffect(() => {
    document.documentElement.lang = tongue;
    document.title = "ProwlOne DX";
  }, [tongue]);

  // What belongs to one car goes with it.
  const car = state.named?.car.key ?? null;
  const { stage } = state;
  useEffect(() => {
    setBlock(null);
    setMileageBlock(null);
    setBatteryValue(null);
    setConfigRow(null);
    setLiveBlock(null);
    setLiveQuery("");
    setSessionRow(null);
    setComparing(false);
    setProcRow(null);
    setTicked(new Set());
    setOpenFault(null);
    setChoosing(false);
  }, [car]);
  useEffect(() => {
    if (stage < 3) setTicked(new Set());
  }, [stage]);

  // The seconds a block has been waited for.
  const waiting = state.now !== null;
  useEffect(() => {
    if (!waiting) return;
    const timer = window.setInterval(() => tick((count) => count + 1), 1_000);
    return () => window.clearInterval(timer);
  }, [waiting]);

  useLayoutEffect(() => {
    if (root.current === null) return;
    scroll.current = startScroll(root.current);
    return () => scroll.current?.stop();
  }, []);
  useLayoutEffect(() => {
    scroll.current?.fit([page, car].join("|"), page === "overview");
  });

  const readSoftware = useCallback(() => void session.readPassports(), [session]);

  // The live values are read while their page is open on a car that has been read, and stop when it closes.
  const { connected } = state;
  useEffect(() => {
    if (page === "live" && stage === 3 && connected) void session.openLive();
    else session.closeLive();
  }, [page, stage, car, connected, session]);
  // The sessions this computer kept are read when the history's page opens.
  useEffect(() => {
    if (page === "sessions" && stage === 3) void session.readHistory();
  }, [page, stage, car, session]);
  const liveChoose = useCallback((key: string, on: boolean) => session.liveChoose(key, on), [session]);
  const liveMark = useCallback((kind: "tiles" | "chart", key: string, on: boolean) => session.liveMark(kind, key, on), [session]);
  const liveToggle = useCallback(() => session.liveToggle(), [session]);

  const go = useCallback((to: PageId) => {
    setPage(to);
    setOpenFault(null);
    window.scrollTo(0, 0);
    // The page's name takes the focus once the page is there.
    requestAnimationFrame(() => root.current?.querySelector<HTMLElement>(".screen h2")?.focus());
  }, []);

  const open = useCallback((next: Dialog, by: HTMLElement) => {
    opener.current = by;
    setDialog(next);
  }, []);
  const report = (by: HTMLElement | null, chosen?: Sess) => {
    if (view === null) return;
    if (by !== null) opener.current = by;
    setDialog({ kind: "report", state, view, session: chosen });
  };
  const close = useCallback(() => {
    setDialog(null);
    requestAnimationFrame(() => {
      if (opener.current?.isConnected) opener.current.focus();
      else root.current?.querySelector<HTMLElement>(".screen h2")?.focus();
    });
  }, []);

  const closeList = useCallback(() => {
    setChoosing(false);
    setPeek(undefined);
    requestAnimationFrame(() => root.current?.querySelector<HTMLElement>(".engbtn")?.focus());
  }, []);
  // The engine where the number does not settle it: chosen on the overview, or beside a procedure that waits for it.
  const engineChoice: EngineChoice = {
    open: choosing,
    peek,
    toggle: () => {
      setPeek(undefined);
      setChoosing(!choosing);
    },
    close: closeList,
    look: setPeek,
    choose: (engine) => {
      closeList();
      void session.chooseEngine(engine);
    },
  };
  useEffect(() => {
    if (!choosing) return;
    const outside = (event: Event) => {
      if (!(event.target instanceof Element) || event.target.closest(".engfield") === null) setChoosing(false);
    };
    const escape = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      closeList();
    };
    document.addEventListener("pointerdown", outside);
    document.addEventListener("keydown", escape);
    return () => {
      document.removeEventListener("pointerdown", outside);
      document.removeEventListener("keydown", escape);
    };
  }, [choosing, closeList]);

  const choose = (one: Car) => {
    const forModel = picking === "model" || state.model !== null || !state.connected;
    setPicking(null);
    if (forModel) {
      setUnfolded(true);
      void session.connectModel(one);
    } else void session.choose(one);
  };

  return (
    <>
      <div className="app" ref={root} inert={dialog !== null}>
        <Side
          state={state}
          view={view}
          page={page}
          onPage={setPage}
          picking={picking}
          onPicking={setPicking}
          onCar={choose}
          unfolded={unfolded}
          onUnfold={() => setUnfolded(!unfolded)}
          onIgnition={() => {
            const on = !(state.model?.ignition ?? false);
            if (on) setUnfolded(false);
            void session.switchIgnition(on);
          }}
          onScenario={(scenario) => void session.setScenario(scenario)}
          onLowBattery={() => void session.setLowBattery(!(state.model?.lowBattery ?? false))}
          onDisconnect={() => {
            setUnfolded(false);
            void session.disconnectModel();
          }}
          onPro={(by) => open({ kind: "pro" }, by)}
        />
        <main className="main">
          <TopBar
            state={state}
            view={view}
            onLanguage={(next) => {
              setLanguage(next);
              setTongue(next);
            }}
          />
          {/* The overview's own step offers the check again: one key on a page, not two. */}
          <Plates state={state} view={view} onRecheck={page === "overview" ? undefined : () => void session.recheck()} />
          <div className="workspace">
            <section className="screen visible" id={page} key={page}>
              {page === "overview" ? (
                <Overview
                  state={state}
                  view={view}
                  go={go}
                  engine={engineChoice}
                  onData={() => void session.chooseData(T("Файл даних ProwlOne"))}
                  onCode={(code) => void session.enterCode(code)}
                  onBringAgain={() => void session.bringAgain()}
                  onAskAgain={() => session.askAgain()}
                  onRecheck={() => void session.recheck()}
                  onReport={report}
                  onSave={(label) => session.saveFile(label)}
                />
              ) : page === "faults" ? (
                <Faults
                  state={state}
                  view={view}
                  go={go}
                  ticked={ticked}
                  onTick={(id, on) => {
                    const next = new Set(ticked);
                    if (on) next.add(id);
                    else next.delete(id);
                    setTicked(next);
                  }}
                  open={openFault}
                  onOpen={setOpenFault}
                  onClear={(by, blocks, chosen) => open({ kind: "clear", blocks, chosen, basis: session.basis() }, by)}
                  onRefresh={(blocks) => void session.refreshCodes(blocks)}
                />
              ) : page === "network" ? (
                <Network
                  state={state}
                  view={view}
                  go={go}
                  chosen={block}
                  onChoose={setBlock}
                  onReadBehind={(by, line) => open({ kind: "behind", line, basis: session.basis() }, by)}
                  onStopBehind={() => void session.stopBehindGateway()}
                />
              ) : page === "mileage" ? (
                <Mileage state={state} view={view} go={go} chosen={mileageBlock} onChoose={setMileageBlock} />
              ) : page === "configuration" ? (
                <Configuration
                  state={state}
                  view={view}
                  go={go}
                  tab={configTab}
                  onTab={(next) => {
                    setConfigTab(next);
                    setConfigRow(null);
                  }}
                  chosen={configRow}
                  onChoose={setConfigRow}
                  onOpen={readSoftware}
                />
              ) : page === "battery" ? (
                <Battery state={state} view={view} go={go} chosen={batteryValue} onChoose={setBatteryValue} />
              ) : page === "tests" ? (
                <Service
                  state={state}
                  view={view}
                  go={go}
                  engine={engineChoice}
                  chosen={procRow}
                  onChoose={setProcRow}
                  onRun={(proc, name, by) => open({ kind: "routine", proc, name, basis: session.basis() }, by)}
                  onRefresh={(blocks) => void session.refreshCodes(blocks)}
                  onPro={(by) => open({ kind: "pro" }, by)}
                />
              ) : page === "sessions" ? (
                <History
                  state={state}
                  view={view}
                  go={go}
                  chosen={sessionRow}
                  onChoose={(key) => {
                    setSessionRow(key);
                    setComparing(false);
                  }}
                  comparing={comparing}
                  onCompare={setComparing}
                  onReport={(chosen, by) => report(by, chosen)}
                  onPro={(by) => open({ kind: "pro" }, by)}
                />
              ) : page === "live" ? (
                <Live
                  state={state}
                  view={view}
                  go={go}
                  block={liveBlock}
                  onBlock={setLiveBlock}
                  query={liveQuery}
                  onQuery={setLiveQuery}
                  onChoose={liveChoose}
                  onMark={liveMark}
                  onToggle={liveToggle}
                />
              ) : (
                <InWork page={page} go={go} />
              )}
            </section>
          </div>
        </main>
      </div>
      {dialog !== null ? (
        <DialogWindow
          dialog={dialog}
          session={session}
          state={state}
          view={view}
          onClose={close}
          onReport={() => report(null)}
        />
      ) : null}
    </>
  );
}
