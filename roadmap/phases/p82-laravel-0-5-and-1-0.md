# P82: Laravel 0.5 and 1.0

- **Status:** in progress
- **Source:** Laravel 0.5.0's changelogs and upgrade guides, `roadmap/research/roadmap-2026-12-22.md`
- **Milestone:** 0.6.0, then 0.7.0
- **Depends on:** #1042 for T82.1 and what follows
- **Goal:** each Laravel release has a Halogen that runs on it within days, and Halogen drops what Laravel gives.

**Binding rules.** Replace only what a Laravel release has, never an open pull request. Don't rewrite what works. Where the SDK has a bug that reaches a user, keep Halogen's own code one more minor.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T82.1 | **`main` on the 0.5.0 tags,** in both languages, the examples and the frameworks' skills in `.agents/skills`. | `rust/Cargo.toml`, `rust/Cargo.lock`, the five `go.mod` files | done |
| T82.2 | **`main` at `0.6.0-dev.0`** (D81), from the branch `build/0.6.0-dev`. | the manifests | done |
| T82.3 | **Go's previous and next record on MySQL and MariaDB.** Every record answers the same place and neighbours in a list sorted by a date or a relationship. It fails the nightly round, and no release has it. | `go/internal/bind/neighbours.go` | done |
| T82.4 | **The Rust assistant on Halogen's own clients,** as 0.5 has them, while laravel/rust-framework#1304 and #1339 are open. Both are in 0.5.0, and [the SDK's public API avoids neither whole](p56-generative-ui-and-assistant.md#the-provider-layer). | `rust/halogen/src/assistant` | done |
| T82.5 | **Halogen's own mails in the reader's language:** the sign-in code, the email change and a discussion's notice, whose title is worded on delivery. | the mails and notifications of both languages | done |
| T82.6 | **Go's queue carries the language.** `Locale` in `go/origin.go` goes once an empty language no longer stands for something else. | `go/origin.go` | dropped: Laravel's queue fake runs a job without its payload, and an empty `Locale` says that no request started the work |
| T82.7 | **The 0.6 upgrade guide as one account,** in the order in which a reader meets each change. | `docs/prologue/upgrade/0-6.md` | done |
| T82.8 | **0.6.0, then the eight plugins on it.** | the release workflow, the plugins' repositories | in progress: 0.6.0 shipped on 2026-12-23, and the plugins follow |
| T82.9 | **What Laravel merges next:** API resources and OpenAPI, MCP, `RequirePassword`. Each replaces Halogen's own only where it covers what a host uses. | the API, `ai`, accounts | todo: once released |
| T82.10 | **0.7.0 on Laravel 1.0,** in both languages, with the plugins. | both implementations | todo: when Laravel tags it |
