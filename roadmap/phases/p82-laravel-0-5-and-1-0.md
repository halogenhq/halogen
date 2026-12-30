# P82: Laravel 0.5, 0.7 and 1.0

- **Status:** in progress
- **Source:** Laravel 0.5.0's changelogs and upgrade guides
- **Milestone:** 0.6.0, 0.8.0 (D98), then 0.10.0 on Laravel 1.0
- **Depends on:** #1042 for T82.1 and what follows
- **Goal:** each Laravel release has a Halogen that runs on it within days, and Halogen drops what Laravel gives.

**Binding rules.** Replace only what a Laravel release has, never an open pull request. Don't rewrite what works. Where the SDK has a bug that reaches a user, keep Halogen's own code one more minor.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T82.1 | **`main` on the 0.5.0 tags,** in both languages, the examples and the frameworks' skills in `.agents/skills`. | `rust/Cargo.toml`, `rust/Cargo.lock`, the five `go.mod` files | done |
| T82.2 | **`main` at `0.6.0-dev.0`** (D81), from the branch `build/0.6.0-dev`. | the manifests | done |
| T82.3 | **Go's previous and next record on MySQL and MariaDB.** Every record answers the same place and neighbours in a list sorted by a date or a relationship. It fails the nightly round, and no release has it. | `go/internal/bind/neighbours.go` | done |
| T82.4 | **The Rust assistant on Halogen's own clients,** as 0.5 has them, for [what the SDK lacks](p56-generative-ui-and-assistant.md#the-provider-layer). The clients go once a release passes each case there. 0.7.0 doesn't: a refusal on Chat Completions is an empty answer. | `rust/halogen/src/assistant` | done |
| T82.5 | **Halogen's own mails in the reader's language:** the sign-in code, the email change and a discussion's notice, whose title is worded on delivery. | the mails and notifications of both languages | done |
| T82.6 | **Go's queue carries the language.** `Locale` in `go/origin.go` goes once an empty language no longer stands for something else. | `go/origin.go` | dropped: Laravel's queue fake runs a job without its payload, and an empty `Locale` says that no request started the work |
| T82.7 | **The 0.6 upgrade guide as one account,** in the order in which a reader meets each change. | `docs/prologue/upgrade/0-6.md` | done |
| T82.8 | **0.6.0, then the eight plugins on it.** | the release workflow, the plugins' repositories | done: 0.6.0 and a 0.2.0 of each plugin shipped on 2026-12-23 |
| T82.9 | **What Laravel merges next.** Each replaces Halogen's own only where it covers what a host uses. The table below has the verdicts. | the API, `ai`, accounts | in progress: the verdicts on 0.7.0 are below. API resources (rust#1267), the OAuth server (rust#1502) and MCP (rust#1142) aren't in it |
| T82.10 | **0.8.0 on Laravel 0.7,** in Rust and Go, with the plugins. | both implementations and `plugins/` | done: released 2026-12-27 |
| T82.11 | **Sort a list by a sum, an average, a maximum or a minimum of related records,** in Rust, Go and PHP together. Rust orders by the relation aggregates of Laravel 0.6 (rust#1416). A sum of nothing sorts as 0. An empty average, maximum or minimum comes last in both directions unless `sort_nulls` says otherwise (D41). A related resource with soft deletes keeps its trash out of the order as it does out of the value, for which Rust totals the related table in a subquery of its own, since those aggregates take no condition. SQLite reads that table again for each row of a long list. A user can't sort by a column that they don't see. | the order of each engine, `conformance/http/lists` | done |
| T82.12 | **0.10.0 on Laravel 1.0,** in Rust and Go, with the plugins. | both implementations and `plugins/` | in progress on `build/laravel-1-port`, which pins a commit of `0.x`. The tags take its place |

## The port

| Framework | Version | Where |
|---|---|---|
| Laravel Rust | 0.7.0 | `rust/Cargo.toml`, each `plugins/*/rust/Cargo.toml`, and The Forge's theme and Redirects |
| Laravel Go | 0.7.0 | the fourteen `go.mod` files: the module, The Forge, Redirects, Shop and the ten plugins |
| Laravel PHP | 13.49 or later | `php/composer.json` |

**What breaks Halogen.**

| Change of Laravel | What Halogen does |
|---|---|
| A command's `isolation_lock_expires_at` is `isolated_for` (rust#1413). The old name compiles and falls back to one hour | `halogen:prune` sets `isolated_for` |
| `auth.login` doesn't ask for Laravel's second factor (rust#1472, go#929) | A password, a social login and a registration go through `log_in` and `LogIn`, which lead to the application's challenge page. A passkey, the panel's own challenge and an impersonation ask nothing more |
| `auth.validate` counts failures and refuses with a `429` (rust#1472, go#929) | The refusal shows under the login field, with the panel's `Lockout` |
| `validate` returns an error for a wrong password and for a wrong reset token, in place of no user (rust#1609, go#1010) | The login and the reset tell them apart by `InvalidCredentials` and `InvalidResetToken` in Rust, and `ErrInvalidCredentials` and `ErrInvalidResetToken` in Go |
| `DiskConfig` may grow, and has a disk of the application's own driver (rust#1515, go#1032) | Such a disk counts as private, as an S3 bucket does. The Media library serves its files through its own route. A panel's own file fields need a driver that signs URLs |
| An update writes each value it's given and moves `updated_at` (rust#1625, go#946) | A save leaves out the values that the record holds, or saving an unchanged form would be a conflict for everyone who has it open. A Rust resource without pages writes its whole input |
| Plurals follow Doctrine in Rust and Go | Slugs and labels use Laravel's helpers. `pluralizer` and `go-pluralize` are gone. The 0.8 upgrade guide lists the names that change |
| `m.Proxies` is `m.TrustedProxies` (go#818) | Shop's deployment sample |
| `numeric.Decimal` has no `==` in Go 0.7, and two `any` that hold one panic | Nothing: records, stores and targets are compared by key or after `Comparable()`, and values with `reflect.DeepEqual` |

These change nothing in Halogen: a route's constraint decides whether the route matches (go#819), a rollback puts a model's fields back (go#823), a value changed in place is written (go#820), a multipart body has the body limit unless a form reads it (go#688), and responses sort their JSON keys (go#821). Neither does 0.7's `ASSET_URL`, since a panel serves its own files.

**What Laravel covers.**

| Halogen's | Laravel's | Verdict |
|---|---|---|
| Plurals | `str`'s plural | replaced |
| The callback URL of each panel's social login, and in Go the keys of a registered provider | `redirect_uri` (rust#1654) and `Options.RedirectURI` (go#1056) | replaced. Go's application gives its provider's keys to `app.SocialProvider`, as Laravel's docs do |
| The codes of a foreign key that restricts at once | rust#1651, go#1060 | replaced. Go keeps MySQL's 1217, which Laravel doesn't classify |
| The cache lock's wait through a deadlock on MySQL | rust#1455 | replaced |
| The `queue:retry` command to copy, in the Rust Operations plugin | `queue::retry` (rust#1451) | replaced by the Retry actions that Go and PHP have. A batch keeps its command: Rust has no public retry of one |
| The login's limit | `auth.validate`'s | stays. Laravel's has no limit of a network whatever the login, and a right password that the access rule refuses clears its count |
| Password confirmation | `Auth::confirm_password`, `RequirePassword` and Go's `auth.ConfirmPassword` | stays. Halogen's takes a passkey, a code or a recent login, has a timeout for each panel and resumes the action |
| Second factors | `TwoFactor`, `auth.LoginWithTwoFactor` | stays. Halogen's has email codes, passkeys and required factors |
| Access tokens | rust#1435, go#867 | stays. Laravel's have no panel, resource, tenant or OAuth |
| File deletes, one request each | `delete_many`, `storage.DeleteMany` | replaced for a record's files, a save's, the prune's and the Go Media library's. Stays for Backup, which deletes one archive, and PHP, whose `delete` sends one request a file for a list too |
| The unique values of a repeater's field | the `distinct(field)` rule (rust#1506) | stays. Laravel's reads a typed struct's list. Halogen's reads the declared form, compares only items of the same block, looks inside a field of several values and lets any number of toggles stay off |
| Logging out other devices | `logout_other_devices`, `auth.LogoutOtherDevices` | none of Halogen's. A new password in the profile does it already, through Laravel's `update_password` |
| Forwarded headers | `trust_forwarded_headers`, `m.TrustedHeaders` | none of Halogen's. The panel reads the scheme, host and address that Laravel resolved |
| A message that can't be delivered | `queue::Refused` (rust#1410) | none of Halogen's, which has no mail transport and no notification channel |
| Pauses in tests | `task::fake_sleep` (rust#1454) | not used. Halogen's unit tests pause Tokio's clock, and The Forge's sleeps wait for real tasks |
| AI clients | the AI SDKs | stay. 0.7.0 of both SDKs reports a stream that was cut off, and neither passes every case of `conformance/assistant` ([what each lacks](p56-generative-ui-and-assistant.md#the-provider-layer)) |

## The day of 1.0's tag

1. Read the changelog and the upgrade guide of 1.0.0, and each framework's log from 0.7.0 to the tag. Look for silent renames, as `isolated_for` was.
2. Go: `go.laravel.com v1.0.0` in the fourteen `go.mod` files, `go mod tidy`, the suites. Go waits for nobody, since Spatie's modules set a minimum.
3. Rust: `laravel-rust = "1.0"` in the manifests that the port's table names.
4. Spatie's eight crates, `laravel-package-tools` first. Each requires `laravel-rust <1.0`, so Cargo resolves a second Laravel for them. The Backup, Health, Media library, Operations, Permissions, Tags and Translatable plugins and The Forge don't compile until they release. Halogen's own crates, Shop and the Feature flags, Maps and Settings plugins do.
5. The skeletons' skills from their 1.0 tags, with the commits in `rust/AGENTS.md` and `go/AGENTS.md`, the version lines there and in `AGENTS.md`, and the skeleton's tag in `nightly.yml`'s `plugin` job.
6. Docs: "Updating Laravel" in that minor's upgrade guide for Rust and Go, the support policy, the installation page and the release notes.
7. The night on the branch, for MySQL, MariaDB, the packages and the first installs.

**What 0.6 allows later.** P45 T45.7 lifts the one test thread on SQLite files (rust#1456). T82.11 sorts by the relation aggregates.
