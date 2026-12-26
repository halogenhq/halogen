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
| T82.9 | **What Laravel merges next.** Each replaces Halogen's own only where it covers what a host uses. The table below has the verdicts. | the API, `ai`, accounts | in progress: API resources (rust#1267), the OAuth server (rust#1502), MCP (rust#1142) and Go's second factors (go#929) are open on 2026-12-26 |
| T82.10 | **0.8.0 on Laravel 1.0,** in Rust and Go, with the plugins. | both implementations and `plugins/` | in progress: the port is on `build/laravel-1-next`, over the 0.8 line, on Laravel's `0.x` of 2026-12-25. It waits for Laravel's tag and Spatie's crates |
| T82.11 | **Sort a list by a sum, an average, a maximum or a minimum of related records,** in Rust, Go and PHP together. Rust orders by the relation aggregates of Laravel 1.0 (rust#1416), so no language gets it on 0.5. A sum of nothing sorts as 0. An empty average, maximum or minimum comes last in both directions unless `sort_nulls` says otherwise (D41). A related resource with soft deletes keeps its trash out of the order as it does out of the value, for which Rust needs those aggregates with a condition. A user can't sort by a column that they don't see. | the order of each engine, `conformance/http/lists` | after T82.10 |

## The port

| Framework | Pin | Where |
|---|---|---|
| Laravel Rust | `cafce43e5a35` | `[patch.crates-io]` in `rust/Cargo.toml`, and `allow-git` in `rust/deny.toml` |
| Laravel Go | `d6ab2f445baf` | the twelve `go.mod` files: the module, The Forge, Redirects, Shop and the eight plugins |
| Laravel PHP | 13.47 or later | `php/composer.json` |

**What breaks Halogen.**

| Change of Laravel | What Halogen does |
|---|---|
| A command's `isolation_lock_expires_at` is `isolated_for` (rust#1413). The old name compiles and falls back to one hour | `halogen:prune` sets `isolated_for` |
| `auth.login` doesn't ask for Laravel's second factor (rust#1472) | A password, a social login and a registration go through `log_in`, which leads to the application's challenge page |
| `auth.validate` counts failures and refuses with a `422` (rust#1472) | The refusal shows under the login field, with the panel's `Lockout` |
| Plurals follow Doctrine in Rust and Go | Slugs and labels use Laravel's helpers. `pluralizer` and `go-pluralize` are gone. The 0.8 upgrade guide lists the names that change |
| `m.Proxies` is `m.TrustedProxies` (go#818) | Shop's deployment sample |

These change nothing in Halogen: a route's constraint decides whether the route matches (go#819), a rollback puts a model's fields back (go#823), a value changed in place is written (go#820), a multipart body has the body limit unless a form reads it (go#688), and responses sort their JSON keys (go#821).

**What Laravel covers.**

| Halogen's | Laravel's | Verdict |
|---|---|---|
| Plurals | `str`'s plural | replaced |
| The cache lock's wait through a deadlock on MySQL | rust#1455 | replaced |
| The `queue:retry` command to copy, in the Rust Operations plugin | `queue::retry` (rust#1451) | replaced by the Retry actions that Go and PHP have. A batch keeps its command: Rust has no public retry of one |
| The login's limit | `auth.validate`'s | stays. Laravel's has no limit of a network whatever the login, and a right password that the access rule refuses clears its count |
| Password confirmation | `Auth::confirm_password` | stays. Halogen's takes a passkey, a code or a recent login, has a timeout for each panel and resumes the action |
| Second factors | `TwoFactor` | stays. Halogen's has email codes, passkeys and required factors |
| Access tokens | rust#1435, go#867 | stays. Laravel's have no panel, resource, tenant or OAuth |
| AI clients | the AI SDKs | stay until both SDKs name a refusal and Go's reports a stream that was cut off (go#896, go#903) |

## The day of the tag

1. Read the changelog and the upgrade guide of 1.0.0, and each framework's log from the pins to the tag. Look for silent renames, as `isolated_for` was.
2. Go: `go.laravel.com v1.0.0` in the twelve `go.mod` files, `go mod tidy`, the suites. Go waits for nobody, since Spatie's modules set a minimum.
3. Rust: `laravel-rust = "1.0"` in `rust/Cargo.toml` and in each `plugins/*/rust/Cargo.toml`, twice in each. Remove the patch and `allow-git`.
4. Spatie's eight crates, `laravel-package-tools` first. Each requires `laravel-rust <1.0`, so Cargo resolves a second Laravel for them. Seven of the eight plugins and The Forge don't compile until they release. Halogen's own crates, Shop and the Settings plugin do. The crates' code compiles on `0.x`, so they need a wider requirement and no change of code.
5. `model_that_is_not_a_model.stderr` takes the registry's path.
6. The skeletons' skills from their 1.0 tags, with the commits in `rust/AGENTS.md` and `go/AGENTS.md`, the pins' lines there and in `AGENTS.md`, and `v0.5.0` in `nightly.yml`'s `plugin` job.
7. Docs: a "Laravel 1.0" step at the top of the 0.8 upgrade guide for Rust and Go, the support policy, the installation page and the release notes.
8. The night on the branch, for MySQL, MariaDB, the packages and the first installs. Before the tag, `packages` and `first install` fail in Rust: a package drops the patch, and 0.5.0 has no `isolated_for`.
9. 0.8.0, with the plugins.

**After it.** P45 T45.7 lifts the one test thread on SQLite files (rust#1456). Once go#929 merges, Go's logins ask for Laravel's second factor as Rust's do, and `Validate`'s `429` shows under the login field.
