# P79: The repository's structure

- **Status:** in progress
- **Effort:** eleven tasks in five rounds, each round a few pull requests
- **Source:** the audit of 2026-12-21, `roadmap/research/structure-2026-12-21.md`, and the maintainer's four answers to it (D86)
- **Milestone:** M6
- **Depends on:** D85 for the word `language`. T79.2 and T79.3 wait for the F1 wave's pull requests to merge, T79.4 to T79.6 for 0.5.0, T79.7 to T79.10 for an empty queue of the competitor waves, and T79.11 for 0.6.0.
- **Priority:** must-v1
- **Goal:** each language's folder holds only what is that language's, every list of languages in the tooling and CI is data that a third language extends by one entry, and no file takes every pull request's changes.

**Binding rules.** A task moves files or rewrites tooling and changes no behaviour, so each one passes the suites it touches unchanged. A move never shares a commit with a copy commit. A move that touches only examples, CI or tooling lands on `main` and `release/0.5` as a pair while that branch is open. A path that the website or the docs' includes read moves in the same pull request as their readers. Each rewritten README and skill starts from a blank file.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T79.1 | **What nothing open touches.** The license in each npm package, the Cargo workspace's members by glob, and a README for `conformance/` that the link check reads. | `packages/*/LICENSE.md`, `rust/Cargo.toml`, `conformance/README.md` | done |
| T79.2 | **Names and leftovers.** `writing-laravel-rust-packages` becomes `writing-halogen-rust-packages`, with its links. `neutrality:check` drops `go/vue` and `go/svelte`, which don't exist. AGENTS.md's Go layout names `go/ability` and `go/testdata`. `packages/react`'s `watch` script writes into its own `dist/panel`, and `npm run copies` carries it on. A comment in `ci.yml` moves above its job. `CODE_OF_CONDUCT.md` and `SECURITY.md` move to `.github/`, with their links. | `.agents/skills`, `package.json`, `packages/react/package.json`, AGENTS.md, `.github/` | todo |
| T79.3 | **One list of copies and one word.** `scripts/copies.json` lists each copy's source, targets and writer, and `scripts/copies.mjs` copies, cleans, checks and restores from it. The npm scripts, `actions/build-copies`, `build.yml` and the CI jobs call it, and AGENTS.md's Copies table describes it. The browser suite, `use-forge` and `e2e.yml` say `language` and `HALOGEN_LANGUAGE`. `conformance/http/case.schema.json` takes each language's override from one `$defs` list. | `scripts/`, `.github/actions`, `.github/workflows`, `conformance/browser`, `conformance/http/case.schema.json` | todo |
| T79.4 | **The changelog from the pull requests,** on `main` after 0.5.0. The pull request template gains a "Changelog Entry" section. `.craft.yml` sets `changelog.policy: auto`, and `.github/release.yml` groups the entries as Security, Added, Changed and Fixed, the sections `CHANGELOG.md` has. AGENTS.md and the skills say where an entry goes, and no pull request edits `CHANGELOG.md`. | `.craft.yml`, `.github/release.yml`, `.github/pull_request_template.md`, AGENTS.md | todo |
| T79.5 | **The docs' checks in Node.** The structure, include, anchor and language-pairing checks of `rust/examples/shop/tests/docs_pages.rs` move to a Node test on Fumadocs' parser beside `scripts/docs.mjs`, reading the languages from one list. Rust Shop keeps the checks of its compiled samples, and the docs job stops building Shop to lint Markdown. | `scripts/`, `rust/examples/shop/tests/docs_pages.rs`, `.github/workflows/ci.yml` | todo |
| T79.6 | **Copy commits nightly and by hand.** `build.yml` runs on a schedule and on dispatch rather than on every push to `main`. AGENTS.md's CI section says when the copies land. | `.github/workflows/build.yml`, AGENTS.md | todo |
| T79.7 | **An AGENTS.md for each language.** `rust/AGENTS.md` and `go/AGENTS.md` hold that language's commands, names and rules; the root's keeps what every language shares, with one row a language in its tables. | AGENTS.md, `rust/AGENTS.md`, `go/AGENTS.md` | todo |
| T79.8 | **One reusable workflow a language.** `rust.yml` and `go.yml` run a language's lints, tests and Forge, with the engine, the framework's version and the round as inputs. `ci.yml`, `full.yml`, `laravel.yml` and `bench.yml` call them, and `ci` stays the one required check. | `.github/workflows` | todo |
| T79.9 | **The examples' shared half at the top.** `examples/forge` holds The Forge's frontend workspace, catalogs, seed media, public assets, plugin elements, theme source, the README's shared sections and the coverage map. `examples/shop` holds Shop's shared files. Each language's app stays in `<language>/examples`, and the Go Forge reads `examples/forge` where it reads the Rust tree today. | `examples/`, `rust/examples`, `go/examples`, the Copies table | todo |
| T79.10 | **The Go engine in `internal`.** The root package's engine moves to `go/internal/engine`, one cluster a pull request: resource, assistant, plugin, tools. The root package keeps what a host calls, and no import path changes. | `go/*.go`, `go/internal/engine` | todo |
| T79.11 | **One name for the account area.** Rust's `halogen::auth` becomes `halogen::accounts`, the name Go's package has, in 0.6.0, with its upgrade note. | `rust/halogen/src/auth`, docs, the skills | todo |

**Order.** T79.1 now. T79.2 and T79.3 once the F1 wave's pull requests have merged. T79.4 to T79.6 after 0.5.0 is published. T79.7 to T79.10 once the competitor waves' queue is empty, T79.9 last of them. T79.11 with 0.6.0. PHP's folder and its split for Packagist belong to P78.

**Record**

- **T79.1:** npm packs a LICENSE that sits in the package's folder, so `@halogenhq/core`, `@halogenhq/react` and `@halogenhq/conformance` ship the root's `LICENSE.md` from 0.5.0. The globs `halogen*`, `examples/demo/plugins/*`, `examples/demo/themes/*` and `examples/shop/docs/*` give `cargo metadata` the same 37 members as the list did.
