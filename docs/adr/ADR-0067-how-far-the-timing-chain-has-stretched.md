# ADR-0067: How far the timing chain has stretched

- Status: **Accepted, 2027-01-02**, on the owner's «Так, будуємо» to the drawings of the page «Двигун» in
  ProwlOne DX.
- Refines: `ADR-0056` and `ADR-0058`, whose pages become two views of one page, as they were accepted, and this
  check its third. Amends `ADR-0062` (the report before buying has one topic more where the engine has the check)
  and `ADR-0049` (the digital model has one more trouble). `ADR-0036` is not touched: nothing is written.
- Scope: a new kind of read, where its addresses come from, when it is made, what its two numbers mean and what
  is not claimed of them, and where ProwlOne DX shows it. The safety class is `READ_ONLY`.

## Context

The timing chain of the 2.0 diesel made since about 2015 wears, and an engine whose chain has gone too far can
meet its own valves. SDD has a check of it in ten of its 55 service menus. It tells the mechanic "passed" or
"failed" and keeps the numbers to itself. Nothing else of SDD's leads there, not even the code for a camshaft and
a crankshaft that do not agree.

The two angles it goes by have no identifier. They lie in the memory of the engine's module, in another place in
every version of its software, and are read with `ReadMemoryByAddress` (`0x23`), a service this product did not
have.

## Decision

1. **A read of memory is a read of two places and of no other.** `uds::ReadMemoryByAddressRequest` can be made
   only by `uds-execution`, from a place the library names for the software the module itself has just named.
   There is no call that takes an address: not in the core, not in a shell, not in the window. The architecture
   guard holds all three.
2. **The extended session is opened for these reads alone.** SDD asks for them in it. The module is taken into it
   (`10 03`), the two places are read one right after another, and it is put back into its ordinary session
   (`10 01`) whether they came or not. Nothing is unlocked, started or written in between.
3. **A place is of its software alone.** What the module calls its software is asked first, by the identifier SDD
   asks for first, and by the older one where the first is not among those it knows. SDD asks for the name last;
   here an engine whose software is unknown is told so at once, and nobody warms it up for nothing. No place is
   guessed at from a name that is like another.
4. **A place is of its link as well.** Where the cable was taken up again there may be another car at its end: the
   name is asked anew, and places found over one link are not read over another.
5. **The engine is to run and to be warm.** From 60 °C of coolant, which is SDD's; and ten seconds of running
   before the angles are read, which is ours, for one that has only just started has had no time to work them out.
   The person is told one thing at a time, and the numbers are read by themselves as soon as they can be.
6. **What the numbers mean is SDD's.** The stretch is the camshaft's own angle less its average, in order from
   −1.0° to 7.0°; the camshaft's shift is the first of them, in order from −6.0° to 10.0°, and past that a piston
   may hit a valve. So are the bounds within which either can be believed. Two angles that are both exactly nought
   are not believed either, which is ours: it is what a place that was never filled reads as. This is
   `SOURCE_BACKED`, and not confirmed on a car.
7. **The worst is said first**: the shift before the stretch. A number past its limit by less than can be shown is
   not shown as standing at it.
8. **The advice is SDD's**: one that was not replaced lately is to be replaced as an assembly, and one that was is
   a matter for whoever did it. That the engine is to be stopped where a piston may hit a valve is ours.
9. **What is added to SDD**: the two numbers in degrees against their limits; how the first has grown from session
   to session, by days and kilometres; when to look again; a key from the codes `P0016` and `P0017` of that module.
   The code leads to the check and proves nothing of the chain by itself, and the window says no more than that.
10. **One page for what is made of the engine itself.** The window's menu has no room for a sixteenth name, and no
    engine has all three checks: those of misfires and of the mixture are of petrol engines. «Двигун» holds them as
    three views. It opens with the first this engine has; a view that is not for this engine is locked and says
    why, and where none is the page itself is closed.
11. **It is recorded**: `prowlone.timing-chain-check`, operation `TIMING_CHAIN_CHECK`, with every request and
    answer. Only a check that read the stretch is kept in the history: an engine that was cold, or whose software is
    unknown, has said nothing of its chain.

## Consequences

- It needs an edition of the data made since. With an older one the view is locked and says that the data are older
  than the program.
- The report before buying has the chain as a topic of its own for these engines, and for no other.
- The digital model has a stretched chain for a trouble (982). Its two earlier sessions are made up, as the rest of
  its past is, and have a stretch each, so that the chart can be seen there.
- ProwlOne has the check in its core and does not show it.
- No car has been asked. Whether the module keeps its session for the two reads, and how steady the numbers are from
  one reading to the next, the first car will tell.
- Another place of memory is another decision: this one opens two, of one module, for one check.
