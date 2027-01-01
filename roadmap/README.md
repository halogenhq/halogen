# Halogen roadmap

Halogen runs on Laravel Rust, Laravel Go and Laravel PHP, with React, Vue or Svelte. What is left is keeping up with Laravel, and getting Halogen used and trusted by people who didn't write it.

| Page | Contents |
|---|---|
| [Phases](phases/README.md) | The open phases, their specs and what is left of each |
| [Backlog](backlog.md) | Known bugs and feature candidates, in order |
| [Upstream](upstream.md) | What waits on Laravel |
| [Decisions](decisions.md) | The reasons, by D-number |

The research, the milestones and the specs of the phases that finished up to 2026-12-22 are in the [roadmap at `e970c322bb`](https://github.com/halogenhq/halogen/tree/e970c322bb/roadmap). The specs of those that finished up to 2027-01-01 are in the [roadmap at `c0daab4610`](https://github.com/halogenhq/halogen/tree/c0daab4610/roadmap).

## Order

| Step | What | Starts |
|---|---|---|
| 1 | [Halogen 0.7.0](#1-halogen-070), with Laravel PHP, Vue and Svelte, on Laravel 0.5 | released 2026-12-26 |
| 2 | [Halogen 0.8.0](#2-halogen-080), on Laravel 0.7 | released 2026-12-27 |
| 3 | [Halogen 0.9.0](#3-halogen-090), on Laravel 0.7 | released 2026-12-29 |
| 4 | [Halogen 0.10.0](#4-halogen-0100), on Laravel 0.7 | released 2026-12-31 |
| 5 | [Halogen 0.11.0](#5-halogen-0110), on Laravel 1.0 | on the day of Laravel's tag |
| 6 | [Halogen 1.0](#6-halogen-10) | after a release candidate that others have used |

Two lanes run beside every step: [the first hour and trust](#the-first-hour-and-trust), and [bugs and features](#bugs-and-features). A tag of Laravel 1.0 interrupts the features, because a Rust application on it can't use a Halogen built for 0.7.

### 1. Halogen 0.7.0

The first release for Laravel PHP ([P78](https://github.com/halogenhq/halogen/blob/c0daab4610/roadmap/phases/p78-php.md)) and the first with the Vue and Svelte renderers ([P71](https://github.com/halogenhq/halogen/blob/c0daab4610/roadmap/phases/p71-vue-and-svelte-renderers.md)). It runs on Laravel Rust 0.5, Laravel Go 0.5 and Laravel PHP 13.47 or later, and waits for no Laravel release ([D98](decisions.md#d98-halogen-070-ships-on-laravel-05-with-php-vue-and-svelte)).

It came out on 2026-12-26, and the eight official plugins' 0.3.0 on the same day, with the PHP half of each. The browser suite passed under each renderer against the three Forges, in Chromium and WebKit, in the [night of 0.10.1](https://github.com/halogenhq/halogen/actions/runs/53023267784).

### 2. Halogen 0.8.0

Laravel Rust and Laravel Go released 0.6.0 on 2026-12-26 and 0.7.0 on the day after. 0.8.0 runs on 0.7, which `laravel new` installs ([P82](phases/p82-laravel-0-5-and-1-0.md) T82.10). It also has the breaking changes of the review of that day ([D100](decisions.md#d100-080-takes-the-breaking-changes-that-a-review-of-every-language-found)), and the eight plugins at Halogen's version. It came out on 2026-12-27. Its patches go to `release/0.8`.

### 3. Halogen 0.9.0

0.9.0 runs on Laravel 0.7, as 0.8 does. In it each user arranges their own dashboard, a table shows its records as a tree, a map places them, and a company's own accounts can be the only login. It came out on 2026-12-29. Its patches go to `release/0.9`.

It also has:

- Filters for dates that move, forms whose buttons and fields set others, and lists that find and sort by related records.
- Copies that take their items, lists on paper, one file for many records, and files chosen from the media library.
- The devices that a user is logged in on, and a logout after a time without use.
- The assistant in a record's discussion, and Halogen's screens in an AI client.
- The Feature flags and Maps plugins.

A release's round compares Rust, Go, PHP and the contract with the last release, and reports each break ([P81](phases/p81-first-hour-and-trust.md)).

### 4. Halogen 0.10.0

0.10.0 runs on Laravel 0.7, as 0.8 and 0.9 do, and on Laravel PHP 13.49. A script downloads the private files of a record from the HTTP API, a list shows and sorts by the translated columns of related records, and the panel refuses less at its start. It waited for no Laravel release. It came out on 2026-12-31. Its patches go to `release/0.10`.

### 5. Halogen 0.11.0

0.11.0 is the port to Laravel Rust 1.0 and Laravel Go 1.0 ([P82](phases/p82-laravel-0-5-and-1-0.md) T82.12). Laravel PHP stays at 13.

Laravel Rust 1.0 and Laravel Go 1.0 are due on [January 7](https://laravel-news.com/community/laravel-rust-and-laravel-go-10-will-be-tagged-on-january-7th-20827). Seven of the Rust plugins wait for Spatie's crates.

The first tasks of [P84](phases/p84-plan-of-2027-01.md) go in too. The port doesn't wait for them, and P84's next ones are 0.12.0.

### 6. Halogen 1.0

1.0 is a promise not to break your panel, so it follows use and not a date ([D91](decisions.md#d91-halogen-07-on-laravel-10-and-10-after-outside-use)).

- [P21](phases/p21-launch.md)'s audits, on Laravel 1.0.
- `1.0.0-rc.1`, held for four weeks with no breaking change.
- One application by somebody else in each language. On 2027-04-01 the maintainer reviews this: a language without one is then named as one that may still change, and 1.0 ships.
- [P84](phases/p84-plan-of-2027-01.md)'s tasks. 1.0 promises every part of Halogen ([D60](decisions.md#d60-what-10-promises)).
- The round's comparison with the last release, which refuses a breaking change from `1.0.0-rc.1` on.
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

[P84](phases/p84-plan-of-2027-01.md) has those that are planned, and [the Backlog](backlog.md) the rest, in order. Bugs come first. A feature is chosen for a workflow that people have, with evidence from a user, another panel's tracker or an everyday task.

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
| 0.7.0 | 0.5, PHP 13.47 | Laravel PHP's first release, Vue and Svelte | 2026-12-26 |
| 0.8.0 | 0.7, PHP 13.47 | The breaking changes of a review of every language | 2026-12-27 |
| 0.9.0 | 0.7, PHP 13.47 | A dashboard for each user, tree tables and two plugins | 2026-12-29 |
| 0.9.1 | 0.7, PHP 13.47 | Fixes of 0.10.0 for a panel that stays on 0.9 | 2026-12-31 |
| 0.10.0 | 0.7, PHP 13.49 | Files over the HTTP API, and lists in the language of the page | 2026-12-31 |
| 0.10.1 | 0.7, PHP 13.49 | Fixes of imports, saves and fields ([P83](https://github.com/halogenhq/halogen/blob/c0daab4610/roadmap/phases/p83-imports-and-saves.md)) | 2027-01-01 |
| 0.11.0 | 1.0 | Step 5 | |
| 1.0.0 | 1.x | Step 6 | |

The crates, the npm packages, the Go module, the Composer package and the official plugins share one version. Each Halogen minor supports one minor of Laravel Rust and Go, and one major of Laravel PHP ([D83](decisions.md), D98).

### Releasing

The [release workflow](../.github/workflows/release.yml) has two stages, `prepare` and `publish`, which the maintainer dispatches from `main`. Both take the base, the branch that the release is cut from and merges into: `main`, or a minor's line for its patches, such as `release/0.6` for 0.6.1.

1. **Raise Lucide** for a minor, in a pull request of its own: `lucide-static` and each renderer's Lucide package, at the newest release that is a week old, with the contract's icon names and each language's constants.
2. **Gather the changelog** in the release's last pull request, and merge it: `npx changie batch X.Y.Z --allow-no-changes=false && npx changie merge`. The section takes that day's date. Merge nothing between this and `prepare`, since it would ship while its entry waits for the next release. For a minor, that pull request also raises the version that `docs/getting-started/installation.md` installs in Rust and in Go. A patch gathers its changelog on its line's branch. When those files reach `main`, delete the entries that they release and run `npx changie merge`, which also settles a conflict in `CHANGELOG.md`.
3. **Build the copies** on the base, and wait for the commit: `gh workflow run build.yml -f branch=<base>`. The release refuses copies older than their sources.
4. **Prepare:** `gh workflow run release.yml -f stage=prepare -f version=X.Y.Z -f base=<base>`. Craft checks the section, writes the version into the npm packages and the crates, and pushes `release/X.Y.Z`. The push starts `nightly.yml`, whose `ci` check a release waits for, and the release's own `copies`, `pack`, `module` and `composer` jobs. The night's report, WebKit, Firefox and the links, holds nothing back.
5. **Publish** once they are green: `gh workflow run release.yml -f stage=publish -f version=X.Y.Z -f base=<base>`. The job waits for approval in the `release` environment, which admits `main` alone, and refuses a commit whose `ci`, `pack`, `module` or `composer` check hasn't passed.
6. **Write the date** in [Order](#order) as `released YYYY-MM-DD` and in [Releases](#releases). The site's roadmap page reads both.
7. **Update the site,** halogenhq/website: move its submodules to the release's line, `main` and the plugin directory's bundle, check each fact of `data/compare.ts` at its source and set `checkedOn`. The maintainer deploys it by hand.
8. **Look at the next nightly check** of halogenhq/plugins, which runs every listed plugin on the release.
9. **For a security release,** report each advisory of the Go module to [Go's vulnerability database](https://go.dev/s/vulndb-report-new). A day later, look for all of them on [OSV](https://osv.dev/list?q=halogen).

`publish` first checks that npm has each package and that Halogen Bot may push to the split repositories: `halogenhq/halogen-php` and one for each official plugin, such as `halogenhq/halogen-tags`. It takes the copies that the release branch's run built, which its `copies` job uploads as `release-copies`, and refuses any other change in the checkout, since the crates are packaged with `--allow-dirty`. A line up to 0.9 takes the copies of its commit. It verifies the crates, the plugins' among them, and publishes each one that crates.io lacks, in the order of their dependencies. Craft then publishes the npm packages from the `pack` job's tarballs, tags `vX.Y.Z`, writes the GitHub release from the changelog, tags `go/vX.Y.Z` on the same commit, merges the branch into the base and deletes it. Go's tag is the last target, since its proxy keeps a version for good once anyone has asked for it. The job then titles the release X.Y.Z and asks the proxy for the module.

The `attach` job adds `copies-rust.tar.gz`, `copies-go.tar.gz` and `copies-php.tar.gz` to the GitHub release: the built files that a clone of the tag needs beside its sources.

The `split` job follows. It commits the files of `php/` at `vX.Y.Z` to `halogenhq/halogen-php`, and those of each `plugins/<name>` to `halogenhq/halogen-<name>`, on that repository's `main`, with the tag `vX.Y.Z`, which Packagist reads, and for a plugin `go/vX.Y.Z`, which Go's proxy reads (D99). A line's patch goes on the release that it follows and leaves `main` alone. The lines 0.5 and 0.6 have no split, and 0.7 has PHP's alone.

The repository variable `GO_SPLIT` adds `halogenhq/halogen-go` for every line, with the files of `go/` and the tag `vX.Y.Z`. `split` then asks Go's proxy for the module in place of `publish`. Set it to `true` once `halogenhq.dev`'s go-import tag names that repository and it holds every release so far. The `module` job and the first install read the commit through the page either way.

The commit that starts a minor on `main` sets `extra.branch-alias` in `php/composer.json` to its line, such as `0.8.x-dev`, and what each `plugins/*/composer.json` requires of `halogen/halogen`, such as `^0.8`. It runs `composer update --lock` in `php/` and `composer update 'halogen/*'` in `plugins/`. The `composer` job refuses a release of another line. Craft writes no version into a `composer.json`, but does write what each plugin's `go.mod` requires.

npm and crates.io take the job's OIDC token through trusted publishing, which each package names `release.yml` and its `release` environment for.

A crate's first version is published by hand, since trusted publishing can't create a crate. The job leaves out a crate that crates.io doesn't have and warns. Once the release is out, run `cargo publish --locked --features laravel-rust/database-postgres -p <crate>` in `rust/` at `vX.Y.Z` with your own token, and name `release.yml` and the `release` environment as the crate's trusted publisher. Submit the plugin's repository to Packagist then too.

#### When `publish` fails

Dispatch it again as long as no npm package is out. The crates' step skips what crates.io has, and nothing else is published before Craft's npm target. npm refuses a version that it has, so after the first npm package, finish by hand. The failed step's log names each target that Craft completed.

- **npm:** publish each missing package with `npm publish --access public <tarball>` and your own login. The tarballs are in the `npm-packages` artifact of the release branch's run: `gh run download <run> -n npm-packages`.
- **The GitHub release `vX.Y.Z`:** on `release/X.Y.Z`, run `craft publish X.Y.Z --target 'github[product]'` with a `GITHUB_TOKEN` that may write the repository's contents.
- **The tag `go/vX.Y.Z`:** `git push origin 'vX.Y.Z^{commit}:refs/tags/go/vX.Y.Z'`. Never move a `v` or `go/v` tag. A bad version of the module takes a `retract` in the next release's `go.mod`.
- **The PHP package and the plugins' Go modules and PHP packages:** when `split` alone failed, run it again: `gh run rerun <run> --failed`. It leaves out each repository that has the tag. When `publish` failed after `vX.Y.Z`, `split` didn't start, so run the script of its step "Push each split" from a full clone at `vX.Y.Z`, with `VERSION`, `BASE` and `SPLITS`, the names of the repositories. Never force a push.
- **The copies of the release:** when `attach` alone failed, run it again. When `publish` failed after `vX.Y.Z`, take them from the release branch's run and attach them: `gh run download <run> -n release-copies`, then `gh release upload vX.Y.Z copies-*.tar.gz`.
- **The release's title:** `gh release edit vX.Y.Z --title X.Y.Z`.
- **The branch:** merge `release/X.Y.Z` into the base with `git merge --no-ff`, push the base and delete the release branch.

## Working from this page

- A task is `todo`, `in progress`, `blocked`, `done` or `dropped`, in its phase's spec. `blocked` names what it waits for.
- A phase's status changes in its spec, and what is left of it in [phases](phases/README.md), in the pull request that does the work. The one that finishes a phase deletes its spec and its row.
- Sizes are for one agent: S is under half a day, M a day, L more.
