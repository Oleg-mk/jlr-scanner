import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { AdBlue } from "./AdBlue";
import { Battery } from "./Battery";
import { Cause } from "./Cause";
import { heldOf, type Lead } from "./causesView";
import { Configuration, type ConfigTab } from "./Configuration";
import type { HeldFaultCode, KeptSession } from "./contracts.generated";
import { DialogWindow, type Dialog } from "./Dialogs";
import { EnginePage } from "./EnginePage";
import type { Engine } from "./engines";
import { Faults, type FaultsBy } from "./Faults";
import { Gearbox, type GearboxPart } from "./Gearbox";
import { History } from "./History";
import { InWork } from "./InWork";
import { Live } from "./Live";
import { Mileage, type MileagePart } from "./Mileage";
import { ModelPage } from "./ModelPage";
import { Network } from "./Network";
import { Overview, type EngineChoice } from "./Overview";
import type { Subject } from "./liveView";
import { ENGINE_CHECKS, ENGINE_NAMES, isEngineCheck, isMade, isMemory, pageOfPlace, type EngineCheck, type Goal, type Memory, type PageId, type Place, type Trial } from "./pages";
import type { Go } from "./parts";
import { bringUp, standAt, standing, startScroll, type Scroll } from "./scroll";
import { Service, type ServiceTab } from "./Service";
import type { CarSession } from "./session";
import type { Sess } from "./sessionsView";
import { Side } from "./Side";
import { lackOf, offerOf, stepsTo } from "./steps";
import { StopStart } from "./StopStart";
import { Plates, TopBar } from "./TopBar";
import { keyOfFault, viewOf } from "./view";
import { Closed, type Hands } from "./Waits";
import { language, setLanguage, T, W } from "./words";

/** A page that is a check made with the car in hand, or holds such checks as its views. */
const isTrial = (page: PageId): page is Extract<PageId, Trial> | "engine" => page === "engine" || (isMade(page) && !isMemory(page));

/** The application's window over one session (ADR-0049). */
export function App({ session }: { session: CarSession }) {
  const state = useSyncExternalStore(session.subscribe, session.getState);
  const [tongue, setTongue] = useState(language);
  const [page, setPage] = useState<PageId>("overview");
  // The pages whose own keys led on to the open one, the nearest last, each with what stands it again as it was left.
  const [trail, setTrail] = useState<
    ReadonlyArray<{ page: PageId; stand: () => void; fault: string | null; check: EngineCheck | null; within?: { label: string; undo: () => void } }>
  >([]);
  const [picking, setPicking] = useState(false);
  const [block, setBlock] = useState<string | null>(null);
  const [mileagePart, setMileagePart] = useState<MileagePart>("mileage");
  const [mileageBlock, setMileageBlock] = useState<string | null>(null);
  const [crash, setCrash] = useState<number | null>(null);
  const [batteryValue, setBatteryValue] = useState<string | null>(null);
  const [configTab, setConfigTab] = useState<ConfigTab>("cfg");
  const [configRow, setConfigRow] = useState<string | null>(null);
  const [liveBlock, setLiveBlock] = useState<string | null>(null);
  const [sessionRow, setSessionRow] = useState<string | null>(null);
  const [serviceTab, setServiceTab] = useState<ServiceTab>("run");
  const [procRow, setProcRow] = useState<string | null>(null);
  const [wholeRow, setWholeRow] = useState<string | null>(null);
  const [comparing, setComparing] = useState(false);
  const [everySession, setEverySession] = useState(false);
  const [sessionTyped, setSessionTyped] = useState("");
  const [gearboxPart, setGearboxPart] = useState<GearboxPart>("clutches");
  /** The engine's check a person has opened; until then its page opens with the first this engine has. */
  const [engineChosen, setEngineChosen] = useState<EngineCheck | null>(null);
  const [liveQuery, setLiveQuery] = useState("");
  const [liveBeyond, setLiveBeyond] = useState<string | null>(null);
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
  /** What a person is on the way to, while a key of its steps has led them to the code's field or to the digital model. */
  const onWay = useRef<{ place: Place; to: "code" | "model" } | null>(null);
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
  // The digital model is changed to see the page one came from with it: the way back to that page stays.
  const openPage = useRef(page);
  useEffect(() => {
    openPage.current = page;
  }, [page]);
  // Every car's sessions, where the card opens them; without a car that was checked there are those alone (Professional).
  const isEvery = state.isPro && (everySession || stage < 3);
  const isEveryOpen = page === "sessions" && isEvery && stepsTo("sessions", state) === null;
  const everyOpen = useRef(isEveryOpen);
  useEffect(() => {
    everyOpen.current = isEveryOpen;
    // A car that comes while they are looked at takes nobody away from them.
    if (isEveryOpen) setEverySession(true);
  }, [isEveryOpen]);
  useEffect(() => {
    if (isEveryOpen) void session.readEverySession();
  }, [isEveryOpen, stage, session]);
  useEffect(() => {
    if (openPage.current !== "model") setTrail([]);
    setBlock(null);
    setMileageBlock(null);
    setCrash(null);
    setBatteryValue(null);
    setConfigRow(null);
    setLiveBlock(null);
    setLiveQuery("");
    setLiveBeyond(null);
    if (everyOpen.current) setSessionRow((row) => (row === "now" ? null : row));
    else {
      setSessionRow(null);
      setComparing(false);
      setEverySession(false);
      setSessionTyped("");
    }
    setProcRow(null);
    setWholeRow(null);
    setGearboxPart("clutches");
    setEngineChosen(null);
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
    scroll.current?.fit(page === "model" ? page : [page, car].join("|"), page === "overview" || isTrial(page));
  });

  const readSoftware = useCallback(() => void session.readPassports(), [session]);
  const readCauses = useCallback((codes: HeldFaultCode[]) => void session.readFaultCauses(codes), [session]);
  const readWhole = useCallback((kept: KeptSession) => void session.readWhole(kept), [session]);

  // The live values are read while their page is open on a car that has been read, and stop when it closes.
  const { connected } = state;
  useEffect(() => {
    if (page === "live" && stage === 3 && connected) void session.openLive();
    else session.closeLive();
  }, [page, stage, car, connected, session]);
  // Which of its checks the engine's page shows: the one a person has opened, or else the first that has something to show.
  const isCheckOpen = (one: EngineCheck) => stepsTo(one, state) === null;
  const engineCheck = (engineChosen !== null && isCheckOpen(engineChosen) ? engineChosen : ENGINE_CHECKS.find(isCheckOpen)) ?? "misfire";
  // A check made with the car goes on while it is open on a car in hand (ADR-0055 to ADR-0059, ADR-0067); of those that stand on
  // one page, the one whose view is open.
  const trial: Trial | null = page === "engine" ? engineCheck : isTrial(page) ? page : null;
  const own: keyof CarSession["checks"] | null = trial === "gearbox" && gearboxPart === "gears" && state.gearsOffer === true ? "gears" : trial;
  const tried = trial !== null && stage === 3 && connected && state.here && offerOf(trial, state) === "READY" ? own : null;
  useEffect(() => {
    if (tried === null) return;
    const check = session.checks[tried];
    check.open();
    return () => check.close();
  }, [tried, car, session]);
  // What one block alone remembers is asked for when its view is first opened, and then stands (ADR-0060, ADR-0065, ADR-0068). A car
  // read anew begins at the mileage: nothing is asked of it that a person has not opened.
  const isPartClosed = stepsTo(mileagePart, state) !== null;
  useEffect(() => {
    if (!isPartClosed) return;
    setMileagePart("mileage");
    setCrash(null);
  }, [isPartClosed]);
  const recall = useCallback(
    (part: Memory) => void { crashes: () => session.readCrashes(), alarm: () => session.readAlarm(), terrain: () => session.readTerrain() }[part](),
    [session],
  );
  const due = page === "mileage" && mileagePart !== "mileage" && !isPartClosed && state[mileagePart] === null ? mileagePart : null;
  useEffect(() => {
    if (due !== null) recall(due);
  }, [due, recall]);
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
  // What may be wrong where the car keeps its codes, and what to look at live for them, are there before a code is opened.
  useEffect(() => {
    if (stage === 3) void session.readFaultCauses(held);
  }, [stage, car, motor, held, session]);
  useEffect(() => {
    if (stage === 3) void session.readLists();
  }, [stage, car, motor, session]);
  // The sessions this computer kept are read when the history's page opens, and for the chain, which is told from one to the next.
  const isOfPast = page === "sessions" || (page === "engine" && engineCheck === "chain");
  useEffect(() => {
    if (isOfPast && stage === 3) void session.readHistory();
  }, [isOfPast, stage, car, session]);
  const liveChoose = useCallback((key: string, on: boolean) => session.liveChoose(key, on), [session]);
  const liveMark = useCallback((kind: "tiles" | "chart", key: string, on: boolean) => session.liveMark(kind, key, on), [session]);
  const liveToggle = useCallback(() => session.liveToggle(), [session]);
  const liveAsk = useCallback((block: string) => void session.askBeyond(block), [session]);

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
    (to: Place): boolean => {
      if (stepsTo(to, state) === null) return false;
      opener.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      onWay.current = null;
      setDialog({ kind: "first", place: to });
      return true;
    },
    [state],
  );
  const go = useMemo<Go>(() => {
    const last = trail.at(-1);
    const leave = (within?: { label: string; undo: () => void }) => {
      if (root.current !== null) setTrail([...trail, { page, stand: standing(root.current), fault: openFault, check: page === "engine" ? engineCheck : null, within }]);
    };
    return Object.assign(
      (to: Goal) => {
        if (isRefused(to)) return;
        leave();
        if (isEngineCheck(to)) setEngineChosen(to);
        show(pageOfPlace(to));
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
        lacks: (to: Goal) => lackOf(to, state) !== null,
        back:
          last === undefined
            ? null
            : {
                page: last.page,
                label: last.within?.label ?? (last.check === null ? null : ENGINE_NAMES[last.check].back),
                press: () => {
                  setTrail(trail.slice(0, -1));
                  last.within?.undo();
                  if (last.check !== null) setEngineChosen(last.check);
                  show(last.page, last.stand);
                  setOpenFault(last.fault);
                },
              },
      },
    );
  }, [page, trail, openFault, engineCheck, show, isRefused, state]);

  /** From a reset that is not run to the procedure it is a step of, in the other list of the same page. */
  const showWhole = (key: string) => {
    go.within(W("Повернутися до самотестів і скидань"), () => setServiceTab("run"));
    setWholeRow(key);
    setServiceTab("whole");
  };

  /** To the live values of a code, or to a sensor that is to be tried. */
  const lookAt = (of: Subject) => {
    session.lookAt(of);
    go("live");
  };

  /** From the gearbox's clutches to its gears, the other view of the same page. */
  const showGears = () => {
    go.within(W("Повернутися до фрикціонів коробки"), () => setGearboxPart("clutches"));
    setGearboxPart("gears");
  };

  /** From the counters of its modes to the mileage of every block, the first view of the same page. */
  const showMileage = () => {
    go.within(W("Повернутися до бездоріжжя"), () => setMileagePart("terrain"));
    setMileagePart("mileage");
  };

  /** From the list of sessions to two of them side by side, and back by the cross beside them. */
  const compare = (on: boolean) => {
    if (on) go.within(W("Повернутися до переліку сесій"), () => setComparing(false));
    else setTrail(trail.filter((one) => one.within === undefined));
    setComparing(on);
  };

  /** A session's file from another computer: it is looked at in every car's list, or where its details would stand it is said why not. */
  const openFile = async () => {
    const key = await session.openFile(T("Файл сесії ProwlOne"));
    // The choice was cancelled: what is looked at stays.
    if (key === null && session.getState().file === null) return;
    compare(false);
    setSessionRow(key);
    if (key !== null) {
      setEverySession(true);
      setSessionTyped("");
    }
    // Its row may lie under the list's edge, and the words why there is none under the whole list where the window is small.
    requestAnimationFrame(() => {
      const row = root.current?.querySelector<HTMLElement>(".sstable tr.sel");
      const list = row?.closest<HTMLElement>(".tablewrap");
      const details = root.current?.querySelector<HTMLElement>(".sspanel");
      if (row && list) standAt(list, row);
      else if (key === null && details) bringUp(details);
    });
  };

  /** From a cause to where it is seen or done: the code, the page of a check or a view of it, the procedure's steps, the block's own test. */
  const follow = (lead: Lead) => {
    if (lead.to === "page") {
      if (isRefused(lead.page)) return;
      if (isMemory(lead.page)) setMileagePart(lead.page);
      return go(isEngineCheck(lead.page) ? lead.page : pageOfPlace(lead.page));
    }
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
    if (dialog?.kind === "pro" && dialog.back !== undefined) return setDialog(dialog.back);
    setDialog(null);
    requestAnimationFrame(() => {
      if (opener.current?.isConnected) opener.current.focus();
      else root.current?.querySelector<HTMLElement>(".screen h2")?.focus();
    });
  }, [dialog]);

  const closeList = useCallback(() => {
    setChoosing(false);
    setPeek(undefined);
    requestAnimationFrame(() => root.current?.querySelector<HTMLElement>(".engbtn")?.focus());
  }, []);
  // What was pressed too early opens by itself after the last step.
  const wanted = dialog?.kind === "first" ? dialog.place : null;
  const isReady = wanted !== null && stepsTo(wanted, state) === null;
  useEffect(() => {
    if (!isReady || wanted === null) return;
    setDialog(null);
    setTrail([]);
    if (isMemory(wanted)) setMileagePart(wanted);
    if (isEngineCheck(wanted)) setEngineChosen(wanted);
    if (wanted === "own") setEverySession(false);
    show(pageOfPlace(wanted));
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
    setDialog({ kind: "first", place: way.place });
  }, []);
  /** To the digital model, from wherever a car is wanted; on its own page the press leads to the catalogue's search. */
  const toModel = (wanted: Place | null) => {
    onWay.current = wanted === null ? null : { place: wanted, to: "model" };
    if (page === "model") root.current?.querySelector<HTMLElement>(".mfind")?.focus();
    else go("model");
  };
  const isDataReady = state.data.state === "ready";
  useEffect(() => {
    if (isDataReady) goOn("code");
  }, [isDataReady, goOn]);

  /** What the keys of the steps do, on a closed page and in the window over another one. */
  const hands: Hands = {
    onCode: () => {
      onWay.current = wanted === null ? null : { place: wanted, to: "code" };
      setDialog(null);
      setTrail([]);
      show("overview", () => root.current?.querySelector<HTMLElement>(".codeform input")?.focus());
    },
    onBringAgain: () => void session.bringAgain(),
    onAskAgain: () => session.askAgain(),
    onModel: () => {
      setDialog(null);
      toModel(wanted);
    },
    onIgnition: () => void session.switchIgnition(true),
    onGearbox: (automatic) => void session.chooseGearbox(automatic),
  };
  const steps = stepsTo(page, state);

  // The list is for the car on the cable alone: it goes with the cable.
  const hasCar = connected && state.model === null;
  useEffect(() => {
    if (!hasCar) setPicking(false);
  }, [hasCar]);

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
          picking={picking && hasCar}
          onPicking={(next) => {
            onWay.current = null;
            setPicking(next);
          }}
          onCar={(one) => {
            setPicking(false);
            void session.choose(one);
          }}
          onModel={() => toModel(null)}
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
          {/* The overview's own step offers the check again: one key on a page, not two. The model's page says all of it itself. */}
          {page === "model" && state.model !== null ? null : (
            <Plates
              state={state}
              view={view}
              onRecheck={page === "overview" ? undefined : () => void session.recheck()}
              onModel={() => toModel(null)}
              onWhat={(by) => open({ kind: "what" }, by)}
            />
          )}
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
              ) : page === "model" && steps === null ? (
                <ModelPage
                  state={state}
                  view={view}
                  go={go}
                  onCar={(one, engine) => {
                    // The car on the cable is being checked, or was read: that is not ended by a press on a picture.
                    if (state.model !== null || stage < 2) return void session.connectModel(one, engine);
                    opener.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
                    setDialog({ kind: "model", car: one });
                  }}
                  onEngine={(engine) => void session.chooseEngine(engine)}
                  onScenario={(scenario) => void session.setScenario(scenario)}
                  onLowBattery={(low) => void session.setLowBattery(low)}
                  onIgnition={(on) => {
                    void session.switchIgnition(on);
                    if (!on) return;
                    // Its check is seen on the overview, and a page that was asked for opens over it by itself.
                    setTrail([]);
                    show("overview");
                    goOn("model");
                  }}
                  onAgain={hands.onBringAgain}
                  onDisconnect={() => void session.disconnectModel()}
                />
              ) : page === "sessions" && steps === null ? (
                <History
                  state={state}
                  view={stage === 3 ? view : null}
                  go={go}
                  isEvery={isEvery}
                  onEvery={(next) => {
                    if (next || !isRefused("own")) setEverySession(next);
                  }}
                  query={sessionTyped}
                  onQuery={setSessionTyped}
                  onWhole={readWhole}
                  onFile={() => void openFile()}
                  chosen={sessionRow}
                  onChoose={(key) => {
                    session.forgetFile();
                    setSessionRow(key);
                    setComparing(false);
                  }}
                  comparing={comparing}
                  onCompare={compare}
                  onReport={(chosen, by, who) => (who === undefined || chosen.current ? report(by, chosen) : open({ kind: "kept", session: chosen, who }, by))}
                  onPro={(by) => open({ kind: "pro" }, by)}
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
                  onLive={({ block: of, code }) => lookAt({ block: of, code })}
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
                <Mileage
                  state={state}
                  view={view}
                  go={go}
                  part={isPartClosed ? "mileage" : mileagePart}
                  isClosed={(part) => stepsTo(part, state) !== null}
                  onPart={(next) => {
                    if (isRefused(next)) return;
                    setMileagePart(next);
                    setTrail(trail.filter((one) => one.within === undefined));
                  }}
                  chosen={mileageBlock}
                  onChoose={setMileageBlock}
                  crash={crash}
                  onCrash={setCrash}
                  onRead={(part) => {
                    setCrash(null);
                    recall(part);
                  }}
                  onReport={report}
                  onLive={lookAt}
                  onMileage={showMileage}
                />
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
              ) : page === "stopstart" ? (
                <StopStart state={state} go={go} onBegin={() => void session.checks.stopstart.begin()} onStop={() => void session.checks.stopstart.end()} />
              ) : page === "engine" ? (
                <EnginePage
                  state={state}
                  view={view}
                  go={go}
                  check={engineCheck}
                  isClosed={(one) => !isCheckOpen(one)}
                  onCheck={(next) => {
                    if (next === engineCheck || isRefused(next)) return;
                    setEngineChosen(next);
                    // The way back led to the view that was left by hand.
                    setTrail(trail.filter((one) => one.page !== "engine"));
                  }}
                  onBegin={() => void session.checks[engineCheck].begin()}
                  onStop={() => void session.checks[engineCheck].end()}
                  onCauses={readCauses}
                  onReport={report}
                />
              ) : page === "gearbox" ? (
                <Gearbox
                  state={state}
                  go={go}
                  part={gearboxPart}
                  onPart={(next) => {
                    setGearboxPart(next);
                    setTrail(trail.filter((one) => one.within === undefined));
                  }}
                  onGears={showGears}
                  onBegin={() => void session.checks[own === "gears" ? own : "gearbox"].begin()}
                  onStop={() => void session.checks[own === "gears" ? own : "gearbox"].end()}
                  onReport={report}
                />
              ) : page === "adblue" ? (
                <AdBlue
                  state={state}
                  go={go}
                  onBegin={() => void session.checks.adblue.begin()}
                  onDrive={() => void session.driveAdBlue()}
                  onStop={() => void session.checks.adblue.end()}
                  onReport={report}
                />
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
              ) : page === "live" ? (
                <Live
                  state={state}
                  view={view}
                  go={go}
                  block={liveBlock}
                  onBlock={setLiveBlock}
                  query={liveQuery}
                  onQuery={setLiveQuery}
                  beyondOf={liveBeyond}
                  onBeyondOf={setLiveBeyond}
                  onAsk={liveAsk}
                  onChoose={liveChoose}
                  onMark={liveMark}
                  onToggle={liveToggle}
                  onPutAway={() => session.lookAt(null)}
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
          onPro={(back) => setDialog({ kind: "pro", back })}
        />
      ) : null}
    </>
  );
}
