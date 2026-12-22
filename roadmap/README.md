# Halogen roadmap

Halogen for Laravel Rust and Laravel Go is out, at 0.5.1, with eight official plugins in both languages. The panel's planned features are built. What is left is keeping up with Laravel, adding Laravel PHP, and getting Halogen used and trusted by people who didn't write it.

| Page | Contents |
|---|---|
| [Phases](phases/README.md) | Every phase, its spec and its status |
| [Backlog](backlog.md) | Known bugs and feature candidates, in order |
| [Upstream](upstream.md) | What waits on Laravel |
| [Decisions](decisions.md) | The reasons, by D-number |
| [History](history.md) | The milestones, waves and backlog up to 2026-12-22 |

## Order

| Step | What | Starts |
|---|---|---|
| 1 | [Halogen 0.6.0](#1-halogen-060-on-laravel-05), on Laravel 0.5 | in progress |
| 2 | [Halogen for Laravel PHP](#2-halogen-for-laravel-php) | once 0.6.0 is out |
| 3 | [Halogen 0.7.0](#3-halogen-070-on-laravel-10), on Laravel 1.0 | the day Laravel tags it |
| 4 | [Halogen 1.0](#4-halogen-10) | after a release candidate that others have used |

Two lanes run beside every step: [the first hour and trust](#the-first-hour-and-trust), and [bugs and features](#bugs-and-features). Step 3 interrupts step 2, because a Rust application on Laravel 1.0 can't use a Halogen built for 0.5.

### 1. Halogen 0.6.0, on Laravel 0.5

Laravel 0.5.0 shipped on 2026-12-22 in both languages. 0.6.0 waits only for the work below, and then for the maintainer's word.

| Task | What | Size |
|---|---|---|
| P35 T35.12 to T35.15 | An application's texts in Laravel's `lang` files in place of typed catalogs, and the setters that go (#1042) | in review |
| [P82](phases/p82-laravel-0-5-and-1-0.md) T82.1, T82.2 | `main` on Laravel's 0.5.0 tags, and at `0.6.0-dev.0` | S |
| P82 T82.3 | Go's previous and next record on MySQL and MariaDB | S |
| P82 T82.4 | The Rust assistant on Halogen's own AI clients, while the SDK's bugs are open | M |
| P82 T82.5, T82.6 | Halogen's own mails in the reader's language, and no `Locale` of our own on Go's queue | S |
| P79 T79.11, T79.12 | `halogen::auth` becomes `halogen::accounts`, and unused public functions go | S to M |
| P56 T56.18 | The assistant's providers match the SDK's, or the page says why not | S |
| P36 T36.10, T36.11 | One green full round, and the security review of what is left | M |
| P82 T82.7, T82.8 | The upgrade guide as one account, the release, and the eight plugins after it | M |

API resources, MCP and `RequirePassword` aren't in Laravel 0.5. Halogen keeps its own until a release has them.

### 2. Halogen for Laravel PHP

[P78](phases/p78-php.md): every feature in PHP, over the same contract, test cases and React renderer. It lands in waves, each complete with its docs.

1. P79 T79.9 first: The Forge's shared files move to `examples/`, so that three languages read them from one place.
2. PH0 settles the declarations: how a PHP field names its column, and how that name is checked.
3. PH1 to PH12 follow Rust's order. The first wave that a team could use ships as a preview, so that people can answer before the rest is written.

### 3. Halogen 0.7.0, on Laravel 1.0

Taylor Otwell is [targeting January 4](https://x.com/taylorotwell/status/2130756601594478629) for the stable release of Laravel Rust and Go. That is a target, and "stable" most likely means 1.0.

- P82 T82.9: use what Laravel has merged by then, such as API resources and MCP.
- P82 T82.10: the port and the release, as soon as the tags exist.

### 4. Halogen 1.0

1.0 is a promise not to break your panel, so it follows use and not a date ([D91](decisions.md#d91-halogen-07-on-laravel-10-and-10-after-outside-use)).

- [P21](phases/p21-launch.md)'s audits, on Laravel 1.0.
- `1.0.0-rc.1`, held for four weeks with no breaking change.
- One application by somebody else in each language.
- CI that refuses a breaking change on a release branch.
- Support terms that one maintainer can keep.
- P18 T18.6: the wire contract frozen.

## Beside the steps

### The first hour and trust

[P81](phases/p81-first-hour-and-trust.md). People visit and star the repository, and hardly anyone has written to it. The few reviews name the same doubts: haste, and code that didn't build at the first try.

- The install page's own commands, run daily on the latest `laravel new`.
- Five outside testers, through a pinned discussion.
- A page on how Halogen is reviewed, secured and maintained.
- A guide to a panel beside an existing Laravel PHP application.

### Bugs and features

[The Backlog](backlog.md) has both in order. Bugs come first. A feature is chosen for a workflow that people have, with evidence from a user, another panel's tracker or an everyday task.

## On hold

- [P71](phases/p71-vue-and-svelte-renderers.md), the Vue and Svelte renderers, until the maintainer resumes it.

## Releases

| Release | Laravel | What it is | Published |
|---|---|---|---|
| 0.1.0 | 0.2 | The first preview | 2026-12-08 |
| 0.2.0 | 0.3 | Everything since 0.1.0 | 2026-12-10 |
| 0.3.0 | 0.3 | Capability traits and clearer setter names | 2026-12-15 |
| 0.4.0 | 0.4 | Performance and server rendering | 2026-12-16 |
| 0.4.1 | 0.4 | Security fixes | 2026-12-17 |
| 0.5.0 | 0.4 | Laravel Go's first release, the assistant and the plugins | 2026-12-21 |
| 0.5.1 | 0.4 | Security fixes, with six advisories | 2026-12-22 |
| 0.6.0 | 0.5 | Step 1 | |
| 0.7.0 | 1.0 | Step 3 | |
| 1.0.0 | 1.x | Step 4 | |

The crates, the npm packages and the Go module share one version. Each Halogen minor supports one Laravel minor ([D83](decisions.md)). For a release, the maintainer dispatches the [release workflow](../.github/workflows/release.yml) twice: `prepare` cuts `release/X.Y.Z`, and `publish` publishes it once `ci` passes with the full matrix.

## Working from this page

- A task is `todo`, `in progress`, `blocked`, `done` or `dropped`, in its phase's spec. `blocked` names what it waits for.
- A phase's status changes in its spec and in [phases](phases/README.md), in the pull request that finishes the work.
- Sizes are for one agent: S is under half a day, M a day, L more.

To run phases, pass them to `.claude/workflows/halogen-phase.js`, as in `{ "phase": ["P82", "P81"] }`. Give each wave three to five lanes with a worktree each. Leave builds and suites to CI, and label a pull request that changes HTTP or the interface `e2e` (D72). The orchestrator reviews and opens the pull requests.
