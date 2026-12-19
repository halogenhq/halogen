# P75: Laravel 0.4

- **Status:** done
- **Effort:** 15 tasks in four waves: three large, nine medium and three small.
- **Source:** the maintainer's request of 2026-12-16 to study what Laravel 0.4 changes and to let Laravel, Rust and Go do what Halogen does by hand (D75). The [research](../research/laravel-0.4-2026-12-16.md) holds the evidence, with each finding's files and lines, and the choices that it left open.
- **Milestone:** M6, waves L0 to L3, released as 0.4.0
- **Depends on:** P74 E1 to E4. P74 E5 follows L2, then Y4. Neither waits for the release.
- **Upstream:** `laravel-rust` 0.4.0 and `go.laravel.com` v0.4.0. It answers U8, U9, U24, U25, U28, U29, U35, U48, U55, LG16 and LG21, and LG9 and LG11 in part.
- **Priority:** must-v1
- **Goal:** Halogen 0.4 runs on Laravel 0.4 in both editions, holds no code that Laravel 0.4 makes needless, and works better where Laravel 0.4 allows it.

## Rules

- **Laravel's first, the rest ours.** What Laravel does and a panel's user or host can't tell from ours goes. Halogen keeps only what Laravel's lacks and a person sees, and says in one line what that is.
- **Read upstream, then write.** A lane starts from the frameworks' newest commits, since the research read them before the tag, and takes each API from its source and its docs.
- **Both editions move together,** with an HTTP case or a parity case where the wire or the behavior is shared.
- **Nothing for an older Laravel stays:** no version checks, aliases or second paths.
- **A task is done with its tests, both editions' docs pages and its entry in the upgrade guide.**
- **Until the tags exist,** `main` builds on `0.x`, through `[patch.crates-io]` at the commit that the lock file holds and a pseudo-version in `go.mod`. T75.15 puts the tags in their place, since a crate that needs a patch can't be published.

## Tasks

| Task | Scope | Size | Wave | Status |
|---|---|---|---|---|
| T75.1 | **CI that tells when Laravel moves.** The framework legs' four faults, a daily `laravel-next.yml` on both `0.x` branches that fails visibly, also once their version leaves Halogen's requirement, and a new application's first install on Go | M | L0 | done |
| T75.2 | **The newest release of every tool (D76).** TypeScript 7, Node 26, syn 3, brotli 9, the databases' newest releases in CI, and Halogen's crates pinned to each other | M | L0 | done |
| T75.3 | **Rust on 0.4.** See the notes | M | L1 | done |
| T75.4 | **Go on 0.4.** See the notes | M | L1 | done |
| T75.5 | **What a user reads of an error is what Laravel calls public.** `errors::public_message` wherever a toast, the API, MCP or an import's failed rows show an error | S | L2 | done |
| T75.6 | **Accounts.** Resets by email in both editions, a login key that ignores accents, a confirmation that counts before it verifies, Laravel's own events beside Halogen's, remembered logins in the trail, the panel's own social callback, the host's remember lifetime. See the notes | M | L2 | done |
| T75.7 | **A write and its files end together.** SQLite's own write lock, a save whose listener fails after the commit, and copies deleted when an outer transaction rolls back, in both editions | M | L2 | done |
| T75.8 | **Downloads that download, under their name.** `downloadUrls` beside `fileUrls` in the contract, signed with the name, and an export's file through `disk.download` | M | L2 | done |
| T75.9 | **Exports, links and logs read once.** The streamed export's keys in one read, one query less per synced relation, attaches that can't race, the activity log by `ChunkByIDDesc`, `LoadMissing` on the View page, and the two queries per row that the research found | M | L2 | done |
| T75.10 | **Packages register themselves.** `app.builder` and a plugin's own `ServiceProvider` in Rust. In Go one `laravel.Builder` registry, a panel that brings its renderer and stores, and `console.New`. See the notes | L | L2 | done |
| T75.11 | **Queued work tells once and can be tried again.** `RecordsChanged` with `keys`, a failed import resumed from the panel, a prune that runs once, and one export per click. See the notes | L | L2 | done |
| T75.12 | **Ties round away from zero,** as Laravel and the databases do, in both editions' averages | S | L2 | done |
| T75.13 | **The Forge and Shop in Laravel 0.4's own words:** `model.Model` in every Go model, inferred relations, `client.Find`, `throttle` on the site's login, one listener for both logins, a plugin with its provider, meetups by distance (U48) | M | L3 | done |
| T75.14 | **Docs and skills.** The 0.4 upgrade guide of each edition, compatibility, the support policy, Laravel Cloud, the pages that each task names, and the frameworks' own skills from their skeletons | L | L3 | done: both editions' 0.4 upgrade guides and the pages that 0.4.0 shipped with |
| T75.15 | **0.4.0.** The full matrix on the tags, one changelog section, and the release that the maintainer approves | S | L3 | done: `v0.4.0`, then the security patch `v0.4.1` |

## Notes

**T75.3, Rust on 0.4.** The version and everything that loses data or answers wrongly without it land in one pull request.
- `Ulid::from_parts` is gone. The prune finds a panel's imports by their work files, as Go does, deletes their receipts by ID and then the files, and leaves another panel's alone. `prune_imported_rows` takes the imports' IDs.
- The discussions' prune compares parsed keys.
- The panel's Precognition middleware takes the header out after it has read it, and answers `Vary: Precognition`.
- `one_of` and `not_one_of` take `IntoRuleChoice`. `TestRequest::precognitive` and `assert_successful_precognition` replace ours.
- The upgrade guide holds the migration of stored ULIDs, compiled and tested on a database seeded with uppercase ones.
- A panel's request overflowed a debug build's 2 MiB stack: `request.user()` is a larger future on 0.4, and Halogen had added middlewares of its own. `boxed` holds the large futures by pointer, and `enqueue` gives a job that `sync` runs inline a task of its own.
- **Done when:** each kind of Precognition route answers 204 or 422 in a test, and a running import keeps its receipts through a prune on PostgreSQL and SQLite.

**T75.4, Go on 0.4.**
- `AttachTo`, `DetachFrom`, `HasWhere`, `DoesntHaveWhere` and the relation's name last, found by grep, since a call with a string key compiles and panics. The tenant registration stub is one of them, and its test type-checks what it writes.
- The panel's routes are marked `.Precognitive()`. A form that passes Laravel's validation goes on to Halogen's: the items' rules, the dependent options and the step's hook.
- **Done when:** an invalid repeater item under a wizard step is refused, a Precognition request writes neither the session nor the CSRF cookie, and no `"name", key` call of `Attach` is left in the module, its stubs, the examples and the docs.

**T75.6, accounts.**
- The contract's page prop `login` of the reset pages becomes `email`.
- A panel dispatches Laravel's `AttemptingLogin`, `LoginFailed`, `LoginThrottled` and `Registered` where it doesn't go through Laravel's guard. Halogen's events stay: they carry the panel and the address.
- A refused reset fires no `PasswordResetLinkSent`, and in Go, which mutes the guard's events with `event.Muted`, impersonation fires no `LoggedIn` for the person impersonated.
- In Rust impersonation still fires Laravel's `LoggedIn`. At `dc1a14e3`, `Auth::log_in` in `crates/http/src/auth/guard.rs` emits it on every login, the `PendingLogin` that `Auth::login` returns takes only `remember`, and `crates/events/src/event/mod.rs` has no public call that mutes an event outside a test's fake. A listener tells an impersonation by `halogen::events::ACTOR` in the request's hidden context, as the impersonation page's sample does.
- In Rust, social login names its own callback, so two panels can offer one provider and `*_REDIRECT_URI` goes.

**T75.10, packages.**
- A Rust plugin ships the `ServiceProvider` that any package ships, and `Plugin::config` and `Plugin::services` go.
- A Go host lists its console package and its panels. `IsRegistered`, the four global maps and the "list X before the panel" errors go. Two panels that bring different stores of one type are refused at boot.

**T75.11, queued work.**
- A queued run, an import and a reorder send one event per 100 records. A single write sends its own at once, since a request that its browser leaves runs no finish callback. An open list reloads at most once per interval.
- "Try again" on a failed import goes through `workflow::retry`, for the run's owner, in its panel and tenant, while its files are kept. P66 T66.8 starts from the same calls.
- A short lock per user, resource and query stops a second click on Export.

**T75.15, what goes back with the tags.** The patch in `rust/Cargo.toml` and `allow-git` in `deny.toml` go, CI's `cargo package` verifies again (without `--no-verify`, with `--features laravel-rust/database-postgres`), `model_that_is_not_a_model.stderr` gets the registry's path, and `full.yml`'s `skeleton-rust` and `plugin-template` lose the step that copies `laravel-rust-0.x.toml`. Both skeletons' jobs take the tag `v0.4.0`.

## Order

1. **L0:** T75.1 ‖ T75.2, before the ports, so that their CI can be trusted.
2. **L1:** T75.3 ‖ T75.4, with nothing beside them.
3. **L2,** three lanes:
   - **Accounts and errors:** T75.6 ─▶ T75.5.
   - **Writes, files and lists:** T75.7 ─▶ T75.8 ─▶ T75.9, T75.12.
   - **Packages and queued work:** T75.10 ─▶ T75.11.
4. **L3:** T75.13 ‖ T75.14, after P74 E5, whose surface they show. T75.15 when Laravel has tagged 0.4.0 and the maintainer calls it.
