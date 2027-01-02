# ADR-0046: which optional module a car carries, read from its own configuration

- Status: **Accepted, 2026-12-06**, on the owner's word: his rule of the
  day - after the VIN, every module SDD knows for the model and year; each
  optional module's presence decided by the car's configuration; then which
  answered - the plan built on it («Yes, build it», with the three
  recommendations below), and the library re-issued to everyone («бібліотеку
  для всіх перевидаємо»).
- Scope: what the library carries and what a configuration read says with
  it. `READ_ONLY` throughout: the configuration is read by the existing
  `CCF_READ` (`ADR-0028`); nothing is sent that was not sent before. This is
  the part of the "describing the vehicle from its configuration" that
  `ADR-0028` deferred, for the modules alone.

## Context

The platform document marks every module `mandatory`, `optional` or
`dealer` (2026-11-23); `optional` says the car may be built without the
module, not which car is. Since then a silent optional module has been
drawn as SDD draws it, "Optional, not fitted?", and the question mark
stayed: on the first tester's L319 of MY10 eleven modules are silent in
every session, all optional, and nothing said which of them the car lacks.
The entry of 2026-11-14 recorded that "which parameter governs which module
is not stated in the data".

It is stated, in the qualifiers. A choice in the configuration sets one:
`PARAM_CCF_TV = TV_NO` sets `CM_QUAL_TV = VAL_N_TV` (`<qualifier_map>` on
the option, `CCF_DATA_<PROGRAM>[_<YEAR>].xml`). Two other documents speak
in the same words:

- **The module's definitions**, `<PROGRAM>_<YEAR>/<MODULE>.xml`: every
  `<ECU>` carries the qualifier SDD selects that definition by. The
  television module of the L319 of 2010 has one, selected by
  `CM_QUAL_TV = VAL_TV`; a car with `VAL_N_TV` gets no definition of it.
- **The configuration menu**, `CONFIG_MENU_<PROGRAM>[_<YEAR>].xml`: SDD
  offers to configure a new or an existing module (the children of items
  40000 and 50000) only under the item's qualifier - the auxiliary heater
  under `CM_QUAL_AUXH = VAL_AUXH`, the DAB module under
  `CM_QUAL_DAB = VAL_DAB`.

Counted over the 45 programme-years that have a configuration description,
there are 960 pairs of a programme-year and a module the platform marks
optional. For 169 the module's own definitions name a value the
configuration can set that rules the module out; with the menu, 814; for
146 nothing in the configuration decides. The qualifiers that never decide
are the ones SDD sets itself: `CM_QUAL_HARDWARE_ID` and its kind are set
from the module's own answer (`MDX_PROFILE`, `cfg_set` after reading
`0xF111`, "for correct software selection").

## Decision

1. **The library carries the three statements as SDD makes them.** Each
   configuration option its qualifier maps (a `qualifiers=` key on the
   parameter's layout, which a build that does not know it passes by); each
   module definition the qualifier it is selected by
   (`sdd_definition_condition`), its engine narrowing it as the platform's
   rows are narrowed; each configure-module procedure the qualifier it is
   offered under (`sdd_menu_condition`); and the platform's module code
   (`sdd_module_code`), because one programme-year can hold definitions of
   two codes under one name (`FEM_SYSTEM_A` beside `FEM_SYSTEM_B`) and only
   the platform's is the car's. The two statements go in a bundle of their
   own, `module_presence.json.gz`.
2. **The verdict, per optional module, from the configuration the master
   holds** (`diagnostic-session`'s `presence`):
   - *not fitted*: a qualifier every one of the module's definitions asks
     for is set by this car to a value none of them accepts - or, where the
     definitions say nothing of the configuration, the same of every
     configure-module procedure;
   - *fitted*: one of the module's definitions is selected by values the car
     holds, every one. Only a definition says this; a procedure offered is
     not a module fitted;
   - *undetermined*: everything else - no statement, a definition for every
     car, a qualifier the configuration does not set, two parameters setting
     one qualifier two ways, no configuration read.
   A qualifier that picks a variant - by year, series, hardware, software
   download - neither rules a module out nor selects it.
3. **The configuration read carries the verdicts** (`presence` on its
   snapshot and in its record in the session report), with the rows that
   decided: parameter, option, qualifier, value.
4. **The check of all modules reads the configuration first** when the
   session has none, and still asks every module. A module that answers
   where the configuration rules it out is shown as a finding - the
   configuration may not match the car, as after a retrofit (the owner's
   first decision).
5. **The map.** A silent optional module the configuration rules out is
   "Not fitted", SDD's grey square, with the rows in SDD's words ("TV
   screen: Without TV"). A silent optional module the definitions select is
   "Fitted, no answer", amber and not SDD's red, and only by a definition,
   never by the menu (the owner's second decision). Undetermined stays
   "Optional, not fitted?". A mandatory module, a `dealer` one and one SDD
   wakes through another (the VIM) are drawn as before.
6. **Every issued library is re-issued** with the statements (the owner's
   third decision).

## What this does not decide

- ~~The gateway cars of 2014 and later: their configuration is not read
  (`ADR-0028`), so every verdict there is undetermined until it is.~~ Read
  since 2026-12-19 (`ADR-0028`, amended); the verdicts follow from it as on
  any other car.
- The Jaguars older than the configuration descriptions (only X206 and X356
  of those have one).
- Which of two parameters SDD trusts when they set one qualifier two ways
  (`PARAM_CCF_MICROPHONE` and `PARAM_CCF_VOICE` on the first tester's car):
  `UNKNOWN`, and undetermined here.
- The FCDIM of the L319 of 2010: the menu offers it on a car with premium
  audio, the first tester's car has premium audio, and neither this product
  nor his SDD has heard it. The menu alone never says "fitted", so it stays
  undetermined; why it is silent is `UNKNOWN`.
- Conditions on mandatory modules (the RCM by armour) are not read.
- Filling the vehicle picker from a read configuration stays deferred.

## Built, 2026-12-06 - `IMPLEMENTED` / `FIXTURE_TESTED`

Synthetic fixtures in SDD's shape for the three statements and a synthetic
configuration for the verdict; the interface's tests draw both new states
and check that the configuration is read before the first module. The
first tester's configuration of 2026-11-15, replayed offline against the
re-exported library: nine modules ruled out - TVM, SRM, REM, OCS, CCM,
AHCM, DABM, DACMC, SPRM - all silent in his session; seven selected - AAM,
ACM, APIM, FEM, HCMB, IPMB, RDCM - all answered; nine undetermined, seven
of them answered, FCDIM and VIM silent. A replay is not a car: no session
has run this build.

## Amendment, 2026-12-19: a condition SDD turns round

Found while the menus were read for the resets (`ADR-0036`, the second
amendment of this day). A condition of a menu item may be turned round: the
item is on the car's menu where the car's value is any other than the one
named. The reader of the module items took such a condition as it stood, so a
module SDD fits on every car but one kind was held to be fitted on that kind
alone, and ruled out on the rest. 95 conditions on the module items of the 45
menus are turned round.

The record now writes such a condition as `QUALIFIER!=VALUE`, and the verdict
takes for it every other value the car's configuration can set for that
qualifier; a qualifier the configuration cannot set leaves the module
undetermined, as before.

`IMPLEMENTED` / `FIXTURE_TESTED`: a synthetic menu item with a turned-round
condition, in the reader's test and in the verdict's.

The first tester's configuration of 2026-11-15, replayed offline against the
library exported this day: ten modules ruled out - the nine of 2026-12-06 and
the FCDIM, whose item SDD's menu sets on every audio system but the one his
car has. The FCDIM was silent in every session of his, and until now it was
undetermined. Seven selected, the same seven; eight undetermined, the VIM the
only silent one among them. A replay is not a car.

## Amendment, 2026-12-25: the platform's own condition

On the owner's word («Так, додаємо»), after an outside reading of SDD's data
that he brought showed what the import passed by. The Context above says that
the platform document marks a module `optional` and not which car has it. For
56 of them it does say it: the module's own entry names one qualifier and one
value (`CCF_qualifier`), and SDD fits the module where the car's configuration
sets exactly that value. They stand in 32 documents of 16 programmes, on eight
kinds of module, every one of them optional: the OCS under `CM_QUAL_OCS =
VAL_OCS_FITTED`, the auxiliary heater under `CM_QUAL_AUXH = VAL_AUXH`, the
AAM, FCDIM, NAV, NCM, IPMA and ARCM in the same way.

1. **The library carries it** as a record beside the module's fitment
   (`sdd_fitment_condition`, `when=QUALIFIER=VALUE`), for the same cars. An
   entry that names the qualifier without its value refuses the document.
2. **It speaks first.** The module is *fitted* where the car's configuration
   sets the value named, *not fitted* where it sets another. Where the
   configuration sets nothing of that qualifier, or sets it two ways, the
   definitions and the menu are asked as before. "Fitted" is thus said by the
   platform or by a definition and still never by the menu, which widens the
   second of the owner's decisions above.
3. **Where the platform and the other two contradict each other the module is
   undetermined.** One does in the data: the FCDIM of the L550 of MY15, which
   the platform fits with the high-line audio alone and whose definitions
   include one for the low line. Until now that definition said "fitted".

Counted over every option of a configuration that sets one of these
qualifiers, 324 cases: the verdict is SDD's own in 263, where it was in 159;
in 58 SDD's condition has no word either, for the option sets no value; three
are the contradiction. The 104 gained are on 27 programme-years.

`IMPLEMENTED` / `FIXTURE_TESTED`: a synthetic platform entry in the reader's
test, its way through the library into the rules, and the verdict's own test.
Three testers' configurations were replayed offline against the library
exported this day, and **no verdict on them changed**: on the L319 of MY10 the
OCS and the AHCM, on the X760 of MY16 the AAM and the FCDIM, were ruled out
before by the other statements and are ruled out now by the platform's; those
that were asked were silent. The X152 of MY14 has no such condition. What is
gained is on models no tester has brought yet.

## Amendment, 2027-01-02: a name that two options share

What the car holds is known by the option's name, and SDD calls two options of one list by one name here and there, with a different value of
the same qualifier beside each. The name was read as the first of them. It says what both do now: where they agree the verdict is as
before, and where they do not it is a qualifier set two ways, which rules nothing out. Found on the bench's car, whose rear climate's
module was missing beside a configuration that had it (`ADR-0049`, the second amendment of that day). On 10 programme-years such a name
decides about a module; the configurations of the three testers' cars read so far are of none of them. To say which of the two it is, the
raw value would have to go with the name; it does not yet.
