# P81: The first hour and trust

- **Status:** in progress
- **Source:** `roadmap/research/roadmap-2026-12-22.md`
- **Milestone:** beside every release
- **Depends on:** nothing
- **Goal:** a stranger installs Halogen from its own page on the first try, any day, and finds out who stands behind it.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T81.1 | **A Laravel 0.4 application for Halogen 0.5.** `laravel new` makes a Laravel 0.5 application since 2026-12-22. The install page and the tutorial give commands that make one for the released Halogen, run as written. | `docs/getting-started/installation.md` and `docs/tutorial/catalog.md` on `release/0.5` | done |
| T81.2 | **The page is the test.** The nightly install follows the install page's own commands on the latest `laravel new`, for the released version and for `main`, then generates a resource with a required decimal and creates a record. A failure turns the night red. | `.github/actions/first-install`, `.github/workflows/nightly.yml` | done: green in both languages for `main` and for 0.6.3 on 2026-12-24 |
| T81.3 | **The home page's code builds.** Its examples come from Shop's compiled samples. | `halogenhq/website` | todo |
| T81.4 | **The installer asks for a star with No as the default.** | `rust/halogen/src/console`, `go/console` | done |
| T81.5 | **A trust page.** How a change is reviewed, what the audits found, how to report a hole, who maintains Halogen, what happens if they stop, and how long an edit takes to show in each language, measured. | `docs/prologue` | in progress: `docs/prologue/project-status.md` is written. The time an edit takes to show waits for a measurement |
| T81.6 | **Five outside testers.** A pinned discussion that the installer and the docs link to. The maintainer posts it and answers. What stops a tester becomes a bug here or in the Backlog. | the draft | todo: the draft is written |
| T81.7 | **A panel beside a Laravel PHP application.** The shared database, who owns the migrations, password hashes and sign-in, proven on a real PHP application first. | `docs/getting-started` | done: `docs/getting-started/beside-laravel-php.md`, tried on a Laravel 13 application |
