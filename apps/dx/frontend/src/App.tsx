import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { Battery } from "./Battery";
import type { Car } from "./cars";
import { Cause } from "./Cause";
import { heldOf, type Lead } from "./causesView";
import { Configuration, type ConfigTab } from "./Configuration";
import type { HeldFaultCode } from "./contracts.generated";
import { DialogWindow, type Dialog } from "./Dialogs";
import type { Engine } from "./engines";
import { Faults, type FaultsBy } from "./Faults";
import { History } from "./History";
import { InWork } from "./InWork";
import { Live } from "./Live";
import { Mileage } from "./Mileage";
import { Network } from "./Network";
import { Overview, type EngineChoice } from "./Overview";
import type { PageId } from "./pages";
import type { Go } from "./parts";
import { standing, startScroll, type Scroll } from "./scroll";
import { Service, type ServiceTab } from "./Service";
import type { CarSession } from "./session";
import type { Sess } from "./sessionsView";
import { Side, type Picking } from "./Side";
import { stepsTo } from "./steps";
import { Plates, TopBar } from "./TopBar";
import { keyOfFault, viewOf } from "./view";
import { Closed, type Hands } from "./Waits";
import { language, setLanguage, T, W } from "./words";

/** The application's window over one session (ADR-0049). */
export function App({ session }: { session: CarSession }) {
  const state = useSyncExternalStore(session.subscribe, session.getState);
  const [tongue, setTongue] = useState(language);
  const [page, setPage] = useState<PageId>("overview");
  // The pages whose own keys led on to the open one, the nearest last, each with what stands it again as it was left.
  const [trail, setTrail] = useState<ReadonlyArray<{ page: PageId; stand: () => void; within?: { label: string; undo: () => void } }>>([]);
  const [picking, setPicking] = useState<Picking>(null);
  const [unfolded, setUnfolded] = useState(false);
  const [block, setBlock] = useState<string | null>(null);
  const [mileageBlock, setMileageBlock] = useState<string | null>(null);
  const [batteryValue, setBatteryValue] = useState<string | null>(null);
  const [configTab, setConfigTab] = useState<ConfigTab>("cfg");
  const [configRow, setConfigRow] = useState<string | null>(null);
  const [liveBlock, setLiveBlock] = useState<string | null>(null);
  const [sessionRow, setSessionRow] = useState<string | null>(null);
  const [serviceTab, setServiceTab] = useState<ServiceTab>("run");
  const [procRow, setProcRow] = useState<string | null>(null);
  const [wholeRow, setWholeRow] = useState<string | null>(null);
  const [comparing, setComparing] = useState(false);
  const [liveQuery, setLiveQuery] = useState("");
  const [ticked, setTicked] = useState<ReadonlySet<string>>(new Set());
  const [openFault, setOpenFault] = useState<string | null>(null);
  const [faultsBy, setFaultsBy] = useState<FaultsBy>("blocks");
  const [complaints, setComplaints] = useState<string[]>([]);
  const [everyComplaint, setEveryComplaint] = useState<boolean | null>(null);
  const [complaintTyped, setComplaintTyped] = useState("");
  const [choosing, setChoosing] = useState(false);
  const [peek, setPeek] = useState<Engine | undefined>(undefined);
  const [dialog, setDialog] = useState<Dialog | null>(null);
  const [, tick] = useState(0);
  const root = useRef<HTMLDivElement>(null);
  const opener = useRef<HTMLElement | null>(null);
  /** The page a person is on the way to, while a key of its steps has led them to the code's field or to the list of models. */
  const onWay = useRef<{ page: PageId; to: "code" | "model" } | null>(null);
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
    setTrail([]);
    setBlock(null);
    setMileageBlock(null);
    setBatteryValue(null);
    setConfigRow(null);
    setLiveBlock(null);
    setLiveQuery("");
    setSessionRow(null);
    setComparing(false);
    setProcRow(null);
    setWholeRow(null);
    setTicked(new Set());
    setOpenFault(null);
    setComplaints([]);
    setEveryComplaint(null);
    setComplaintTyped("");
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
  // The service procedures are asked for when their page opens; another engine has others.
  const motor = state.named?.engine?.id ?? null;
  useEffect(() => {
    if (page === "tests" && stage === 3) void session.readProcedures();
  }, [page, stage, car, motor, session]);
  // What to complain of, and what comes of it, are worked out for the codes the car has now.
  const heldText = view === null ? "[]" : JSON.stringify(heldOf(view));
  const held = useMemo(() => JSON.parse(heldText) as HeldFaultCode[], [heldText]);
  useEffect(() => {
    if (page === "cause" && stage === 3) void session.readComplaints(held);
  }, [page, stage, car, motor, held, session]);
  useEffect(() => {
    if (page === "cause" && stage === 3) void session.readCauses(held, complaints);
  }, [page, stage, car, motor, held, complaints, session]);
  // What may be wrong where the car keeps its codes is there before a code is opened.
  useEffect(() => {
    if (stage === 3) void session.readFaultCauses(held);
  }, [stage, car, held, session]);
  // The sessions this computer kept are read when the history's page opens.
  useEffect(() => {
    if (page === "sessions" && stage === 3) void session.readHistory();
  }, [page, stage, car, session]);
  const liveChoose = useCallback((key: string, on: boolean) => session.liveChoose(key, on), [session]);
  const liveMark = useCallback((kind: "tiles" | "chart", key: string, on: boolean) => session.liveMark(kind, key, on), [session]);
  const liveToggle = useCallback(() => session.liveToggle(), [session]);

  const show = useCallback((to: PageId, then?: () => void) => {
    setPage(to);
    setOpenFault(null);
    // The page's name takes the focus once the page is there.
    requestAnimationFrame(then ?? (() => root.current?.querySelector<HTMLElement>(".screen h2")?.focus({ preventScroll: true })));
  }, []);
  /**
   * A page that has nothing to show yet is not gone to, by the menu or by a page's own key: the window over this one says
   * what is to be done first (2026-12-27).
   */
  const isRefused = useCallback(
    (to: PageId): boolean => {
      if (stepsTo(to, state) === null) return false;
      opener.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      onWay.current = null;
      setDialog({ kind: "first", page: to });
      return true;
    },
    [state],
  );
  const go = useMemo<Go>(() => {
    const last = trail.at(-1);
    const leave = (within?: { label: string; undo: () => void }) => {
      if (root.current !== null) setTrail([...trail, { page, stand: standing(root.current), within }]);
    };
    return Object.assign(
      (to: PageId) => {
        if (isRefused(to)) return;
        leave();
        show(to);
      },
      {
        within: (label: string, undo: () => void) => {
          leave({ label, undo });
          show(page);
        },
        turn: (to: PageId) => {
          if (isRefused(to)) return;
          setTrail([]);
          show(to);
        },
        back:
          last === undefined
            ? null
            : {
                page: last.page,
                label: last.within?.label ?? null,
                press: () => {
                  setTrail(trail.slice(0, -1));
                  last.within?.undo();
                  show(last.page, last.stand);
                },
              },
      },
    );
  }, [page, trail, show, isRefused]);

  /** From a reset that is not run to the procedure it is a step of, in the other list of the same page. */
  const showWhole = (key: string) => {
    go.within(W("Повернутися до самотестів і скидань"), () => setServiceTab("run"));
    setWholeRow(key);
    setServiceTab("whole");
  };

  /** From the list of sessions to two of them side by side, and back by the cross beside them. */
  const compare = (on: boolean) => {
    if (on) go.within(W("Повернутися до переліку сесій"), () => setComparing(false));
    else setTrail(trail.filter((one) => one.within === undefined));
    setComparing(on);
  };

  /** From a cause to where it is seen or done: the code, the procedure's steps, the block's own test. */
  const follow = (lead: Lead) => {
    go(lead.to === "fault" ? "faults" : "tests");
    if (lead.to === "fault") setOpenFault(keyOfFault(lead.fault, view?.faults ?? []));
    else if (lead.to === "procedure") {
      setWholeRow(lead.id);
      setServiceTab("whole");
    } else {
      setProcRow(lead.key);
      setServiceTab("run");
    }
  };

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
  // The page that was pressed too early opens by itself after the last step.
  const wanted = dialog?.kind === "first" ? dialog.page : null;
  const isReady = wanted !== null && stepsTo(wanted, state) === null;
  useEffect(() => {
    if (!isReady || wanted === null) return;
    setDialog(null);
    setTrail([]);
    show(wanted);
  }, [isReady, wanted, show]);

  // A car that does not name its engine is asked about at once: nothing else is done before it is chosen.
  const { doing } = state;
  useEffect(() => {
    if (doing === "engine") setChoosing(true);
  }, [doing]);
  // The engine where the number does not settle it: chosen on the overview, or among the steps to a closed page.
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
  const covered = dialog !== null;
  useEffect(() => {
    // What is pressed in a window over the page is not pressed in the list under it.
    if (!choosing || covered) return;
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
  }, [choosing, covered, closeList]);

  /** The steps come back once what a key of theirs led to is done. */
  const goOn = useCallback((from: "code" | "model") => {
    const way = onWay.current;
    if (way?.to !== from) return;
    onWay.current = null;
    setDialog({ kind: "first", page: way.page });
  }, []);
  const isDataReady = state.data.state === "ready";
  useEffect(() => {
    if (isDataReady) goOn("code");
  }, [isDataReady, goOn]);

  /** What the keys of the steps do, on a closed page and in the window over another one. */
  const hands: Hands = {
    onCode: () => {
      onWay.current = wanted === null ? null : { page: wanted, to: "code" };
      setDialog(null);
      setTrail([]);
      show("overview", () => root.current?.querySelector<HTMLElement>(".codeform input")?.focus());
    },
    onBringAgain: () => void session.bringAgain(),
    onAskAgain: () => session.askAgain(),
    onModel: () => {
      onWay.current = wanted === null ? null : { page: wanted, to: "model" };
      setDialog(null);
      setPicking("model");
    },
    onIgnition: () => void session.switchIgnition(true),
  };
  const steps = stepsTo(page, state);

  const choose = (one: Car) => {
    const forModel = picking === "model" || state.model !== null || !state.connected;
    setPicking(null);
    if (forModel) {
      setUnfolded(true);
      void session.connectModel(one);
      goOn("model");
    } else void session.choose(one);
  };

  return (
    <>
      <div className="app" ref={root} inert={dialog !== null}>
        <Side
          state={state}
          view={view}
          page={page}
          isClosed={(one) => stepsTo(one, state) !== null}
          onPage={(to) => {
            if (to === page || isRefused(to)) return;
            onWay.current = null;
            setTrail([]);
            setPage(to);
          }}
          picking={picking}
          onPicking={(next) => {
            onWay.current = null;
            setPicking(next);
          }}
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
                  onBringAgain={hands.onBringAgain}
                  onAskAgain={hands.onAskAgain}
                  onIgnition={hands.onIgnition}
                  onRecheck={() => void session.recheck()}
                  onReport={report}
                  onSave={(label) => session.saveFile(label)}
                />
              ) : steps !== null || view === null ? (
                <Closed {...hands} page={page} go={go} steps={steps ?? []} state={state} view={view} engine={engineChoice} />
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
                  by={faultsBy}
                  onBy={setFaultsBy}
                  onClear={(by, blocks, chosen) => open({ kind: "clear", blocks, chosen, basis: session.basis() }, by)}
                  onRefresh={(blocks) => void session.refreshCodes(blocks)}
                />
              ) : page === "cause" ? (
                <Cause
                  state={state}
                  view={view}
                  go={go}
                  chosen={complaints}
                  onChoose={setComplaints}
                  all={everyComplaint}
                  onAll={setEveryComplaint}
                  typed={complaintTyped}
                  onType={setComplaintTyped}
                  onLead={follow}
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
                  tab={serviceTab}
                  onTab={(next) => {
                    setServiceTab(next);
                    setTrail(trail.filter((one) => one.within === undefined));
                  }}
                  chosen={procRow}
                  onChoose={setProcRow}
                  whole={wholeRow}
                  onWhole={setWholeRow}
                  onShow={showWhole}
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
                  onCompare={compare}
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
          hands={{ ...hands, engine: engineChoice }}
          onClose={close}
          onReport={() => report(null)}
        />
      ) : null}
    </>
  );
}
