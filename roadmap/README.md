# Halogen roadmap

Halogen for Laravel Rust and Laravel Go is out, at 0.6.3, with eight official plugins at 0.2.0 in both languages. Halogen for Laravel PHP and the Vue and Svelte renderers are written and unreleased. What is left is releasing them, keeping up with Laravel, and getting Halogen used and trusted by people who didn't write it.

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
| 2 | [Vue and Svelte](#2-vue-and-svelte) | written, in the next release from `main` |
| 3 | [Halogen 0.7.0](#3-halogen-070-on-laravel-10), on Laravel 1.0 | the day Laravel tags it |
| 4 | [Halogen 1.0](#4-halogen-10) | after a release candidate that others have used |

Two lanes run beside every step: [the first hour and trust](#the-first-hour-and-trust), and [bugs and features](#bugs-and-features). Step 3 interrupts the first two, because a Rust application on Laravel 1.0 can't use a Halogen built for 0.5.

### 1. The first release of Halogen for Laravel PHP

[P78](phases/p78-php.md): every feature in PHP, over the same contract, test cases and React renderer. The package, its docs, The Forge and Shop are on `main`. The release has no date.

- T78.53: Halogen Bot on `halogenhq/halogen-php`, which the release workflow pushes the package to.
- T78.54: the texts, such as the install page and the support policy.
- T78.45: the PHP half of each official plugin.

### 2. Vue and Svelte

[P71](phases/p71-vue-and-svelte-renderers.md): `@halogenhq/vue` and `@halogenhq/svelte` draw the whole panel in Rust, Go and PHP, on shadcn's components and UI SDK as React's renderer does ([D96](decisions.md#d96-the-panel-is-drawn-with-the-shadcn-registrys-components)). Both are on `main`.

- T71.14: the first release with them. The maintainer publishes each npm package once by hand, and gives the four packages on npm and crates.io their trusted publisher.
- A green night of the browser suite under each renderer, against the three Forges.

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
| 0.6.3 | 0.5 | Fixes in the panel's pages | 2026-12-24 |
| 0.7.0 | 1.0 | Step 3 | |
| 1.0.0 | 1.x | Step 4 | |

The crates, the npm packages, the Go module and the Composer package share one version. Each Halogen minor supports one Laravel minor ([D83](decisions.md)).

### Releasing

The [release workflow](../.github/workflows/release.yml) has two stages, `prepare` and `publish`, which the maintainer dispatches from `main`. Both take the base, the branch that the release is cut from and merges into: `main`, or a minor's line for its patches, such as `release/0.6` for 0.6.1.

1. **Gather the changelog** in the release's last pull request, and merge it: `npx changie batch X.Y.Z --allow-no-changes=false && npx changie merge`. The section takes that day's date. Merge nothing between this and `prepare`, since it would ship while its entry waits for the next release.
2. **Build the copies** on the base, and wait for the commit: `gh workflow run build.yml -f branch=<base>`. The release refuses copies older than their sources.
3. **Prepare:** `gh workflow run release.yml -f stage=prepare -f version=X.Y.Z -f base=<base>`. Craft checks the section, writes the version into the npm packages and the crates, and pushes `release/X.Y.Z`. The push starts `nightly.yml` and the release's own `copies`, `pack`, `module` and `composer` jobs.
4. **Publish** once they are green: `gh workflow run release.yml -f stage=publish -f version=X.Y.Z -f base=<base>`. The job waits for approval in the `release` environment, which admits `main` alone, and refuses a commit whose `ci`, `pack`, `module` or `composer` check hasn't passed.

`publish` first checks that npm has each package and that Halogen Bot reaches `halogenhq/halogen-php`. It verifies the crates and publishes each one that crates.io lacks. Craft then publishes the npm packages from the `pack` job's tarballs, tags `vX.Y.Z`, writes the GitHub release from the changelog, tags `go/vX.Y.Z` on the same commit, merges the branch into the base and deletes it. Go's tag is the last target, since its proxy keeps a version for good once anyone has asked for it. The job then titles the release X.Y.Z and asks the proxy for the module.

The `split` job follows. It splits `php/` at `vX.Y.Z` with `git subtree split` and pushes that commit to `halogenhq/halogen-php` as the tag `vX.Y.Z`, which Packagist reads. A release from `main` moves that repository's `main` to it too, unless it's past it. The lines 0.5 and 0.6 have no PHP package.

The commit that starts a minor on `main` sets `extra.branch-alias` in `php/composer.json` to its line, such as `0.8.x-dev`, and runs `composer update --lock` there. The `composer` job refuses a release of another line. Craft writes no version into `php/`.

npm and crates.io take the job's OIDC token through trusted publishing, which each package names `release.yml` and its `release` environment for.

#### When `publish` fails

Dispatch it again as long as no npm package is out. The crates' step skips what crates.io has, and nothing else is published before Craft's npm target. npm refuses a version that it has, so after the first npm package, finish by hand. The failed step's log names each target that Craft completed.

- **npm:** publish each missing package with `npm publish --access public <tarball>` and your own login. The tarballs are in the `npm-packages` artifact of the release branch's run: `gh run download <run> -n npm-packages`.
- **The GitHub release `vX.Y.Z`:** on `release/X.Y.Z`, run `craft publish X.Y.Z --target 'github[product]'` with a `GITHUB_TOKEN` that may write the repository's contents.
- **The tag `go/vX.Y.Z`:** `git push origin 'vX.Y.Z^{commit}:refs/tags/go/vX.Y.Z'`. Never move a `v` or `go/v` tag. A bad version of the module takes a `retract` in the next release's `go.mod`.
- **The PHP package:** when `split` alone failed, run it again: `gh run rerun <run> --failed`. It pushes only what is missing. When `publish` failed after `vX.Y.Z`, `split` didn't start, so push the tag from a full clone: `git push https://github.com/halogenhq/halogen-php "$(git subtree split -P php vX.Y.Z):refs/tags/vX.Y.Z"`. For a release from `main`, push the same commit to `refs/heads/main`. If that is refused, push the split of `origin/main` once the release has merged. Never force either.
- **The release's title:** `gh release edit vX.Y.Z --title X.Y.Z`.
- **The branch:** merge `release/X.Y.Z` into the base with `git merge --no-ff`, push the base and delete the release branch.

## Working from this page

- A task is `todo`, `in progress`, `blocked`, `done` or `dropped`, in its phase's spec. `blocked` names what it waits for.
- A phase's status changes in its spec and in [phases](phases/README.md), in the pull request that finishes the work.
- Sizes are for one agent: S is under half a day, M a day, L more.

To run phases, pass them to `.claude/workflows/halogen-phase.js`, as in `{ "phase": ["P71", "P81"] }`. Give each wave three to five lanes with a worktree each. Leave builds and suites to CI (D72). The orchestrator reviews and opens the pull requests.
