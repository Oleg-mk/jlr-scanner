# Development Principles

1. No coding for coding's sake.
2. Every feature closes a defined product capability or research uncertainty.
3. Physical facts beat assumptions.
4. Unknown stays `UNKNOWN`.
5. Do not generalize vehicle knowledge speculatively.
6. Never perform automatic unsafe writes.
7. Transport, protocol, knowledge, and UI remain separated.
8. Every physical milestone gets a reproducible fixture or test.
9. Agents must not redesign architecture silently: an architectural change is agreed
   with the owner in conversation first.
10. Agree, build, verify, then record. An ADR records an architectural change once it is
    built and proved, in a few lines; it is not written ahead of the work. An old record
    that blocks the goal is changed together with the work (2026-12-06, the owner:
    «ти пропонуєш щось записати на початку а потім розробка впирається в цей запис»).
11. Do not build mobile and desktop implementations twice.
12. Add an abstraction only for at least two real consumers or when a hard boundary requires it.
13. Analyse before recording. A decision — the owner's words or an agent's — is written
    only with what SDD does there, what the goal needs and what it costs the user;
    the owner's words are dialogue, not dogma, and a disagreement is said before the
    record, not after. A line under "what this does not decide" is an open question
    and is never cited as a rule (`ADR-0030`, amended 2026-11-15, is the case that
    made this a principle).
