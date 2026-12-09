# ADR-0006: One adaptive UI for desktop and mobile

- Status: Accepted
- Decision: Maintain one responsive React UI codebase for Windows, later macOS, Android, iOS, and tablets.
- Reason: Product behavior and diagnostic workflows should not fork by device class.
- Consequence: Platform differences stay in native adapters and composition; mobile uses network transport.
- Amended 2026-12-09 by `ADR-0047`: two applications over one core - ProwlOne, the laboratory, and ProwlOne DX for the car's owner - each with one interface of its own; what they share lives in `crates/app-core`.
