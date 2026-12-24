# Halogen roadmap

Halogen for Laravel Rust and Laravel Go is out, at 0.6.2, with eight official plugins at 0.2.0 in both languages. Halogen for Laravel PHP is written and unreleased. What is left is releasing it, drawing the panel in Vue and Svelte, keeping up with Laravel, and getting Halogen used and trusted by people who didn't write it.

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
| 1 | [The first release of Halogen for Laravel PHP](#1-the-first-release-of-halogen-for-laravel-php) | in progress |
| 2 | [Vue and Svelte](#2-vue-and-svelte) | once React's renderer is on the registry's components |
| 3 | [Halogen 0.7.0](#3-halogen-070-on-laravel-10), on Laravel 1.0 | the day Laravel tags it |
| 4 | [Halogen 1.0](#4-halogen-10) | after a release candidate that others have used |

Two lanes run beside every step: [the first hour and trust](#the-first-hour-and-trust), and [bugs and features](#bugs-and-features). Step 3 interrupts the first two, because a Rust application on Laravel 1.0 can't use a Halogen built for 0.5.

### 1. The first release of Halogen for Laravel PHP

[P78](phases/p78-php.md): every feature in PHP, over the same contract, test cases and React renderer. The package, its docs, The Forge and Shop are on `main`. The release has no date.

- T78.53: the split repository's tag and Packagist, in the release workflow.
- T78.54: the texts, such as the install page and the support policy.
- T78.45: the PHP half of each official plugin.
- What the docs still miss: a panel on its own domain, and server rendering.

### 2. Vue and Svelte

[P71](phases/p71-vue-and-svelte-renderers.md): `@halogenhq/vue`, then `@halogenhq/svelte`, for Rust, Go and PHP. Each is ported from React's renderer once that is on shadcn's components and UI SDK ([D96](decisions.md#d96-the-panel-is-drawn-with-the-shadcn-registrys-components)), and reaches `main` whole.

### 3. Halogen 0.7.0, on Laravel 1.0

Taylor Otwell is [targeting January 4](https://x.com/taylorotwell/status/2130756601594478629) for the stable release of Laravel Rust and Go. That is a target, and "stable" most likely means 1.0. The port is written against Laravel's `0.x` and waits for the tag ([P82](phases/p82-laravel-0-5-and-1-0.md) T82.10).

1. The eight `spatie-laravel-*` crates, which Halogen's Rust plugins build on.
2. Halogen, in Rust and Go.
3. Halogen's eight plugins.

What Laravel has released by then, such as API resources, MCP or password confirmation, replaces Halogen's own where it covers it (T82.9).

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

## Releases

| Release | Laravel | What it is | Published |
|---|---|---|---|
| 0.1.0 | 0.2 | The first preview | 2026-12-08 |
| 0.2.0 | 0.3 | Everything since 0.1.0 | 2026-12-10 |
| 0.3.0 | 0.3 | Capability traits and clearer setter names | 2026-12-15 |
| 0.4.0 | 0.4 | Performance and server rendering | 2026-12-17 |
| 0.4.1 | 0.4 | Security fixes | 2026-12-17 |
| 0.5.0 | 0.4 | Laravel Go's first release, the assistant and the plugins | 2026-12-21 |
| 0.5.1 | 0.4 | Security fixes, with six advisories | 2026-12-22 |
| 0.6.0 | 0.5 | Boards, calendars and more, on Laravel's language files | 2026-12-23 |
| 0.6.1 | 0.5 | Security fixes, with six advisories | 2026-12-24 |
| 0.6.2 | 0.5 | Security fixes, with two advisories | 2026-12-24 |
| 0.7.0 | 1.0 | Step 3 | |
| 1.0.0 | 1.x | Step 4 | |

The crates, the npm packages and the Go module share one version. Each Halogen minor supports one Laravel minor ([D83](decisions.md)). For a release, the maintainer dispatches the [release workflow](../.github/workflows/release.yml) twice: `prepare` cuts `release/X.Y.Z`, and `publish` publishes it once `ci` passes with the full matrix.

## Working from this page

- A task is `todo`, `in progress`, `blocked`, `done` or `dropped`, in its phase's spec. `blocked` names what it waits for.
- A phase's status changes in its spec and in [phases](phases/README.md), in the pull request that finishes the work.
- Sizes are for one agent: S is under half a day, M a day, L more.

To run phases, pass them to `.claude/workflows/halogen-phase.js`, as in `{ "phase": ["P71", "P81"] }`. Give each wave three to five lanes with a worktree each. Leave builds and suites to CI, and label a pull request that changes HTTP or the interface `e2e` (D72). The orchestrator reviews and opens the pull requests.
