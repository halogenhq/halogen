# P82: Laravel 0.5 and 1.0

- **Status:** in progress
- **Source:** Laravel 0.5.0's changelogs and upgrade guides, `roadmap/research/roadmap-2026-12-22.md`
- **Milestone:** 0.6.0, then 0.8.0 (D98)
- **Depends on:** #1042 for T82.1 and what follows
- **Goal:** each Laravel release has a Halogen that runs on it within days, and Halogen drops what Laravel gives.

**Binding rules.** Replace only what a Laravel release has, never an open pull request. Don't rewrite what works. Where the SDK has a bug that reaches a user, keep Halogen's own code one more minor.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T82.1 | **`main` on the 0.5.0 tags,** in both languages, the examples and the frameworks' skills in `.agents/skills`. | `rust/Cargo.toml`, `rust/Cargo.lock`, the five `go.mod` files | done |
| T82.2 | **`main` at `0.6.0-dev.0`** (D81), from the branch `build/0.6.0-dev`. | the manifests | done |
| T82.3 | **Go's previous and next record on MySQL and MariaDB.** Every record answers the same place and neighbours in a list sorted by a date or a relationship. It fails the nightly round, and no release has it. | `go/internal/bind/neighbours.go` | done |
| T82.4 | **The Rust assistant on Halogen's own clients,** as 0.5 has them, for [the bugs of 0.5.0's SDK](p56-generative-ui-and-assistant.md#the-provider-layer). The clients go once a release passes each case there. | `rust/halogen/src/assistant` | done |
| T82.5 | **Halogen's own mails in the reader's language:** the sign-in code, the email change and a discussion's notice, whose title is worded on delivery. | the mails and notifications of both languages | done |
| T82.6 | **Go's queue carries the language.** `Locale` in `go/origin.go` goes once an empty language no longer stands for something else. | `go/origin.go` | dropped: Laravel's queue fake runs a job without its payload, and an empty `Locale` says that no request started the work |
| T82.7 | **The 0.6 upgrade guide as one account,** in the order in which a reader meets each change. | `docs/prologue/upgrade/0-6.md` | done |
| T82.8 | **0.6.0, then the eight plugins on it.** | the release workflow, the plugins' repositories | done: 0.6.0 and a 0.2.0 of each plugin shipped on 2026-12-23 |
| T82.9 | **What Laravel merges next:** API resources and OpenAPI (rust#1267), MCP (rust#1142), and two-factor with password confirmation (rust#1472). Each replaces Halogen's own only where it covers what a host uses. | the API, `ai`, accounts | todo: the three are open on 2026-12-24. Laravel's `0.x` has access tokens (rust#1435, go#867), which don't replace Halogen's: they have no panel, resource, tenant or OAuth |
| T82.10 | **0.8.0 on Laravel 1.0,** in Rust and Go, with the plugins. See the order below. | both implementations | in progress: the port is written on a branch against Laravel's `0.x`. It lands after the panel (D96), and the release waits for Laravel's tag |
| T82.11 | **Sort a list by a sum, an average, a maximum or a minimum of related records,** in Rust, Go and PHP together. Rust orders by the relation aggregates of Laravel 1.0 (rust#1416), so no language gets it on 0.5. A sum of nothing sorts as 0. An empty average, maximum or minimum comes last in both directions unless `sort_nulls` says otherwise (D41). A related resource with soft deletes keeps its trash out of the order as it does out of the value, for which Rust needs those aggregates with a condition. A user can't sort by a column that they don't see. | the order of each engine, `conformance/http/lists` | after T82.10 |

**T82.10's order.**
1. The eight `spatie-laravel-*` crates. A Rust application has one `laravel-rust`, so Halogen's plugins can't resolve until these crates run on 1.0.
2. Halogen 0.8.0, on one commit.
3. Halogen's eight plugins, on 0.8.0.

A Go module isn't held in this way, so the first step is Rust's alone.
