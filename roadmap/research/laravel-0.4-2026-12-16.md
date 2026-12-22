# Laravel 0.4

Five reports of 2026-12-16 on what Laravel for Rust and Laravel for Go change between v0.3.0 and their `0.x` branches, and what Halogen does with it. P75 is planned from them. Nothing was built or run: a claim marked "by reading" or "not confirmed" needs its test. The frameworks were read at `dc1a14e3` (Rust, 141 commits past v0.3.0) and `63fbdeeb` (Go, 81 commits), and Halogen at `485c130db`, before either framework tagged 0.4.0, so each lane reads what was merged upstream after those commits first.

Paths: `F/` is the framework's repository, `H/` is Halogen's `rust/` in the first report and `rust/halogen/src/` in the second, and `FW` is Laravel for Go's repository.

## What P75 settled where the reports differ or leave a choice

| Point | Decision |
|---|---|
| Uppercase ULIDs on PostgreSQL and SQLite | Rust's upgrade guide holds the migration, which runs before the new version starts, and a query that finds what is left. No `halogen:doctor` check and no query that matches both cases: both would serve one version's upgrade. `existing_keys` compares parsed keys |
| ULIDs in Go | A host leaves the ids of Halogen's tables as they are, since references hold them as text and both cases parse |
| Precognition | Rust's panel strips the header after it read it, because `.precognitive()` answers without the handler. Go's routes are marked `.Precognitive()`, and a passed form still runs Halogen's own checks. Each is what its framework allows, and the HTTP cases hold both to one answer |
| Files of a write that rolls back | One design in both editions: the write's observer deletes the copies when the transaction rolled back, and keeps them when the outcome is unknown |
| Exports as a unique workflow | No. Exports run in parallel batches that a user already follows and cancels. A short lock per user, resource and query stops the double click |
| Exports redirected to a signed URL | No: the link works for anyone while it lives |
| Password resets | Both editions ask for `email` whatever the login field is, and the contract's page prop is renamed |
| Retrying a failed import | In both editions, from the failure's notification and the queued runs' widget |
| `halogen.For[U]()` in Go | Decided with E5 (T74.20), which rewrites that surface |
| A social login client per tenant | Backlog |
| Logout | Ends every remembered session, as today |

## Rust: the data side

Read on 2026-12-16. Halogen is `main` at `485c130db`, the framework is `0.x` at `dc1a14e3` (141 commits since `v0.3.0`). Nothing was built or run: a finding marked "by reading" comes from the code alone and needs its test.

Paths: `H/` is Halogen's `rust/`, `F/` is the framework's root.

### 1. Must change

#### 1.1 `Ulid::from_parts` is gone (two places)

`laravel::str::Ulid` is a type of its own (`F/crates/core/src/str/ulid_type.rs`), lowercase in text, JSON and binds. Its only own method is `timestamp_ms()` (`F/docs/upgrade.md:24-38`).

| Place | Fix |
|---|---|
| `H/halogen/src/console/prune.rs:306-309`, `imports_before`, and its tests at `:351-373` | Delete it, see 1.2 |
| `H/examples/demo/database/seeders/mod.rs:34-36`, `ulid_at` (used in `staff.rs:167`, `newsroom.rs:523`, `audience.rs:164,176`) | `::ulid::Ulid::from_parts(..).into()`, with `ulid = "3"` in the demo. The roadmap's backlog row names only the first place |

#### 1.2 The first prune deletes the receipts of running imports (SQLite, PostgreSQL in byte order)

- `prune_imported_rows` deletes `import_id < before` as text (`H/halogen-macros/src/import.rs:247-256`, `H/halogen-macros/src/relation_manager.rs:866-875`).
- Stored ids are uppercase and the cutoff becomes lowercase. In byte order every uppercase id sorts below it, so every receipt goes at any age.
- A chunk that is retried after that writes its rows twice.
- PostgreSQL in a language's collation, such as `en_US.utf8`, should order the two cases by time, so it would lose nothing here: not confirmed.
- **Fix, as Go does** (`go/queued_import.go:111-145`, `go/exports.go:410-460`):
  - Read the ids of the panel's imports from the paths of its work files.
  - Keep those whose `id.parse::<Ulid>()?.timestamp_ms()` is before the cutoff.
  - Delete with `import_id in (..)`, then delete the files.
- `prune_imported_rows(&self, before: &str)` becomes `prune_imported_rows(&self, imports: &[String])` on `ResourceImports` (`H/halogen/src/resource/capabilities.rs:1015`) and `ManagesRelation` (`H/halogen/src/relation_manager.rs:121`).
- `forget` deletes the directory before the rows (`H/halogen/src/import/workflow.rs:136-149`). Swap them, since the files are how the panel knows its imports.
- Needs no migration, works with ids of either case, and gives "One panel's prune keeping to its own files" (roadmap `:316`) if the walk keeps to the panel's workplace directory (`H/halogen/src/workplace.rs:55`, `H/halogen/src/export/queued.rs:331-355`).
- Size M, about -35 +60. Tests: an uppercase and a lowercase id, each old and recent, on PostgreSQL and SQLite; a second panel's import stays.

#### 1.3 `halogen:prune` deletes every discussion of a ULID-keyed resource (all engines)

- `existing_keys` answers keys written again from the database, so lowercase (`H/halogen-macros/src/discussion.rs:381-408`).
- `prune` compares them as text with the stored, uppercase `context_key` (`H/halogen/src/discussions/mod.rs:193-206`). None match, so `forget` deletes them all. MySQL too, as the comparison is Rust's.
- A host that lowercases its own keys but not `context_key` has the same loss.
- **Fix:** `existing_keys` returns the input keys whose parsed key exists, comparing parsed keys.
- On PostgreSQL and SQLite the query itself binds lowercase and misses uppercase rows, so before the host migrates the fix needs one more condition: where a parsed key's text differs from the input, also match `col(key).is_in(inputs)` as text. It holds whatever the host did so far.
- In the same change, `keys()` (`discussion.rs:176-188`) plucks a key per message and removes duplicates in memory: use `.distinct()` (`F/crates/database/src/db/builder.rs:475`).
- Size S. Test: a ULID-keyed fixture with an uppercase row and context, then a lowercase row with an uppercase context; a deleted record's messages still go. In The Forge only the stores' own models have ULID keys, so its tests don't cover this today.

#### 1.4 Uppercase rows stop matching (PostgreSQL, SQLite) until the host migrates

By reading, on rows written before the upgrade:

| Feature | What happens | Where |
|---|---|---|
| OAuth tokens | Still authenticate, by hash, but **can't be revoked**: `revoke_token`, `revoke_tokens`, `revoke_consent` and `rotate_token` match no row | `H/halogen-macros/src/oauth_store.rs:186,282-321`, `find_token` at `:266` |
| OAuth consents | Not found, so consenting again writes a second row | `oauth_store.rs` |
| Personal access tokens | Stop authenticating, and revoking answers 404 | `H/halogen/src/ai/tokens.rs:283`, `H/halogen-macros/src/access_token.rs:74-118` |
| Saved views, notifications, discussion edits and replies, drafts | 404, or nothing changes | `saved_view.rs`, `discussion.rs` |
| Activity list and timeline, older messages | In byte order (SQLite, PostgreSQL in C) `id < before` is true for every uppercase row, so pages repeat | `H/halogen-macros/src/activity_log.rs:60-72,110`, `discussion.rs:74-85` |
| Unread counts | In byte order `id > seen` is false for uppercase rows | `discussion.rs` |

**Upgrade path for hosts:** a sample migration in `docs/rust/upgrade/0-4.md`, marked high impact, compiled like the others. 0-3.md did one for `origin`.

1. Stop the panel and the workers: a 0.3 process keeps writing uppercase ids.
2. PostgreSQL and SQLite only. MySQL's and MariaDB's default collations ignore case.
3. Drop the foreign keys to `halogen_oauth_clients` (`H/examples/demo/database/migrations/2026_12_09_120000_create_halogen_oauth_tables.rs`), then add them again after the updates. They cascade on delete only.
4. `SET id = lower(id)` on notifications, saved views, the activity log, discussion messages, drafts, access tokens, and OAuth clients, consents, codes, tokens and identities.
5. Lowercase `parent_id` of discussion messages and `oauth_client_id` of consents, codes and tokens.
6. Only for resources keyed by a ULID, lowercase the activity log's `record_key`, the discussions' `context_key` and the drafts' `record_key`. Other string keys may depend on case.
7. Leave `imported_rows` and `batch`: queued payloads hold the same text and compare by equality.

Old bearer tokens work again after it, since an id parses in either case. Size M with its page. Test: run the sample on a database seeded with uppercase ids, then revoke a token, page the log and open a saved view.

#### 1.5 Literals that change case

- `conformance/http/lists/saved-view-of-another-owner.json:24,76` expects an uppercase id in the response. Lowercase it and its paths, with the seeds: `H/examples/demo/database/seeders/newsroom.rs:371`, `go/examples/demo/database/seeders/newsroom.go:308` and Go's alphabet at `seeders.go:59`.
- Review: `H/halogen/src/form/input.rs:1305`, `table/filters/select_filter.rs:457`, `H/examples/demo/tests/activity/timeline.rs:156`.
- Docs: `docs/rust/deployment/workers.md:63-64`, `docs/rust/integrations/access.md:70`, `docs/go/deployment/workers.md:61-62`.
- Leave the corpus (checksums) and `form/json_schema.rs`, whose pattern takes either case.

#### 1.6 Rounding ties

`Decimal::round` now rounds halves away from zero (`F/crates/core/src/numeric.rs:149-152`). `round_half_even` (`H/halogen/src/widgets/aggregate.rs:388-403`) gives the same on both versions, so nothing breaks. See 2.5 to drop it. Shop's `.round(2)` in `H/examples/shop/docs/actions/src/bulk_actions.rs:112` changes on ties only.

### 2. Replace ours with Laravel's

#### 2.1 SQLite's write that changes no row (U24). S, low risk

- 0.4 sends `BEGIN IMMEDIATE` for each outermost transaction on a writable SQLite connection (`F/crates/database/src/db/transaction.rs:812`).
- Delete the `sqlite` branch, its doc paragraph and the imports in `H/halogen/src/model_database.rs:84-113`; fix the comment in `H/halogen-macros/src/multi_factor_authentication.rs:125` and "Concurrent saves" in `docs/rust/reference/databases.md`. About -20 +2.
- Pages gain the lock, which they lack today: `H/halogen/src/page/mod.rs:136-141` calls plain `db::transaction`.
- Tests: the existing stale-version tests on SQLite, and two page saves side by side.

#### 2.2 A save whose after-commit work fails deletes its own files. M, medium risk. **A bug today**

- `settle(files, saved.is_ok())` (`H/halogen-macros/src/resource/saving.rs:358,448`) takes `AfterCommitError` for a failed save. The record is committed, then `discard` deletes the files it names. A host's failing listener of `RecordCreated` is enough (`F/docs/events.md:399`).
- The user also sees an error for a record that exists, and may create it twice.
- Pages guard against it with `has_committed` (`H/halogen/src/page/form.rs:83-88`). Resources don't.
- **Fix, one place:** `model_database::transaction` and `page::transaction` keep the closure's value. On `AfterCommitError` they report the error and return the value. `has_committed` and its tests go.
- **Where observers help** (`db::observe_transaction`, `F/crates/core/src/db/callbacks.rs:175-247`):
  - A `COMMIT` whose reply was lost is `Unknown`: keep both the new and the replaced files, and report. Today the new ones are deleted.
  - A save inside an outer transaction that rolls back later leaks its stored copies, because `after_commit` drops its callback. That is an import's row (`import.rs:203`), an atomic bulk run and an undo. Keep `after_commit` for the commit, and add an observer in `task::background` that deletes the copies on `RolledBack`.
- Keep `commit()` synchronous for a save of its own: it puts the collaborative attachments in the request's context, which the handler reads after (`H/halogen/src/form/fields/file_upload.rs:862-892`).
- About -25 +50.
- **Behaviour a host sees:** a save whose after-commit listener fails answers as saved, and the failure goes to the error log.
- Tests: a failing `RecordCreated` listener with an upload, where the file stays, the answer is the redirect and the error is reported; an atomic bulk run whose second record fails leaves no file of the first; the same on a page. `Unknown` has no public way to be provoked in a test that I found.

#### 2.3 The streamed export's own keyset. M, medium risk

- `Sort::after` returns a top-level `OR` (`H/halogen-macros/src/resource/list.rs:565-612`). The framework's fix (#1248) says why that is slow: "PostgreSQL can't start an index scan from a top-level OR" (`F/crates/database/src/pagination/cursor.rs:646`). Each 500-row page restarts the scan, up to 50,000 rows.
- Upstream's `Condition::compare_row` is `pub(crate)`, and `cursor_paginate` refuses nullable columns and orders that aren't columns, so it can't replace ours.
- **Design:** do what the queued export does. Read the keys once in the list's order (`resource/export.rs:205-212`), capped at the row limit, then load pages with `frozen_pages` (`:85-111`).
- Deletes `after`, `after_values`, `keyset_pages`, `sort_value` and `relation_sort_values` (`list.rs:565-690`, parts of `resource/relations.rs`). About -150 +20. `is_keyset` stays for `numbered_page`.
- One sort instead of up to 100, correct for every order, including the ones that page by offset today.
- Trade: up to 50,000 keys in memory, and the keys' query runs before the first byte.
- Tests: each kind of order, with nulls, a relation's column and relevance, on four engines; the row cap; a record deleted during the export. The bench of a 50,000 row export before and after.

#### 2.4 Export and failure files as `disk.download`. S, low risk

- `files::download` checks `exists`, then streams with no `Content-Length` and no ranges (`H/halogen/src/http/handlers/exports.rs:316-322`, used by `imports.rs:197`).
- `disk.download(path)?.name(..).content_type(..)` gives the length, ranges, `HEAD` and the 404 (`F/crates/http/src/storage/web.rs:20-165,344`). In 0.3 already.
- About -8 +4. A missing file must still answer 404 before `ExportDownloaded` is dispatched.

#### 2.5 `round_half_even`. S, changes a documented rule

- Both frameworks round halves away from zero (Go: `numeric/numeric.go:188-222`), as do PostgreSQL's `round(numeric)` and MySQL for exact values.
- Make an average follow it: `(&sum / count).round(scale)`. About -17 in Rust, and Go's `go/widgets/aggregate.go:175` in the same change.
- Both editions' docs say half-even (`docs/rust/tables/summaries.md:52`, `widgets/stats.md:88`, Go's `stats.md:105` and `charts.md:98`). `10.00` and `10.25` average to `10.13`, where today it is `10.12`.

#### 2.6 Links. S, low to medium risk

- **Sync:** `sync_links` reads the keys before and after `sync` (`H/halogen-macros/src/resource/links.rs:74-90`). `SyncChanges` gives what changed, so the second read goes: one query less per `#[belongs_to_many]` field.
- **Attach:** two attaches side by side can link a record twice, or answer 500 on a unique index (`H/halogen-macros/src/relation_manager.rs:352,372,641`). `attach_missing` (`F/crates/database/src/model/many_to_many.rs:308`) after the row's lock closes it on PostgreSQL. An empty `attached` becomes "The selected record is invalid."
- `attach_missing` also writes join values on a link that exists, so a manager with a join form must treat `updated` as already linked and roll back.
- MySQL under REPEATABLE READ: not confirmed. Test on four engines.

#### 2.7 The named helpers

| Helper | Verdict |
|---|---|
| `with_required_where`, `load_where`, `with_count_where` | No place. Filters use `exists_where` without loading, and one closure serves count, exists, sum and avg, of which only count has a `_where` |
| `eq_if_some`, `contains_if_some`, `db::any_present` | No place. Optional filters in the demo and Shop are ranges, and there is no `ge_if_some` |
| `first_or_fail`, `find_or_fail` | On models since 0.3. Six hand-written sites: demo `admin/pages/calendar.rs:242`, `admin/pages/publications/edit_publication_profile.rs:70`, `http/handlers/posts.rs:27`, `comments.rs:27`; Shop `admin/pages/edit_store_profile.rs:40`, `docs/tenancy/src/set_up.rs:101` |
| `attach_missing` | Yes, 2.6 |
| `when_some` (0.3) | Shortens the two range filters: demo `admin/resources/posts.rs:715`, Shop `docs/tables-filters/src/query_filter.rs:115` |

Generated finders keep their own `first_record`: the same helper serves callers that take an `Option`.

### 3. Build better on it

- **Downloads keep their name on S3 (M).** `file-items.tsx:33` renders `<a href download={label}>`. Browsers ignore `download` across origins, so on S3 the file opens, or saves under its stored name. 0.4 signs the name: `disk.download(path)?.name(..).temporary_url(ttl)` (`web.rs:93`). Design: a download URL beside `fileUrls` in the contract, only for `downloadable` fields, named from `store_file_names_in`. Built in `file_urls` (`H/halogen/src/form/fields/file_upload.rs:1355-1391`) and `entries/text_entry.rs:663`, with Go in the same change: `disk.TemporaryURL(ctx, path, ttl, storage.DownloadAs(name))` (Go framework's `storage/storage.go:519,547`), where Halogen passes no option today (`go/internal/files/files.go:86`).
- **Operations' workflow runs (P66 T66.10) are unblocked.** `workflow::runs()` filters by workflow, status and attribute, and `workflow::retry(id)` retries a failed run (`F/crates/workflow/src/workflow.rs:295,455`, `F/docs/workflows.md`). It also serves retrying an import from the panel (P39 T39.2). Failed jobs (T66.8) still wait for U10.
- **Cursor and infinite tables** get index seeks through `cursor_paginate` with no code of ours (`H/halogen/src/resource/list.rs:145`). Add one `EXPLAIN` check on PostgreSQL. Numbered far pages gain nothing, as they need an offset. `order.rs` from T74.15 stays, as 0.4 has no public nulls order.
- **Distance filter on JSON (M).** `Venue::location`'s `lat` and `lng` compare as numbers on PostgreSQL, so Meetups can have "Within N km of a venue" (P49 T49.2) with a bounding box. That already worked in 0.3.0; 0.4 fixes a JSON null comparing as a value. `between` on MySQL and MariaDB: not confirmed.
- **Two N+1s found on the way (S).** Batch sizes of the activity log, a count per batch (`H/halogen-macros/src/activity_log.rs:143`): one grouped query. Connected OAuth clients, a query per consent (`oauth_store.rs:168`): one `is_in`.
- **`halogen:prune` as `isolatable` (S).** `--isolated` takes a cache lock (`F/docs/console.md:209`), for hosts that run it outside the scheduler.

### 4. Use in the demo and the docs

- **The Forge:** the Meetups distance filter; `find_or_fail` in the four handlers of 2.7; seeders fill `Json<T>` columns from plain values, about 20 `Json(..)` wrappers less (`create!` and `update!` take `T` or `&T`, `F/crates/database/src/model/write.rs`); a failing listener test on a post with a cover.
- **Shop:** `when_some` in the price filter, `find_or_fail` in the store profile.
- **Docs:**
  - `upgrade/0-4.md`: the ULID migration first, then `prune_imported_rows`, the answer of a save whose listener fails, and rounding.
  - `reference/databases.md`: SQLite takes the write lock when the transaction begins.
  - `deployment/files.md`: `AWS_PREFIX`, `connect_timeout` and `timeout`. An S3 disk has no request timeout by default (`F/docs/filesystem.md`, S3 timeouts), and `timeout` includes the upload.
  - `deployment/workers.md`: `--isolated`, and lowercase run ids.

### 5. Rejected

- Observers in place of `after_commit` or events: those already run after the commit; observers only tell the outcome.
- `cursor_paginate` for exports: refuses nullable and computed orders.
- `chunk_by_id` and `lazy_by_id` with string keys for exports: they order by the key, not by the list.
- Numbered pages as cursors: loses the jump to a page.
- A start time column on `imported_rows`: a host migration that the file paths make needless.
- A doctor check for uppercase ids: one version's problem, so a query on the upgrade page.
- Direct uploads to S3 (`temporary_upload_url_with_type`): the rules for type, size and dimensions must read the bytes.
- Redirecting exports to a signed URL: anyone who has the link can use it while it lives.
- The search crate for the panel's search: ours runs in the database, and 0.4 changes nothing there.
- `db::migrate()`: no caller.
- `first_or_fail` in generated finders: see 2.7.
- `with_where` for the trashed scope in `resource/relations.rs`: cosmetic.
- Factories, encryption, Redis, reordering: nothing in 0.4 changes what we do. Halogen has no nested sets.

### 6. Order

Raise `laravel-rust` to 0.4 together with lane A's first two tasks: between the bump and 1.2 and 1.3, a prune loses data.

| Lane | Tasks, in order | Files it owns |
|---|---|---|
| **A. ULIDs and prune** | 1.1, 1.2, 1.3 with the bump; 1.5; 1.4 with the upgrade page; the N+1s; `isolatable` | `console/prune.rs`, `import/**`, `discussions/`, `resource/capabilities.rs`; macros `import.rs`, `discussion.rs`, `activity_log.rs`, `oauth_store.rs`, `access_token.rs`; the prune method of `relation_manager.rs`; both demos' seeders; the HTTP case; `upgrade/0-4.md`, `workers.md` |
| **B. Transactions and files** | 2.1, then 2.2 | `model_database.rs`, `page/**`, `http/handlers/pages.rs`, `action/{page,record_less}.rs`, `StoredFiles` in `file_upload.rs`; macros `resource/{saving,mode}.rs`, `multi_factor_authentication.rs`; `reference/databases.md` |
| **C. Exports and links** | 2.3, 2.4, 2.6 | macros `resource/{list,export,relations,links}.rs`, the attach part of `relation_manager.rs`; `http/handlers/exports.rs` |
| **D. Storage, demo, docs** | the download URL (after B, as both touch `file_upload.rs`), 2.5, the distance filter, 2.7, part 4 | `contract/**`, `packages/**`, `file_urls`, `widgets/aggregate.rs`, Go's `widgets` and file URLs, demo and Shop `src/`, the remaining docs |

A and C both touch `halogen-macros/src/relation_manager.rs`, in different functions: land A first.

If time is short, A and B are what 0.4.0 needs. 2.3, the download URL and the distance filter can follow.

#### Breaks that a host meets

- Stored ULIDs need the migration of 1.4.
- `prune_imported_rows` takes ids, for hand-written `ResourceImports` and `ManagesRelation`.
- A save whose after-commit listener fails answers as saved.
- Averages of decimals round ties away from zero.

#### Roadmap: the Upstream table in this area

| Rows | State on 0.4 |
|---|---|
| U9 | Answered: `workflow::runs`, `workflow::retry` |
| U24 | Answered: `BEGIN IMMEDIATE`. Remove ours (2.1) |
| U48 | Answered, and already in 0.3.0: correct the row's text |
| U10, U23, U31, U60, U67 | Open upstream (#1235, #1233, #1223, #1225, #1224). Ours stays, as does one test thread on SQLite |
| U22, U32, U42, U44, U50, U62, U63, U65, U68 | Closed as not planned. Ours stays (D38) |
| U30, U43, U49, U53, U66 | Never asked upstream, unchanged in 0.4 |

Backlog: 1.2 closes "Pruning imports across a change of ULID case" (`:285`) and can close "One panel's prune" (`:316`). "Messages of one millisecond" (`:335`) stays: ULIDs of one millisecond still sort by their random part.

#### Not confirmed

- Everything marked "by reading", above all 1.4: no test ran.
- MySQL's isolation for `attach_missing`, and JSON `between` on MySQL and MariaDB.
- PostgreSQL databases whose collation isn't C: how case orders ids there decides whether 1.2 and the repeated pages happen. Missed equality (1.4) happens in any collation that tells case apart.
- Whether background work finishes before a test's assertions, which the observer of 2.2 needs.

## Rust: HTTP, auth, async, console, packages, testing

Read against `0.x` at `dc1a14e3` (2026-12-15 23:12 UTC). No `v0.4.0` tag exists yet, so recheck the diff from this commit when it is cut. Nothing here was compiled or run: every claim comes from reading code and docs.

Paths: `H/` is `rust/halogen/src/`. `F/` is `laravel-rust-framework/`. The database and model half is the other report's.

### Answers to the brief's questions

| | Question | Answer |
|---|---|---|
| a | Precognition | Keep ours, but it breaks on 0.4 and needs the fix in 1.1. `precognitive()` runs the extractors and answers `204` without the handler (`F/crates/http/src/routing/handler.rs:170-217`), and Halogen validates inside the handler's write path |
| b | Security events | Keep ours. Dispatch the framework's beside them where the panel bypasses the guard (3.1), and record remembered logins (3.2) |
| c | Login throttle | Keep ours. `attempt().throttle()` lacks five things a panel's user sees (2.5). Take its key folding |
| d | `one_of` | Must take `IntoRuleChoice` (1.4) |
| e | `context::on_finish` | It runs before the response is sent, not after (`F/docs/context.md` 140-180), so it makes no request faster. One use: coalesced broadcasts (3.3) |
| f | `has_listeners` | Rejected: it doesn't count `event::fake()` (`F/crates/events/src/event/mod.rs:421` and its doc) |
| g | Unique jobs | Not for exports, prunes or bulk chunks. Exports want a unique workflow (3.5), prune an isolated command (3.4) |
| h | `isolated` | `halogen:prune` alone (3.4) |
| i | Additional providers | Yes: plugins ship a `ServiceProvider` (2.2), and `app.builder` replaces our static (2.1) |
| j | Batch assertions, `with_value` | Neither replaces anything. Two Precognition helpers go (2.4) |
| k | Upstream table | Last section |

### 1. Must change

#### 1.1 Precognition answers 400 on every panel route
- Framework: every handler now answers `400 "This route does not support Precognition."` when `precognition: true` is present and the route isn't `.precognitive()`, or the method isn't POST, PUT or PATCH (`F/crates/http/src/routing/handler.rs:106-120`).
- Halogen: `H/http/precognition.rs:33-52` reads the header and passes the request on with it. The 19 routes that use it (`H/http/routes/mod.rs`, from line 121) all reach a handler, so live validation, wizard steps and modal steps stop working. It compiles, so only tests show it.
- `.precognitive()` can't fix it: it skips the handler, and the extension that would let a handler run is private (`Precognition` is `pub(crate)`, `F/crates/http/src/routing/precognition.rs:9`).
- Fix, about +5/-2 lines: take `mut request`, and after reading `only`, `request.headers_mut().remove("precognition")`. The state already travels in the hidden context `halogen.precognition`. Add `Vary: Precognition` to both arms, as the framework's middleware does.
- Order is safe: the three middlewares that read the header run outside this one (`H/http/middleware/read_session.rs:35`, `page_expired.rs:12`, `session_ended.rs:38`). Let them call `request.is_attempting_precognition()`.
- Host break: a host's middleware after ours that reads the header finds none, and `request.is_precognitive()` is false on panel routes. Give hosts `halogen::is_precognitive()` or say it in the docs of `is_session_read_only`.
- Tests: one request per kind of route (create, edit, page submit, action modal, bulk, relation manager, user menu) answers `204` or `422`, never `400`. A request to `form-state` without the header still works.

#### 1.2 `Ulid::from_parts` is gone
- Framework: `laravel::str::Ulid` is its own lowercase type, whose only method is `timestamp_ms()` (`F/crates/core/src/str/ulid_type.rs`, `F/docs/upgrade.md:24-38`).
- Halogen: `H/console/prune.rs:308`, its tests at 352 and 370, and `rust/examples/demo/database/seeders/mod.rs:35`.
- Fix: `laravel::str::Ulid::from(ulid::Ulid::from_parts(millis, 0))` with `ulid = "3"` as a dependency of `halogen` and of the demo. The upgrade guide names this conversion.

#### 1.3 Stored uppercase ULIDs stop matching on PostgreSQL and SQLite
- Framework: ids are bound in lowercase, and 0.3 stored them in uppercase. `find`, route binding and `where` miss the old rows (`F/docs/upgrade.md:38`). MySQL's default collations ignore case.
- Halogen's tables with `Ulid` keys, from `H/console/stubs/migration.*.rs.stub`: notifications, activity log, saved views, access tokens, the OAuth tables with `oauth_client_id`, discussion messages with `parent_id`, collaboration drafts.
- What a user sees without a migration: notifications that can't be marked read, saved views that don't open, access tokens that stop working, discussion replies without their thread.
- ULIDs stored as text also change case: the activity log's `batch`, and `imported_rows.import_id`.
- `halogen:prune` loses data silently. `prune_imported_rows` deletes `import_id < before`. An uppercase id sorts below every lowercase cutoff in PostgreSQL's `C` collation and in SQLite, so a recent import's receipts go at the first run. `workflow:retry` then writes its rows twice. Other PostgreSQL collations compare differently: not confirmed which way.
- Fix:
  - The upgrade guide gives one migration per table, with the foreign keys dropped and added back. A host that runs Halogen's tables only needs to copy it.
  - `halogen:doctor` reports a panel table that still holds an id where `id <> lower(id)`. About +60 lines, and it is the only way a host learns of it before its users do.
  - The prune refuses to run the import cutoff while such a row exists.
- Tests: a table seeded with an uppercase id on SQLite and PostgreSQL, the doctor's report, the migration, then the route binding.

#### 1.4 `one_of` and `not_one_of`
- Framework: both take `impl IntoIterator<Item = impl IntoRuleChoice>` (`F/crates/http/src/validation/rules.rs:392,400`), which `String`, `&str`, `Cow`, references and `laravel::Enum` variants satisfy (lines 45-83).
- Halogen: `H/form/rules/modifiers.rs:206-221` passes `impl Into<String>` through and no longer compiles.
- Fix: the same bound, `laravel::validation::IntoRuleChoice`. 2 lines. `H/form/rules/resource.rs:85,93` pass `String`s and stay.
- Host break: a type that was only `Into<String>` needs the trait. Gain: `one_of([Status::Draft, Status::Published])` without `.to_string()`.

#### 1.5 Password resets on a panel that logs in by another field
- Framework: `Passwords` finds the user with the new `UserProvider::find_by_email`, where 0.3 used `find_for_login`. Its default fails when `LOGIN_FIELD` isn't `email` (`F/crates/http/src/auth/mod.rs:379-394`, `F/src/auth/passwords.rs`).
- Halogen: the reset forms ask for `LOGIN_FIELD` and pass that value (`H/auth/pages.rs:166-172,201`, `H/http/handlers/password_resets.rs:77,114,134,140,165,184,192,220-228`).
- What happens on a username panel: the request reports an error and still says "sent", so no mail goes out, and the link's page answers `500`. Once the host implements `find_by_email`, it gets a username and finds nobody.
- Fix: both reset forms ask for `email` whatever the login field is, as Laravel's do. The field, the link's query, the error key and `RequestPasswordResetFields`/`ResetPasswordFields` follow. The page prop `login` becomes `email` in `contract/v1/pages.schema.json`, for both editions. About 30 lines changed, size S.
- Panels that log in by email see no change.
- Host break: a custom reset form's `fields.login` is `fields.email`. A host with a username login implements `find_by_email`.
- Tests: a panel with `#[auth(username)]` resets a password end to end. No test covers one today that I found.

#### 1.6 Behaviour to note in the upgrade guide
- Remember-me cookies from 0.3 are refused, so users sign in again (`F/docs/upgrade.md:50`).
- `TestRequest` has its own `precognitive()` (`F/src/testing/request.rs:207`), which shadows our trait's method. It compiles and sends the same headers (2.4).

#### 1.7 Check when the branch compiles
- `prohibited_if` and `prohibited_unless` (`H/form/field/macros.rs:230-259`) pass a serde value. An array is now compared as a whole unless it arrives as a list of rule values. Not confirmed that a JSON column is affected.
- Matching per method (#1000) may change which route answers a reserved segment with a wrong method. The tests in `H/http/routes/tests.rs` decide.

### 2. Replace ours with Laravel's

#### 2.1 `FILE_ROUTES` becomes `app.builder` (S, low risk)
- Ours: `H/panel/provider.rs:165-188`, a process-wide `Mutex<Vec<..>>` keyed by the address of the application's config, with weak tokens.
- Theirs: `app.builder::<T: Default>()` gives one `&mut T` per application, shared by every provider while they register (`F/src/foundation/registrar.rs`, `F/docs/packages.md`, #976).
- Change: `app.builder::<RoutedFiles>().0.insert(files.to_owned())` at lines 76 and 81. -28/+4 lines. This closes U55.
- Tests: two panels with one renderer, theme and module boot. Two applications in one process each register their files.

#### 2.2 Plugins ship a service provider (M, host break)
- Ours: `Plugin::config` and `Plugin::services` (`H/plugin.rs:73,83`), and `PluginInstalls` (`H/plugin.rs:722-770`), which runs them once per plugin ID and walks plugins that add plugins.
- Theirs: `ServiceProvider::providers(&self, &mut Providers)` adds providers. Each runs right after the one that added it in every phase, and is skipped when its type is registered already (`F/src/foundation/provider.rs`, `F/docs/packages.md`, #976).
- Design: `Plugin::providers(&self, providers: &mut Providers)`, empty by default, which the panel's provider forwards. A plugin crate writes the same `ServiceProvider` as any package: `config`, `register`, `boot`. Halogen's own shared half (views, discovery) moves into one provider that each panel adds.
- About -75/+25 lines in Halogen, plus `make:halogen-plugin`'s stubs, `rust/examples/demo/plugins/redirects/src/lib.rs:149,155` and `rust/examples/shop/docs/plugins/src/{publish,reference}.rs`.
- What theirs lacks: `providers` gets neither config nor env. A plugin that another plugin adds for a setting isn't known in that phase. So a plugin names the providers of every plugin it may add, and the boot problem at `H/plugin.rs:762-767` stays for one that doesn't.
- Host break: every plugin with `config` or `services` moves them. Name it in the upgrade guide.
- Go: decide whether the Go plugin takes the same shape (D62) before the Rust one lands.
- Tests: one plugin on two panels registers once. A plugin that adds a plugin gets its provider. A plugin's listener and migration work.

#### 2.3 User-facing error text comes from `errors::public_message` (S, low risk)
- The bug, in 0.3 too: the framework leaves an error's `.context(..)` out of responses, since it is for developers (`F/crates/core/src/error.rs:349`). Halogen shows `error.to_string()`, which prints the context first (`error.rs:629-640`). A hook that ends with `.context("reserving stock for order 42")?` on a `409` puts that text in the user's toast.
- Theirs: `laravel::errors::public_message(&error)` (`F/crates/core/src/errors/mod.rs:43`), new in #1102.
- Ours, all on client errors: `H/http/handlers/resources.rs:1362`, `action_runs.rs:115`, `page_action_runs.rs:48`, `relation_managers.rs:460`, `user_menu_actions.rs:47`, `H/action/bulk.rs:498`, `H/action/queued.rs:342-343`, `H/api/problem.rs:48`, `H/api/handlers/relationships.rs:75`, `H/mcp/tools/mod.rs:479-485`, `H/page/form.rs:91`, `H/import/mod.rs:890` (the failed rows' file).
- It panics outside an application context. All these run in a request or a job.
- Tests: a write hook that fails with `abort_with(409, "Sold out")` and context shows `Sold out` in the toast, the API's `detail`, the bulk result and the MCP error.
- `H/api/problem.rs` itself stays: hosts' `errors.respond` is for the application, and Halogen's has pointers, `record` and `ETag`.

#### 2.4 Precognition test helpers (S)
- Delete `MakesPrecognitiveRequests::precognitive` and `assert_precognition_valid` (`H/testing/precognition.rs:12,21-23,37,57-61`) for `TestRequest::precognitive()` and `TestResponse::assert_successful_precognition()` (`F/src/testing/response.rs:396`). About -18 lines.
- Keep `precognitive_only` and the two `invalid` assertions: the framework has neither, and ours take typed columns.
- Host break: `assert_precognition_valid` is renamed.

#### 2.5 One login key, folded as Laravel's (S)
- Ours folds case only, in three places that differ: `H/http/handlers/auth.rs:88`, `password_resets.rs:171`, `registrations.rs:65` (this one trims).
- Theirs: `trim().ascii().to_lowercase()` (`F/crates/http/src/auth/guard.rs`, the `throttle` key; #669, #1134).
- Why: on MySQL and MariaDB, whose default collations ignore accents, `ann@` and `Ánn@` find one user and fill two buckets. Each accent gives a guesser five more tries.
- Change: one helper for the three. +6/-3 lines.
- `auth.attempt().throttle()` itself doesn't fit. It lacks the address-wide bucket (`login_rate_limit`), the panel's translated message, the access rule and `P::authenticate` before the login, the stop for a second factor, and the timebox (`F/crates/http/src/auth/guard.rs:1040-1115`).
- Tests: the sixth try with an accented login is throttled.

#### 2.6 Password confirmation counts before it verifies (S, security)
- Ours: `H/http/handlers/password_confirmations.rs:143-147` checks the buckets, verifies, then hits at 173. Guesses sent together all pass the check. The session lock serialises them, but `without_session_lock()` removes it.
- Theirs: `rate_limit::attempt` before the check is what Laravel's docs say for a login (`F/docs/rate-limiting.md`, #1097).
- Change: `attempt` on the user's bucket, cleared on success as at line 188. The address bucket stays `check` and `hit`, since it counts failures only and the framework has no public refund. `H/http/handlers/social_logins.rs:52-82` may stay: its guess is an OAuth profile, not a secret.
- Tests: ten confirmations at once without the session lock, at most `CONFIRMATION_LIMIT` verified.

#### 2.7 Social login names its own callback (S)
- Ours: the host sets `GITHUB_REDIRECT_URI=/admin/auth/github/callback` (`docs/rust/users-and-access/social-login.md:32`). One variable per provider, so two panels can't both offer GitHub, and a missing one sends the user to `/auth/github/callback`, which no panel serves.
- Theirs: `social::provider(..).client(Credentials { client_id, client_secret, redirect })` on the redirect and on `.user()` (`F/src/auth/social/mod.rs`, `F/docs/social-login.md`, "Dynamic client credentials").
- Change: both handlers (`H/http/handlers/social_logins.rs:27,42`) take the configured client with `redirect` set to the panel's callback. +12/-2 lines.
- Then `Provider::github().client(credentials)` gives a panel its own OAuth client in a few more lines.
- Host break: `*_REDIRECT_URI` is no longer read for a panel. The URL registered at the provider stays the same.
- `url::to` keeps an absolute URL (`F/crates/core/src/http/url.rs:4-7`), so a panel on its own domain works.
- Tests: two panels with GitHub, each redirect and callback with its own `redirect_uri`.

### 3. Build better on it

#### 3.1 Laravel's auth events fire from the panel (S)
- The panel validates with `auth.validate`, so a host that listens to `laravel::auth::events` hears no failed, throttled or attempted login from the panel, and no sign-up. `LoggedIn`, `LoggedOut`, `PasswordReset` and `PasswordResetLinkSent` do fire, since the panel calls the guard and `Passwords`.
- The events are plain public structs that a package may build (`F/crates/http/src/auth/events.rs`), and the docs tell an application to dispatch `Registered` itself.
- Design: dispatch `AttemptingLogin`, `LoginFailed<U>` and `LoginThrottled` in `H/http/handlers/auth.rs`, `LoginFailed<U>` in `social_logins.rs`, `Registered<U>` in `registrations.rs`. About +30 lines.
- Why ours stay: theirs have no panel path, aren't serialisable for a queue, and cover about a dozen moments against our more than 20 (impersonation, second factors, confirmations, tokens). Two sets with one meaning each: the framework's tells of an account, ours of a panel.
- Tests: `event::fake()` sees both for a failed, a throttled and a successful login and for a sign-up.

#### 3.2 Remembered logins in the security trail (S)
- When a remember cookie restores a user, the guard fires `LoggedIn { remember: true }` (`F/crates/http/src/auth/guard.rs:868`). Halogen records nothing, so its activity log shows a session that never began.
- Design: the panel's provider listens to `LoggedIn<U>`, and when `remember` is true and the current panel is its own, dispatches Halogen's `LoggedIn` with a `remembered` field. The panel's login handler never takes this path, so nothing is recorded twice. The same for `OtherDevicesLoggedOut`.
- Tests: a request with a remember cookie and no session records one event. A login with "Remember me" records one, not two.

#### 3.3 One broadcast for many writes (M, contract change)
- Today each write queues one `RecordsChanged` (`H/broadcast.rs:245-292`). A bulk run or an import of 500 records queues 500 jobs and calls Reverb 500 times. Every open list that refreshes on its own reloads once per event, with no throttle (`data-table-live.tsx`, `if (auto) router.reload(..)`).
- Theirs: `context::on_finish_for(key, ..)` keeps one callback per key and runs it when a request, a job or a workflow step ends (`F/crates/core/src/context/finish.rs`). Reverb sends are split at 100 channels (`F/crates/events/src/broadcast/reverb.rs:32`).
- Design: `announce` collects keys in the context per panel, tenant, resource, actor and `deleted`, and the finish callback sends one event per 100 keys, on the resource's channel and those records' channels.
- Contract: `RecordsChanged.key` becomes `keys` in `contract/v1/broadcast.schema.json`, with `packages/react/src/components/table/data-table-live.tsx:36-41`, `packages/react/src/hooks/use-live-record.ts:46`, core's types and the Go edition.
- Risk: a finish callback is dropped when the request is cancelled, so a write whose browser left would tell nobody. Use it for queued runs, imports and reorders, and keep the direct event for a single write.
- `to_others()` still works there: it reads the socket from the context, and callbacks run in the same one (`F/docs/context.md`, "Finish callbacks").
- The `auto` reload needs a throttle whatever else is done.
- Tests: a queued run whose one job writes 250 rows sends three events. A cancelled request with one write still sends its event.

#### 3.4 `halogen:prune` runs once (S)
- Two runs that overlap delete each other's files and report failures that aren't (`H/console/prune.rs`, `prune_directory`).
- `#[command("halogen:prune", isolated)]` locks always. A second run says it is already running and exits 0 (`F/docs/console.md:209-240`).
- The lock ends after an hour unless the command is a struct with `isolation_lock_expires_at`, and it needs a shared cache store. Give it 6 hours and say both in the docs.
- The other commands (`down`, `up`, `doctor`, `install`, `openapi`, the generators) are safe to run twice.
- Tests: a held lock makes the command skip.

#### 3.5 Exports as a unique workflow (L)
- A double click on Export queues two exports. Only a throttle of 10 a minute stops it (`H/http/handlers/exports.rs`).
- `#[job(unique)]` (#1124) doesn't help: the lock ends with the plan job, batched chunks bypass it, and a skipped dispatch still returns a `JobId`, so the user would be told that an export began.
- Design: the export runs as a workflow with `.unique(user, resource, columns and query)`, as imports do. `Started::Existing` toasts "This export is already being prepared". It is then followed, cancelled and retried by the same widget as imports.
- Risk: it replaces the plan, chunk and finish jobs that hosts' tests name (`queued_export_plan`, `assert_export_queued`, `queued_export`). Break the test kit once, here.
- Do it only if exports are to be followed and retried as imports are. For the double click alone, a short cache lock in the handler is 5 lines.

#### 3.6 Retry a failed import from the panel (M, unblocks P66 T66.10)
- A failed import toasts "Import stopped" and keeps its files for `workflow:retry` (`H/import/mod.rs:724-731`), which only someone with a shell can run.
- `laravel::workflow::retry(run_id)` and `workflow::runs()` are public (#450, U9).
- Design: "Try again" on the failure's notification and in the queued runs' widget (`H/action/queued.rs`, `Source::Import`), with the checks that `cancel` already makes: the run's owner, panel and tenant. `T66.10`'s list reads `workflow::runs().workflow(..).status(..)`.
- `runs()` has `workflow`, `status`, `attribute` and `limit` (`F/crates/workflow/src/workflow.rs:295-340`), 50 by default, with no cursor. That is enough for the latest runs and not for a paged history.
- Needs 1.3 first, or the receipts of an old import may be gone.
- Tests: retry resumes after the last written row, another user gets `404`, two clicks resume once.

### 4. Use in the demo and the docs

- `rust/examples/demo/src/http/handlers/auth.rs:33-46`: the public site's login takes `auth.attempt(..).throttle(Limit::per_minute(5)).remember(..)`. About -10 lines.
- The demo listens to one framework event, `Registered<User>`, beside Halogen's, once 3.1 lands.
- Two panels with GitHub in Shop's social login page once 2.7 lands, without `*_REDIRECT_URI`.
- The Redirects plugin ships a `ServiceProvider` (2.2).
- Docs to write again whole: `upgrade/0-4.md` (it says "Keep Laravel for Rust 0.3"), `users-and-access/social-login.md`, `reference/commands.md`, `deployment/workers.md` (`on_one_runner`, `without_overlapping`, retry from the panel), `testing/forms.md` and `testing/reference.md` (Precognition), the plugin pages, `reference/events.md` (both sets of events), `reference/configuration.md:33`.
- Skills: `.agents/skills/writing-halogen-rust-packages` is "verified against laravel-rust 0.3.x" and describes the plugin hooks. The vendored framework skills are copied again from the 0.4 skeleton when it exists.

### 5. Rejected

- `.precognitive()` with validation moved into an extractor: possible, but the form validates inside the write's transaction, after its lock and hooks, and 30 call sites branch on it. No user sees a gain.
- `auth.attempt().throttle()` for the panel: see 2.5.
- Dropping the login's turn lock (`halogen.login.turn:{ip}`): without a public refund, a burst sprays past the address bucket.
- `event::has_listeners` before building an event: hosts' `assert_write_event` and `assert_dispatched` would fail, and security events are logged too.
- `#[job(unique)]` on bulk, import or export chunks: batches bypass it.
- `View::with_value` in the root view: it passes strings and reads props that are JSON already, and test assertions don't see such values.
- `assert_batched_job` for our export and bulk helpers: a test needs the jobs and their callback, not a count.
- The framework's `RequireVerifiedEmail` and `auth::has_verified_email`: ours redirects to the panel's prompt and answers JSON in the panel's language, and a type bound already gives the check.
- `errors.respond` with `with_body` for the API's problems: see 2.3.
- `Authenticate::via::<G>().or_session()` for the API: nothing in the roadmap asks for calls with a session cookie.
- `isolatable` on other commands: none is unsafe to run twice.

### 6. Order

Lane A goes first and alone to a green build. B, C and D then run together. A carries on with its second half.

| Lane | Tasks | Owns |
|---|---|---|
| A. Bump | 1.1, 1.2, 1.4, 1.3 with the doctor and prune guards, 1.6, 1.7, 2.4. Then 2.3, the upgrade guide and the skills | `rust/Cargo.*`, `H/http/precognition.rs`, `H/http/middleware/`, `H/form/rules/`, `H/console/`, `H/testing/precognition.rs`, `H/api/`, `H/mcp/`, `H/http/handlers/{resources,action_runs,page_action_runs,relation_managers,user_menu_actions}.rs`, `docs/rust/upgrade/`, `.agents/skills/` |
| B. Auth | 1.5, 2.6, 2.5, 2.7, 3.1, 3.2 | `H/http/handlers/{auth,social_logins,registrations,password_resets,password_confirmations}.rs`, `H/auth/`, `H/events.rs`, `H/panel/auth.rs`, `contract/v1/pages.schema.json`, the reset page in `packages/react`, the demo's login, `docs/rust/users-and-access/` |
| C. Packages | 2.1, 2.2 | `H/panel/provider.rs`, `H/plugin.rs`, `H/console/make_plugin.rs` and its stubs (after A's console work), the Redirects plugin, Shop's plugin samples, the plugin pages |
| D. Async | 3.4, 3.3, 3.6, then 3.5 if wanted | `H/broadcast.rs`, `H/import/`, `H/export/`, `H/action/`, `H/testing/{batches,queue}.rs`, `contract/v1/broadcast.schema.json`, the two live hooks in `packages/react`, `docs/rust/deployment/` |

Shared edges: 2.3's lines in `H/action/` and `H/import/` go to lane D, and 3.4's attribute in `H/console/prune.rs` waits for A's fix of the same file.

### Upstream table (laravel-rust), this area

| Row | State on `0.x` at `dc1a14e3` |
|---|---|
| U8 Precognition | Landed. Halogen keeps its own (D29) and must remove the header (1.1) |
| U9 workflow runs and retry | Landed: `workflow::runs`, `workflow::retry`. T66.10 can start; no cursor on `runs()` |
| U25 auth events | Landed (#411). Use 3.1 and 3.2 |
| U28, U29, U35 | Answered: the debug page's nonce, the database's relations, and `via().or().or_session().optional()` |
| U55 what is registered | Answered by `app.builder` and by providers that register once (2.1, 2.2). The row can close |
| U7 translations | Open: #309 |
| U10 failed jobs | Open: our #1235 |
| U14 verification link | Open: #1227 |
| U20 `Passwords` outside a request | Open: #1237. Still only `FromRequestParts` (`F/src/auth/passwords.rs:110`) |
| U58 context in test runners | Unchanged: no new method on `TestJob` or `TestCallback` |
| U60 `seed_once` and `APP_KEY` | Open: #1225 |
| U67 deadlock on a database lock | Open: #1224. `F/src/cache/database.rs` is unchanged |
| U11, U15, U26, U27, U46, U47, U51, U52, U54, U56, U57, U59, U61, U62, U64, U69, U70 | Unchanged. Halogen's own code stays |
| U18, U19, U44 | Ours: #1238, #1226 and #1236 are closed |
| U33 MCP servers | The row is out of date: #1142, "Add MCP servers", is open since 2026-12-13 and replaces #321. Not on `0.x` |
| New to watch | #1214, `RequirePassword` and `Auth::confirm_password`, open. It overlaps our password confirmation; compare it when it merges |

## Go: the data side

Read against `laravel-go-framework` at `63fbdeeb` (`0.x`, 81 commits after `v0.3.0`) and Halogen's `main` at `485c130db`.
Nothing was built or run. `FW` is the framework's clone. Halogen's paths are from the repository's root.

A script compared every exported function of `model`, `db`, `storage`, `cache`, `search`, `factory`, `pagination`, `numeric`, `date`, `crypt`, `str`, `number`, `event`, `queue` and `config` in both versions. The breaking ones in this area are the relationship API and the factories' argument order. Everything else is an addition.

### 1. Must change

#### 1.1 `model.Attach` and `model.Detach` with a name and a key

`Attach` and `Detach` take related models. A name with keys goes to `AttachTo` and `DetachFrom` (`FW/model/attach.go:27,35,108`, `FW/docs/upgrade.md`, "Attaching and detaching models").

**Find these by grep, not by the compiler.** The upgrade guide says that a call with string arguments still compiles and panics before it writes. Halogen passes `(name string, key any)`. Whether Go infers a type for that is not confirmed.

| Place | Fix |
|---|---|
| `go/relation_manager.go:668` | `model.AttachTo(ctx, owner, name, key)` |
| `go/relation_manager.go:672` | `model.DetachFrom(ctx, owner, name, key)` |
| `go/resource_tenant.go:212` | `model.AttachTo(ctx, record, r.ownedBy.relation.Name, current.Key)`, and see 2.3 |
| `go/console/stubs/page.tenant_registration.go.stub:56` | `model.AttachTo(ctx, &tenant, "users", user.ID)`. With an integer key the generated page doesn't compile; with a ULID key it panics |
| `go/console/extending_test.go:258` | the stub's expected text |
| `go/examples/demo/database/seeders/publications.go:54`, `seeders/newsroom.go:235,374` | `AttachTo` |
| `go/examples/demo/admin/accounts.go:151`, `admin/publications.go:60` | `AttachTo` |
| `go/examples/demo/tests/tests.go:122`, `tests/posts/form_test.go:321`, `tests/posts/saved_views_test.go:73`, `tests/posts/view_test.go:236`, `tests/panel/account_test.go:38`, `tests/tenancy/pivot_test.go:58` | `AttachTo` |
| `go/examples/demo/tests/audience/queued_test.go:133` | `DetachFrom` |
| `go/examples/shop/tests/samples/tenancy_set_up_test.go:66`, `docs/tenancy/tenant-pages/admin/register_store.go:59` | `AttachTo` |

Where the sample holds the model, `model.Attach(ctx, &store, user)` is the shorter form to show.

#### 1.2 Relationship filters

`WhereHas`, `OrWhereHas`, `WhereDoesntHave`, `OrWhereDoesntHave`, `WhereHasCount`, `WithQuery`, `WithCountQuery`, `LoadQuery` and `LoadManyQuery` are gone (`HasWhere` at `FW/model/relation.go:783`, `DoesntHaveWhere` at `:811`, `WithCountWhere` at `FW/model/aggregate.go:48`).

- `go/examples/demo/admin/posts.go:445` to `HasWhere`, `:448` to `DoesntHaveWhere`.
- `go/examples/demo/bench/seed_test.go:93` to `HasWhere`.
- `go/related_aggregates.go:15` is a comment that names `WithCountQuery`: `WithCountWhere`.
- The library calls none of the others.

#### 1.3 The relationship's name moves last

`CreateRelated`, `Associate`, `Relate`, `WhereBelongsTo`, and the factories' `For`, `Has`, `HasOne`, `HasWith` (`FW/docs/upgrade.md:40-47`).

- `go/examples/shop/database/factories/order_item.go:13`: `.For(Order).For(Product)`.
- `go/examples/shop/database/factories/order.go:23`, `product.go:28`: the same form.
- `go/examples/shop/docs/testing/tables/tests/products_test.go:20`: `factories.Product.For(shelf)`.
- `go/examples/shop/docs/tables/ternary-filter/tests/customers_test.go:39`: `model.CreateRelated(ctx, &buyer, &order)`.

The short forms need one matching relationship. Keep the name where a model has two to the same type.

#### 1.4 The minimum version and its checks

- `go/go.mod`, `go/examples/shop/go.mod`, `go/examples/demo/go.mod`, `go/examples/demo/plugins/redirects/go.mod`: `go.laravel.com` to the 0.4 release. The renames can't compile on both versions, so this is one commit with 1.1 to 1.3.
- `docs/go/getting-started/compatibility.md:17` names v0.3.0.
- `.github/workflows/full.yml:227`: `go-framework` has `continue-on-error` for `0.x`. The backlog (`roadmap/README.md:333`) says to make it blocking again with this change.
- `go/.agents/skills/testing-laravel-go-apps/SKILL.md:97` shows `For("user", user)`. Vendor the skills again from the skeleton.
- Remove the backlog row `roadmap/README.md:333`, and the Go half of `:336`.

#### 1.5 ULIDs are lowercase: what it changes

`str.ULID`, the faker and `db:",ulid"` keys give lowercase (`FW/str/random.go:83-103`). The commit is after `v0.3.0`, though `upgrade.md` lists it under v0.3.0.

- **Nothing breaks in the library.** `Panel.expired` (`go/exports.go:389`) and the import prune (`go/queued_import.go:113-146`) parse the id with oklog's `ulid`, which reads both cases, and compare times. The prune bug that the backlog records at `:285` is Rust's alone.
- **Order by id holds over a mixed table until about 2039.** An id of today starts `01M` or `01m`. Where uppercase sorts first (SQLite, PostgreSQL's `C`), every old id sorts before every new one. Where case is ignored, the rest of the timestamp decides. This covers `go/discussions/discussions.go` (pages, latest, unread) and `go/activitylog` (order and the keyset).
- **Hosts must not run upstream's `UPDATE ... SET id = lower(id)` on Halogen's tables.** A reply's `parent_id`, the seen marker that the browser keeps, `imported_rows.import_id` and the export file names in stored notifications hold the id as text. The 0.4 upgrade guide must say it.
- `go/examples/demo/database/seeders/seeders.go`: the `crockford` constant (used by `ulidAt`) to lowercase, with the Rust seed in the same change. Seeded messages then match what the store writes.
- Corpus files and HTTP cases with uppercase ids stay. The corpus is frozen, and `rule.ULID` takes both cases (`FW/validation/rule/format.go:46`).

#### 1.6 What a host must change

These go in Halogen's upgrade guide, with a link to Laravel's.

- The renames, in `QueryFunc` scopes, filters, seeds and factories.
- A tenant registration page that `make:halogen-page` generated: `model.Attach` to `model.AttachTo`.
- Don't lowercase the ids of Halogen's tables.

None of Halogen's own public names change for this.

### 2. Replace ours with Laravel's

#### 2.1 Files of a write that an outer transaction rolls back: `db.ObserveTransaction` with `laravel.OnFinish`

**Size S. About 12 lines added, the comment goes. Most valuable change in this part.**

Ours: `Stored.Settle` (`go/internal/upload/upload.go:259-280`) deletes the copies when the write returns an error. Its comment says: "A commit that never comes leaves the copies where they are, since nothing tells of a rollback." Copies leak when:

- `COMMIT` itself fails.
- the write succeeds inside a transaction that fails later: an import row whose receipt insert fails (`go/imports.go:410`), an atomic bulk run whose later record fails, a host's own transaction around a save.

Theirs: `db.ObserveTransaction(ctx)` returns an observer of the current transaction or savepoint (`FW/db/tx.go:515-681`). `Outcome()` gives committed, rolled back or unknown. `laravel.OnFinish` (`FW/finish.go:35`) runs work when the request, job or command ends, outside the transaction, also after a panic. Both are new in 0.4.

Change, in `Settle`, before `db.AfterCommit`:

```go
if observer, ok := db.ObserveTransaction(ctx); ok && len(s.stored) > 0 {
	laravel.OnFinish(ctx, func(ctx context.Context) error {
		if outcome, _ := observer.Outcome(); outcome == db.TransactionRolledBack {
			DeleteAll(ctx, s.stored)
		}
		return nil
	})
}
```

- It also covers the `held` case: a failure where the database might hold the file is kept today, and the observer knows the answer.
- `TransactionUnknown` keeps the files, which is the safe side.
- `AfterCommit` stays for the work after a commit. An observer doesn't replace it.
- `Hold`, `InWriteTransaction` and `rollsBack` stay. Without a transaction there is nothing to observe.
- No goroutine per save. The docs' other form, `observer.Wait` in `laravel.Background`, costs one.

**Risk:** `OnFinish` panics on a context that no request, job, command or test client opened (`FW/finish.go:32-34`). Jobs have one (`FW/queue/worker.go:365,441`), and so do test clients (`FW/laraveltest/laraveltest.go:164`). The request that Halogen builds inside a job keeps the job's, because `builtRequest` (`go/transfers.go:371`) puts the original context back. A host that saves through Halogen from a bare `app.Context()` would panic, so check the seeds and the commands.

**Tests must show:** an outer transaction that fails after the save deletes the copy; an import row whose receipt fails leaves no file; a commit keeps the copy and deletes the replaced file; a rolled-back savepoint inside a committed transaction deletes its own copy only. `RefreshDatabase` hides its isolation transaction from the observer, so these open their own.

This answers LG16. Rust deletes on rollback already (the row says so), so the editions meet.

#### 2.2 Attach races: `db.IsUniqueViolation`, not `AttachMissingTo`

**Size S. About 8 lines added, none removed.**

Ours: the Attach action locks the related row and filters out the records that the owner has (`linkBase` and `lockLinkable`, `go/relation_manager.go:816,831`), then attaches (`:855`). Two users who attach one record at once both pass on PostgreSQL's READ COMMITTED: the second waits for the row's lock, but its subquery keeps the snapshot from before the wait. With a unique index the second gets a 500. Without one the table holds two rows.

- `AttachMissingTo` looks like the answer and isn't. It plucks every join row of the owner before it compares (`relink`, `FW/model/attach.go`), so attaching one record to an owner with 50,000 links reads 50,000 keys.
- Do: in `managed.link` (`go/relation_pages.go:806`), answer `db.IsUniqueViolation(err)` (`FW/db/db.go:927`, in v0.3.0 too) with the 422 that a linked record gets today, "The selected record is invalid."
- Say in the docs' relation manager page that the join table needs a unique index on its two keys. Upstream's docs say the same of lookup columns (`FW/docs/models.md:931`). Both examples have one.

**Risk:** on PostgreSQL a failed insert aborts the transaction, so nothing may query after it. The answer must leave the transaction as an error.

**Tests must show:** an insert that loses to another connection's link answers 422 with the field's error on the four engines.

#### 2.3 `attachTenant` on a replaced create: `AttachMissingTo`

**Size S. 1 line changes, 3 added.**

Ours: `attachTenant` (`go/resource_tenant.go:206-213`) always attaches. A `CreateRecordFunc` that returns a record which the tenant has already, or that links it itself, gets a second join row or a unique error.

- Use `model.AttachMissingTo` when `r.createRecord != nil`, and `AttachTo` otherwise. The join rows read are those of one record's tenants, which are few.
- Leave the same check for relation managers (`go/writes.go:124-141`) as it is. There the owner can have many links, and `Exists` reads one.

**Tests must show:** a replaced create that links its tenant leaves one join row.

#### 2.4 Activity log pages: `Query.ChunkByIDDesc`

**Size S. About 7 lines go.**

`records` (`go/activitylog/page.go:184-262`) writes its own keyset loop: `Limit(100).Get`, `len(chunk) < 100`, `WhereLt("id", last)`. `ChunkByIDDesc[T](ctx, size, key)` does this (`FW/db/read.go:1018-1073`), and the docs name ULIDs as keys (`FW/docs/queries.md:163,192`). It was in v0.3.0; we missed it. It clears the query's order, so the `OrderByDesc("id")` at `:121` can go unless the pages' count needs it.

**Risk:** none found. **Tests:** the present ones, plus a page that ends exactly on a chunk's last row.

#### 2.5 One storage call per waiting upload: `Disk.Stat`

**Size S. 4 lines go.**

`PendingBytes` (`go/internal/files/files.go:359-382`) calls `LastModified` and then `Size` for each waiting file. On S3 that is two requests per file while the user's quota lock is held (`go/internal/upload/upload.go:184`). `Disk.Stat` returns both (`FW/storage/storage.go:338`, in v0.3.0 too).

#### 2.6 View page relations: `model.LoadMissing`

**Size S. 1 line changes.**

`go/page_view.go:290` loads the relations that the infolist shows. `find` has loaded the form's relations already (`loadLinks`, `go/resource.go:1495-1508`), and so may have the resource's `QueryFunc`. `model.LoadMissing` (`FW/model/load.go:146`) skips those, so the page runs one query less for each. With an embedded `model.Model` it also remembers a relation that loaded empty.

**Risk:** a constrained `WithWhere` in the host's query is kept instead of replaced by the full relation. That is what the host asked for, but it changes what a View page shows. Name it in the changelog.

**Tests must show:** the query count of The Forge's post page, and that a policy still hides a related record which was loaded before.

### 3. Build better on it

#### 3.1 Downloads that download, with the right name: `storage.DownloadAs`

**Size M, both editions, with a contract change.** New in 0.4 (#668, `FW/storage/storage.go:509-567`). Rust has the same (`laravel-rust-framework/docs/filesystem.md:350`).

`FileUpload.Downloadable()` draws `<a href={item.url} download={item.label}>` on the preview's URL (`packages/react/src/components/fields/file-items.tsx:24-34`). By MDN's page of the `a` element:

- `download` works for same-origin URLs only. On an S3 disk the button opens the file instead of saving it.
- A `filename` in `Content-Disposition` beats the attribute's name. Local disks answer `inline; filename=<stored name>` (`FW/web/disk.go:24,42`), so the user gets the random stored name, and `StoreFileNamesIn` has no effect on the download.

Both are read from code and MDN, not seen in a browser.

Design:

- The contract gets `downloadUrls` beside `fileUrls`: the same shape, only for fields that are `downloadable`.
- `upload.FileURLs` signs it with `TemporaryURL(ctx, path, 30*time.Minute, storage.DownloadAs(name))`, where `name` comes from the `StoreFileNamesIn` column, or else the path's base.
- The same view check as for previews. A signed URL works on a public disk too.
- `file-items.tsx` uses it for the download button. The Open button keeps `item.url`.

Tests: an HTTP case that follows the URL and reads `Content-Disposition`, and the presence cases of the new field.

#### 3.2 Export downloads from a bucket

**Size S to M, after 3.1. Optional.**

`downloadExport` (`go/exports.go:337-366`) streams the file through the app. On an S3 disk it could answer, after the same authorization and expiry checks, with a redirect to a one-minute `TemporaryURL` with `DownloadAs(name)` and `ContentType(...)`. The app stops holding a connection for the whole file.

Against it: the link works for anyone for a minute, and both editions must do it. Do it only if large exports on S3 are a case we care about in 0.4.

#### 3.3 The generic core (T74.20): what 0.4 gives, and a design

**0.4 adds nothing for this.** `With`, a host's scopes, `model.Create`, `Update`, `Delete`, `Sync`, `Load`, `AttachTo`, `DetachFrom` and `Refresh` still need the static type. The entry points that don't were all in v0.3.0: `Builder.Select()` returning `*db.Query`, `Query.GetInto`, `FindInto` and `FirstInto`, `model.FindAll` by `reflect.Type`, `model.KeyField`, `model.RouteKey`, `db.Fields`.

Lines in functions of `go/`, without tests and examples:

| Kind | Lines |
|---|---|
| methods of `Panel[U]` | 7,576 |
| methods of `Resource[M, U]` | 6,364 |
| methods of `resourcePages[U]` | 4,330 |
| other generic code | 4,727 |
| plain | about 33,000 of 66,930 in all |

Largest files: `action_runs.go` 1,268, `resource.go` 1,094, `pages.go` 890, `writes.go` 790, `relation_pages.go` 668, `exports.go` 592.

Design, with no upstream ask:

- One `modelOps` value per resource, built in `NewResource[M, U]`: about ten closures (scoped query, read a page, read by keys, new record, create, update, delete, sync, load, attach and detach). They are the only code that knows `M`.
- One `rows` interface over `*model.Builder[M]` for the 25 or so builder methods that the list uses, each a one-line method.
- Counts, keys, tab badges, summaries, search and order run on `*db.Query`. `match`, `orderTerm` and `fullTextMatches` in `go/internal/bind` are plain already.
- The page's last read stays on `Builder[M]`, because `Select()` drops a host's eager loads. `Ranked` (`go/internal/bind/listing.go:147`) shows the way: keys first, then `WhereIn(key, keys).InOrderOf(...)`.
- On the way, `fullTextSearch` (`go/internal/bind/list.go:359-379`) repeats `match.where` (`:456-466`): one goes.

Reflection that stays: `go/internal/bind/relation.go` (252 lines) parses `model:"..."` tags, because the framework exports no relationship metadata. `go/related_aggregates.go` builds its row type by reflection, because a constrained aggregate needs a static type and a tagged field on the host's model (LG10).

#### 3.4 `model.Model`: an unloaded relation and an empty one

**Halogen needs nothing from it, and must not require it.**

- It is a struct that a model embeds by value, with `RelationLoaded(name)` (`FW/docs/model-relationships.md:869-`). A model without it works as before.
- Halogen loads what it shows and treats an absent and a null relation alike (`go/internal/bind/listing.go`, `Table.Row`).
- `db.Fields`, `bind.Probe`, `BelongsToKeys` and the generators' `readFields` (`go/console/generate.go:254`) skip the embedded struct, so hosts can add it today.
- One difference to know: the framework's JSON writes `null` for a relation that loaded empty, where `wireRecord` (`go/wire.go:19`) leaves it out. It shows only with `WithoutProjection`, where a list's row and the record's page then differ. The contract allows both.

Gain for hosts: `LoadMissing` stops asking again for empty relations (2.6), and `RelationLoaded` in their own closures. So: the examples, the docs and the skeleton's standard, not a rule.

#### 3.5 The roadmap's Upstream rows in this area

| Row | State on 0.4 |
|---|---|
| LG8 nulls order | open, stays Halogen's own |
| LG9 escaped search | half answered: `WhereContains` and `WhereContainsIf` (`FW/db/query.go:871,885`). No starts-with or ends-with. SQLite still folds ASCII only |
| LG10 aggregates without a count field | unchanged. `WithCountWhere` is the old `WithCountQuery` |
| LG11 failed jobs and batches | changed: workflows can be listed and retried (`workflow.Runs`, `workflow.Retry`, `FW/workflow/start.go:401,492`). Batches still can't |
| LG14 `str.Slug` and apostrophes | unchanged |
| LG16 after rollback | **answered** by #721 and `OnFinish` (2.1). Close it |
| LG20 `SeedOnce` without the test's fakes | open (`FW/laraveltest/database.go:754-767`) |
| Backlog `:335`, messages of one millisecond | open. `str.ULID` still sorts them in random order, and says so |

### 4. Use in the demo and the docs

- **Embed `model.Model` first in every model.** The Forge: `User`, `Publication`, `Category`, `Tag`, `Post`, `Comment`, `Venue`, `Meetup`, `AgendaItem`, `Subscriber`, `Issue`, `Setting`, `SavedView`, and the Redirects plugin's `Redirect`. Shop: `User`, `Store`, `Category`, `Product`, `Tag`, `Setting`, `Customer`, `Order`, `OrderItem`, and the models in `go/examples/shop/docs` (tutorial, quickstart, tenancy, relation managers, doctor). Not the value structs: `Edition`, `Location`, `Speaker`, `Address`, the blocks, `IssueSection`.
- **Let names be inferred** where one relationship matches: Shop's factories, `model.Attach(ctx, &store, user)` in `tenant-pages`, `model.CreateRelated(ctx, &buyer, &order)`.
- **`Latest()` without a column:** `go/examples/demo/database/seeders/events.go:266`, `go/examples/demo/admin/staff.go:153`.
- **`HasWhere` and `DoesntHaveWhere`** in The Forge's comments filter (1.2), which the filters' docs point to.
- **Docs:** the upgrade guide (1.6); the relation manager page's unique index (2.2); the models in the tutorial and the quickstart with the embed; `concepts/writes.md:39`, which can say that the files of a rolled-back write go too. These pages are rewritten whole, by the repository's rule.
- **Skill:** `.agents/skills/writing-halogen-go-packages/SKILL.md:112` describes `Settle`. It changes with 2.1.

### 5. Rejected

- `AttachMissingTo` in relation managers: reads all of the owner's links to add one.
- `WhereContains` for Halogen's search: no accent folding, no exact mode, no cast of non-text columns on PostgreSQL, no use of the trigram expression, ASCII case only on SQLite. `go/internal/dialect` stays.
- `WhereContains` in the demo's `stores/media.go:254`: it ignores case, so the `strings.Contains` after it stays anyway.
- `WhereEqIf`, `WhereContainsIf`, `WithoutLimit`, `WithRequired`, `WithRequiredWhere`, `LoadWhere`, `LoadManyWhere`: no hand-written code of ours does what they do.
- `WithCountWhere` for aggregates that leave out trashed records: needs the related type and a field on the host's model, and counts only.
- `cache.Pull` for `claimOnce` (`go/action_runs.go`): it is a get and then a forget (`FW/cache/cache.go:210-217`), not atomic. `cache.Add` stays.
- Observers in place of `AfterCommit`: they tell an outcome, they don't run work.
- Requiring `model.Model` of a host's models: nothing in Halogen needs it.
- Lowercasing stored ids in a migration of ours: breaks references held as text, and gains nothing.
- Direct uploads to the bucket with a signed content type: the server must validate a file before it gives a token.
- Dropping `oklog/ulid`: the framework has no reader of a ULID's time.
- An upstream ask for relationship metadata: the tag parser works, and it is a feature.

### 6. Order

The renames go first and alone, since nothing compiles without them. The other three can then run beside each other.

**Lane 1, the upgrade (S to M).** 1.1 to 1.5, then 2.3.
Owns: the four `go.mod` and `go.sum`; `go/resource_tenant.go`; `go/relation_manager.go`; `go/console/stubs/page.tenant_registration.go.stub`, `go/console/extending_test.go`; the call sites in `go/examples/**`; the seed's ULIDs in both editions; `.github/workflows/full.yml`; `go/.agents/skills`; the roadmap's rows.

**Lane 2, files (M).** 2.1, 2.5, 3.1, and 3.2 if wanted.
Owns: `go/internal/upload`, `go/internal/files`, `go/upload*.go`, `go/exports.go`; `contract/v1` with its copies and generated types; `packages/react/src/components/fields/file-items.tsx`; Rust's `file_upload.rs` for 3.1.
First step: a test that saves a file in a queued import inside a transaction that fails.

**Lane 3, reads and links (S).** 2.2, 2.4, 2.6, and the comment in `go/related_aggregates.go`.
Owns: `go/relation_pages.go`, `go/activitylog/page.go`, `go/page_view.go`, `go/related_aggregates.go`.
T74.20 starts after this lane, since it moves the same files. Pilot with `resourcePages`, as the phase's notes say.

**Lane 4, examples and docs (M).** Section 4 and 1.6.
Owns: the models of both examples and of `go/examples/shop/docs`, `docs/go/**`, `docs/shared/changelog.md`.
Starts after lane 1, since both touch Shop's samples.

### Not confirmed

- Whether `model.Attach(ctx, owner, name, key)` with a `string` and an `any` compiles on 0.4. Change it by grep either way.
- `laravel.OnFinish` inside a queued job (2.1), read from both sides of the code, not run.
- The attach race (2.2), from the code and the isolation levels, not run.
- The two download faults (3.1), from the code and MDN, not seen in a browser or against a bucket.
- The order of mixed-case ULIDs, reasoned from collation rules, not run on the four engines.

## Go: everything but the database

Read: Halogen `main` at `485c130db` (the Go module is `go/`, pinned to `go.laravel.com v0.3.0`), and the framework's `0.x` at `63fbdeeb` (`F/` below, 81 commits after `v0.3.0`). Nothing was built or run. Everything marked "not confirmed" needs a test.

- `F/` is `laravel-go-framework/`.
- Paths without a prefix in "places" lists are under `go/`.

Short answers to the questions asked:

| Question | Answer |
|---|---|
| `r.OnFinish`, `r.ValidateInInto` | Halogen calls neither, in the module, the examples, the stubs or the docs |
| Custom user providers without `FindByEmail` | None in the module, the Forge or Shop. A host that has one no longer compiles. Password reset is affected another way: 1.3 |
| `r.JSON` runs the input middleware | Two places store what they bind: 1.4. No code change |
| Precognition | Every live validation, wizard step and modal validation answers 400 on 0.4 until its route is marked: 1.1. `Precognitive()` replaces the protocol half, not Halogen's field filter, throttle, `Halogen-Form-State` or wizard stop |
| `auth.AttemptThrottled` for the panel's login | No, 5. Its key normalisation is worth taking: 2.5 |
| Security events against the authentication events | Keep Halogen's. Dispatch the framework's beside them where a panel bypasses `auth.Attempt`: 3.2 |
| Unique jobs for exports and prunes | No for both, 5. Isolation for `halogen:prune` yes: 2.4 |
| `Registrar.Packages` | Yes: the panel brings its renderer and stores: 2.1 |
| `AssertPropCount`, `client.Find`, `Refresh`, `GetRoute` | `client.Find` yes (68 calls), `AssertPropCount` and `GetRoute` have almost no use: 2.7 |

### 1. Must change

#### 1.1 Precognition: every live validation answers 400

`F/routing/table.go:243-251`: a request with `Precognition: true` on a route that isn't `.Precognitive()`, or with a method other than POST, PUT or PATCH, gets `400 This route does not support Precognition.` after the route's middleware ran and before the handler. Halogen marks no route, since 0.3 had nothing to mark with.

Who sends it: `packages/core/src/form-session.ts:514-571` through laravel-precognition, to the save and run URLs. So field validation on blur, each wizard step and each modal's validation stop working.

Routes to mark (all use `web.MiddlewareFunc(handlePrecognitiveRequests)` today):

- `routes.go:140-189`, `routes.go:237`
- `record_page.go:404`, `schema_page.go:363`, `schema_page_parts.go:132`, `custom_page.go:408`, `dashboard.go:332`
- `tenancy_menu.go:208`, `user_menu_actions.go:90`, `plugin_mfa.go:137`

**Marking alone is wrong, and silently so.** On a marked route `r.ValidateInto` returns `errPrecognitionPassed` when the form's own rules pass (`F/web/validate.go:808-824`). Halogen validates more after that call:

- `writes.go:565` hands the result to `validate.Items`, which returns any error that isn't an `InputError` at once (`internal/validate/items.go:50-60`). So the rules of repeater items, `checkDependentOptions` and `checkSearchResults` (`writes.go:573-578`) and the step hook never run.
- The client gets 204 for an invalid repeater item, and no `Halogen-Form-State`.
- `check()` in `internal/validate/validate.go:163-190` has the same problem for a modal without a member, and not for one with a member, which uses `validation.Validator{}`.

**The framework's field filter can't replace Halogen's.** It matches an exact path, or one `*` per segment (`F/web/precognition.go:54-160`), never what is under a name. Halogen's wizard asks for `tags` and `speakers` and means `tags.0` and `speakers.1.name` (`precognition.go:34-47`). The contract says so (`contract/v1/errors.schema.json:20`), and so do the HTTP cases `conformance/http/precognition/validate-item-only.json` and `validate-only.json`.

Fix:

1. Mark the routes above `.Precognitive()`.
2. `handlePrecognitiveRequests` becomes a middleware that throttles, reads `Precognition-Validate-Only` into Halogen's `precognition` value and deletes that header, so that the framework doesn't filter a second time by narrower rules.
3. Add one helper, `passed(err) bool`: `err != nil && web.Fail(err).Cause() == nil`. The signal is unexported, and `Fail` answers it with a `NoContent` whose `Cause` is nil (`F/web/error.go:77-83`), while any real error is the `Cause`. Treat a passed error as nil in two places: `writes.go:565` and `internal/validate/validate.go:165`.
4. Keep Halogen's own 204 with `Precognition-Success` and `Halogen-Form-State`: a modal without fields never calls `ValidateInto`, so it has no signal to return.
5. Drop what the framework does: `Precognition: true` on the response (`precognition.go:72`), and the header reads in `stack.go:167` and `internal/panelsession/panelsession.go:41,208-209`, which become `r.IsAttemptingPrecognition()`. Use that one rather than `IsPrecognitive()` in the session lock and in the stack, since both must also hold on an unmarked route.

`precognition.go` goes from 121 lines to about 95. This is a correctness fix, not a clean-up.

What stays Halogen's, and why:

| Part | Why the framework's doesn't do it |
|---|---|
| Throttle, 60 a minute in its own bucket (`precognition.go:16`) | `Precognitive()` has none |
| Names that cover what is under them | exact path or `*` only |
| `Halogen-Form-State` (`step_validations.go`) | Halogen's own |
| The wizard's stop after a step, with its hook | Halogen's own |

Size M, risk high: a mistake shows as a 204, not as an error. The tests must show:

- an invalid repeater item under a wizard step is refused
- a dependent option that doesn't belong is refused on blur
- a valid step still sends `Halogen-Form-State`
- a modal with no fields answers 204
- the 61st request in a minute answers 429
- a Precognition request writes neither the session nor the CSRF cookie
- an ended session answers 401 with `Precognition: true`
- a Precognition request to a panel route that isn't marked answers 400

Existing tests to adapt: `precognition_test.go`, `stack_test.go`, `action_wizard_test.go:54`, `halogentest/tenancy.go:391`, `examples/demo/tests/posts/runs_test.go`, `examples/demo/tests/staff/relationship_scope_test.go`. D29 says "Neither edition has Precognition" (`roadmap/decisions.md:311-313`) and must be rewritten.

Two new visible differences: `Vary: Precognition` on every marked route, and 400 from a host's own page that a Precognition client calls without marking. The second goes in the upgrade guide, for hosts with custom pages that accept forms.

#### 1.2 Renamed calls

The model renames are the database report's, but these are in this half's files, so each is listed once here. `Attach` and `Detach` take models now, not a relation name and keys (`F/model/attach.go:27,35,102,108`). Halogen's calls mix a string with an `int64` or an `any` key, so the compiler should refuse them (not confirmed for the three in the module, whose key is `any`, without a build). A host whose keys are strings, such as ULIDs, gets no compiler error: both strings count as related values and the call panics (`F/docs/upgrade.md:62`). Say so in the upgrade guide, since `make:halogen-page`'s tenant registration wrote that call into hosts.

`model.Attach(ctx, &x, "name", keys...)` to `model.AttachTo`, and `Detach` to `DetachFrom`:

- Module: `resource_tenant.go:212`, `relation_manager.go:668` (attach), `relation_manager.go:672` (detach)
- Generator: `console/stubs/page.tenant_registration.go.stub:56` and its test `console/extending_test.go:258`. The test compares text, so it stays green while the generated page is broken
- Forge: `database/seeders/newsroom.go:235,374`, `database/seeders/publications.go:54`, `admin/accounts.go:151`, `admin/publications.go:60`
- Forge's tests: `tests/tests.go:122`, `tests/posts/form_test.go:321`, `tests/posts/saved_views_test.go:73`, `tests/posts/view_test.go:236`, `tests/tenancy/pivot_test.go:58`, `tests/panel/account_test.go:38`, `tests/audience/queued_test.go:133` (detach)
- Shop: `docs/tenancy/tenant-pages/admin/register_store.go:59`, `tests/samples/tenancy_set_up_test.go:66`

Others:

- `model.CreateRelated(ctx, &buyer, "orders", &order)`, whose name is now last (`F/model/write.go:108`): `examples/shop/docs/tables/ternary-filter/tests/customers_test.go:39`
- `WhereHas`, `WhereDoesntHave` to `HasWhere`, `DoesntHaveWhere`: `examples/demo/admin/posts.go:445,448`, `examples/demo/bench/seed_test.go:93`
- Factories' `.For("category", Category)` to `.For(Category)` (`F/factory/factory.go:153`): `examples/shop/database/factories/product.go:28`, `order.go:23`, `order_item.go:13` (twice), `examples/shop/docs/testing/tables/tests/products_test.go:20`
- A comment that names `WithCountQuery`: `related_aggregates.go:15`

Not affected: `.WithQuery(url.Values)` at `editable_columns.go:31` is `web.Response`'s, not the model's. `urls.Route` with name and value pairs still works. `model.Sync` is unchanged.

#### 1.3 Password reset with a login field other than email

`SendResetLinkWith`, `ValidateResetToken` and `ResetPassword` look the user up with `FindByEmail` now (`F/auth/passwords.go:74,190`, `F/auth/users.go:32-34`), not `FindForLogin`. Halogen's pages ask for `p.loginField` and pass it on: `password_reset.go:146`, `:163-176`, `:182`, `:218`, `:242`, `:249`, `:263-266`, `account_pages.go:147-148`.

A panel with `LoginField("username")` sends the username as an email. Nothing matches, the page says "sent" and no email goes out. No error, no log line. With the default `email` nothing changes.

Fix: both pages always ask for `email`, with `rule.Email` and the catalog's email label. `validatedLogin` loses its reflect struct for a plain one, and `loginInputSchema` loses its branch. About 25 lines deleted, 8 added. `PasswordResetRequested.Login` then holds an email.

Size S, risk low. A break for hosts: a panel that logs in by username shows an email field on its reset pages, and a host page registered for them gets `email`. The Rust edition needs the same check, in the Rust report. Tests: a panel with `LoginField("username")` sends a link and resets with it.

#### 1.4 `r.JSON` runs the global input transforms

`TrimStrings` and `ConvertEmptyStrings` are in the global stack (`F/laravel.go:1020-1026`), reach Bare routes, and now change what `r.JSON` and `r.JSONInto` bind (`F/middleware/input.go:21-41`). Halogen's three uses:

- `queued.go:133` stores a queued run's input for its job
- `action_runs.go:486` stores a pending download's input
- `collaboration.go:256` reads base64, so nothing to trim

**This fixes a difference that 0.3 has.** An immediate run's fields were trimmed. A queued run stored raw text, and its job rebuilt the request with `builtRequest`, which runs no global middleware, so `" Ha Noi "` stayed padded and `""` stayed `""`. On 0.4 both see the trimmed value and null. No code change. Add one test that runs the same input immediately and queued and compares what the action receives, and a line in the upgrade guide.

#### 1.5 Behaviour that changes by itself

| Change | Effect on a panel | Do |
|---|---|---|
| Remember cookies from 0.3 have no expiry inside and are dropped (`F/auth/guard.go`) | every remembered user logs in once more | upgrade guide |
| `queue:clear` confirms in production | a deploy script of a host | upgrade guide |
| `SERVER_BODY_TIMEOUT`, 60 s by default (`F/config/config.go:190-193`) | it counts a pause in the body, not the whole upload, so a slow but steady upload is fine. A stalled one answers 408 | one line in the uploads page. That the panel shows a 408 on an upload as a failure to retry is not confirmed |
| `web.Back` follows `Referer` only on the request's own origin (`F/web/response.go:142-154`) | 43 `web.Back()` calls in the module. On one origin nothing changes. Behind a TLS proxy that the app doesn't trust, `r.Root()` is `http://`, the `Referer` is `https://`, and Back goes to the previous URL or `/` | the deployment page already asks for trusted proxies; add the symptom there. Tests that set a path as `Referer` still pass, since a local path is accepted |
| The validator checks parents before children | the order of errors in one response may change | run the HTTP cases and fix only those that assert order |
| JSON keys may add up to ten times the body limit, more answers 413 (`F/web/body.go`, `JSON`) | large bulk selections and block editors | not confirmed for the biggest payload the Forge sends; add one test with a 500-key bulk run |

### 2. Replace ours with Laravel's

#### 2.1 The panel brings its renderer and its stores

Today a host lists three kinds of thing and the order matters:

```go
Packages: []laravel.Package{react.New(), admin.Notifications, admin.Discussions, panel, portal},  // examples/demo/bootstrap/app.go:45
Commands: console.Commands[models.User](panel, portal),                                          // :48
```

`Registrar.Packages` (`F/package.go:124-138`, docs `packages.md#registering-additional-packages`) lets a package add packages. Each runs right after its parent, once per Go type, and one the application lists itself wins.

Design: `Panel.Register` calls `app.Packages` with its renderer, its notification store and its discussion store, each when it is a `laravel.Package`. The host writes `Packages: []laravel.Package{panel, portal}`.

What goes:

- `IsRegistered()` from `DatabaseNotificationStore` (`notification_panel.go:35-37`) and `DiscussionStore` (`discussions.go:31-33`), its checks at `panel.go:300` and `discussions.go:169`, and its implementations at `databasenotifications/databasenotifications.go:79-87` and `discussions/discussions.go:152-161`. They keep a process-global flag, so with two applications in one process, as in tests, the second passes the check because the first registered the store. That is a real bug, small.
- The "list X before the panel" errors and the paragraphs that explain them.

About 45 lines deleted, 12 added.

Size M, risk medium. One trap: children are deduplicated by type, so two panels with two different `databasenotifications.New(...)` values would share the first, silently. Boot must refuse that: the registry of 2.2 remembers the store that each panel brought and names both panels when they differ. The same for two renderers of one type with different settings (`react.New()` has none today).

Breaks for a host: none if it keeps the old list, since a listed package wins. A host that implements either store interface deletes `IsRegistered`. Tests: a panel alone in `Packages` serves its bundle and its bell, two panels share one store, two different stores of one type are refused, `laravel.Migrations` finds the stores' migrations through the panel (not confirmed for children; `F/package.go:643-697` registers them in the same pass).

#### 2.2 One registry instead of four global maps

`laravel.Builder[T](app)` (`F/package.go:141-180`, docs `packages.md#custom-registrar-builders`) gives one `*T` per registrar, shared by every package, and `laravel.ServicesOf[*T](ctx)` reads it later. Halogen does this by hand with package-level `sync.Map`s keyed by weak pointers and cleaned with `runtime.AddCleanup`:

- `transfers.go:262-298`: panel by id, for jobs
- `plugin_view.go:126-165`: panels in order, for `PluginOf`
- `plugin_view.go:165-189`: which plugin installed where
- `panel_domain.go:69-97`: two panels at one path

Design: an unexported `registry` with the panels in order, the mounts, the installed plugins and the stores. `Panel.Register` takes it with `laravel.Builder[registry](app)`. `registeredPanel`, `registeredPanels` and `mountProblem` become loops over a slice. Readers: `transfers.go:278-298`, `discussions.go:256`, `plugin_view.go:114`, `testhooks.go:39,52`.

About 90 lines deleted, 40 added, and the `weak`, `runtime` and `sync` imports with them. It also makes "per registrar" exact for `laravel.Migrations`, which registers everything a second time, and which `installedPlugins` works around today.

Size M, risk medium: `ServicesOf` **panics** when nothing registered the type (`F/laravel.go:769-787`), where today's lookup returns an error or nil. `PluginOf` outside any panel must keep its error. Tests: two applications in one process don't see each other's panels, a job finds its panel, `PluginOf` without a panel returns the error.

Answers LG21.

#### 2.3 The commands without the panel list

With 2.2 the commands can find the panels themselves. `console.Commands[U](panels...)` (`console/console.go:60-101`) becomes a package, `console.New[U]()`, that registers the commands and takes the same registry, so the service exists even before any panel does, as `halogen:install` needs. `doctor`, `prune`, `ssr` and the generators read it. Six copies of the "list the application's panels in console.Commands" error go (`ssr.go:56`, `prune.go:32`, `renderer.go:41`, `doctor.go:53`, `make_panel.go:97`, and the test at `extending_test.go:70`).

`halogen` can't import `console` (a cycle), so the host still lists it once: `Packages: []laravel.Package{console.New[models.User](), panel, portal}`. `User` stays, for `make:halogen-user`.

Size M, risk low. Break: a host drops its `Commands:` line and adds one package. Forgetting a panel there, which makes `doctor` and `prune` skip it without a word, can't happen any more. That is the reason to do it. `registry` must be exported to `console` through an `internal/` package.

Places: `examples/demo/bootstrap/app.go:45-48`, `examples/shop/bootstrap/app.go:37-38`, `examples/shop/docs/tutorial/set-up/bootstrap/app.go:19`, `ssr_test.go:98`, `examples/demo/tests/console/generate_test.go:74`, `console/install.go`'s printed steps, `console/make_panel.go:97`, `console/stubs/plugin.module_test.go.stub`, `halogentest/example_test.go:114`.

#### 2.4 `halogen:prune --isolated`

`console/prune.go` has no lock. `files.PruneOlder` lists a directory, then reads each file's time and deletes it, and returns at the first error (`internal/files/files.go:393-411`), so two prunes at once can stop each other halfway. Three lines:

```go
func (*Prune[U]) Isolation([]string) console.Isolation { return console.Isolation{} }
```

`F/console/console.go:40-58`, docs `console.md#isolatable-commands`. The zero value leaves it to the caller's `--isolated`.

In the same change: the scheduled prune (`exports.go:502-509`) has `WithoutOverlapping()` but not `OnOneRunner()` (`F/schedule/task.go:128`), so every server that runs the scheduler prunes each hour. Add it. `OnOneRunner` existed in 0.3: our omission. Both need a shared cache store, as `WithoutOverlapping` does.

The two locks are different keys, so a command can still run beside the schedule. `PruneOlder` should also skip a file that is gone by the time it reads it (`errors.Is(err, fs.ErrNotExist)`, which `Disk.Stat` documents, `F/storage/storage.go:336`).

Size S, risk low.

#### 2.5 The login key ignores accents

`F/auth/guard.go:163-166`: the framework's limit ignores case, accents and surrounding space, with `strings.ToLower(str.ASCII(strings.TrimSpace(login)))`. Halogen's keys use `strings.ToLower` alone: `login.go:150`, `password_reset.go:219`, and `internal/accountflows/registration.go` (with `TrimSpace`).

On MySQL and MariaDB the default collations compare without accents, so `ada@...`, `áda@...` and `àda@...` find the same account and count in different buckets. An attacker gets the per-login limit once per variant. The per-address limit still holds, so this weakens the limit rather than removing it.

One helper, three callers, 6 lines. Size S, risk low. Test: the limit on one login holds across case, space and accents. The Rust edition should use the same key.

#### 2.6 The host's session settings

The panel builds its own `auth.Session[U]{Username: p.loginField}` (`stack.go:120`), so a host that sets `RememberFor` in its web group (`F/auth/guard.go:67-78`) has it ignored in the panel: 400 days instead of, say, 30. The stack already reads the host's web middleware for its session (`stack.go:32-84`): take `RememberFor` from the host's `auth.Session[U]` there. About 6 lines. Size S, risk low. Not new in 0.4, found on the way.

#### 2.7 Tests: `client.Find` and `client.Refresh`

`client.Find[M](key)` and `client.Refresh(&m)` (`F/laraveltest/factory.go:72-91`) fail the test themselves. The examples have 68 `model.Find[` in tests (Forge 40, Shop 28), and 46 carry the three-line `if err != nil { t.Fatal(err) }`. About 180 lines go. Size S, mechanical. Do it in the upgrade lane, which touches these files anyway.

Also:

- `client.WithPrecognition()` and `AssertSuccessfulPrecognition()` (`F/webtest/webtest.go:144`, `F/webtest/response.go:205`) replace the header literals in `precognition_test.go` and `halogentest/tenancy.go:391`. The examples' tests should show them, since that is what a host writes.
- `queuetest`'s `AssertBatchedJob` and `AssertBatchedJobTimes` fit the export tests. `halogentest/queue.go`'s `RunBatchThen`, `RunBatchCatch` and `RunBatchFinally` stay: the fake still has no runner for callbacks (LG18).

#### 2.8 Social login's lookup

`FindForSocialLogin` in the Forge and Shop calls `auth.ModelUsers[User]{}.FindForLogin(ctx, email)` with an email. It works, since the zero value's column is `email`, but says the wrong thing. `FindByEmail` is the method for it now: `examples/demo/models/user.go:216`, `examples/shop/models/user.go:118`, the doc comment at `accounts/social.go:23-34`, and `docs/go/users-and-access/social-login.md:47`. Size S.

### 3. Build better on it

#### 3.1 Files of a write that the host rolled back

`internal/upload/upload.go:259-262` says it: "A commit that never comes leaves the copies where they are, since nothing tells of a rollback." Now something does. `db.ObserveTransaction` (`F/db/tx.go:603-630`) reports committed, rolled back or unknown, and `laravel.OnFinish` (`F/finish.go:35`) runs after the request, command or job, outside any transaction, even after a panic.

In `Settle`, when the save succeeded inside a transaction that Halogen didn't open:

```go
if observer, ok := db.ObserveTransaction(ctx); ok {
	laravel.OnFinish(ctx, func(ctx context.Context) error {
		if outcome, done := observer.Outcome(); done && outcome == db.TransactionRolledBack {
			DeleteAll(ctx, s.stored)
		}
		return nil
	})
}
```

Unknown and still open both keep the files, which is the safe side. It closes a leak that no prune finds, since the copies are in the host's own directories. `OnFinish` rather than `Background` with `Wait`: no goroutine, and the test client waits for it.

`laravel.OnFinish` panics on a context made with `App.Context` outside an entry point. Halogen settles in requests and queued jobs only, both fine. Size S, about 10 lines, risk low. Tests on all four engines: a host's transaction that rolls back leaves no file, one that commits keeps them, a rolled-back savepoint inside a committed transaction deletes them. Answers LG16.

#### 3.2 The framework's authentication events

0.4 has thirteen events (`F/auth/events.go`). A panel calls `auth.Login`, `auth.Logout`, `auth.Validate`, `auth.ResetPassword` and `auth.UpdatePassword`, so those events already fire. These never do, because a panel checks credentials itself:

| Event | Missing at |
|---|---|
| `auth.AttemptingLogin` | `login.go`, before the check |
| `auth.LoginFailed[U]` | `login.go:196`, social refusals in `internal/accountflows/social.go` |
| `auth.LoginThrottled` | `login.go:157-160`, `social.go` |
| `auth.Registered[U]` | `internal/accountflows/registration.go`: its doc says "your registration handler dispatches" it |

So an application that listens to `auth.LoginFailed[models.User]`, for an audit or an alert, hears its own login page and not its admin panel's, which is the one that matters. Dispatch the four beside Halogen's own.

Halogen's events stay: they carry `Panel` and mostly `IP`, they are logged, `activitylog` records them, and the Rust edition has the same set (D62). Document the pairs in `reference/events.md` and say which to listen to: Halogen's for one panel, the framework's for every login of the application.

Three things to get right:

- `LoginFailed[U].User`: a listener that works more when `User` is set can tell accounts apart by time. The panel already waits out its timebox, so dispatch before the wait.
- **Impersonation.** `auth.Login` at `internal/accountflows/impersonation.go` (start and stop) now fires `auth.LoggedIn[U]` for the person being impersonated, so a host's "last seen" or "new sign-in" email hits a member who did nothing. Run those two logins with `r.WithContext(event.Muted(r.Context()))` (`F/event/event.go:185-192`; `dispatch` checks it first). Halogen's `ImpersonationStarted` and `ImpersonationStopped` stay. That the guard behaves the same on the derived request is not confirmed.
- **A false "link sent".** `SendResetLinkWith` dispatches `auth.PasswordResetLinkSent[U]` when the callback returns nil (`F/auth/passwords.go:104`). Halogen's returns nil for a user whom the panel denies (`password_reset.go:146-149`), so the event says an email went out that didn't, and the one-minute window blocks a real request from another panel. Return an unexported sentinel and drop it after the call: the framework then forgets the token.

Size M, risk low. Tests on the event fake: each of the four from a panel, none of `LoggedIn` on impersonation, no `PasswordResetLinkSent` for a denied user, the same response time for a known and an unknown login.

#### 3.3 Retry a failed import from the panel

A failed import tells its user that it stopped and keeps its files "so that `workflow:retry` resumes it" (`queued_import.go:223-226`). That needs shell access, which a panel's user hasn't. `workflow.Retry(ctx, id)` (`F/workflow/start.go:485-492`) queues it again, keeps finished steps and returns false when the run doesn't exist, hasn't failed or was purged.

Design: the failure's notification gets a Retry action, which posts to a route of the import's resource. The handler authorises as the import does, checks that the run's attributes name this panel's resource and this user, and calls `Retry`. False answers a warning toast ("can't be resumed"). Throttled with the imports' limiter. `Failed` gets no run id, but the panel already keeps one per import: `followRun` stores `followedRun{Import, Run}` in the user's cache entry (`queued_import.go:164-168`, `queued.go:551-575`). The route takes the import's id and reads the run there, which also proves the owner. That entry lives 24 hours (`queuedRunLifetime`, `queued.go:38`) while the files stay for `ExportsRetention`, so either a failed import's entry is kept as long as its files, or the retry button says until when it works.

Then, as a second step if wanted, `workflow.Runs(ctx, workflow.Filter{Workflow, Status, Attributes, Limit})` can list a user's recent imports with their state on the import modal. Newest first, 50 by default, no cursor, so it is a "recent" list and not a history.

Size M, risk medium: a new route, a contract change (an action URL in the notification, if today's shape doesn't hold it) and the same in Rust for parity. Tests: retry resumes at the failed chunk and writes no row twice, another user gets 404, a purged run answers the warning.

This is the same API that T66.10 waits for (`roadmap/phases/p66-official-plugins.md:8,9,23`, `p70-go-parity.md:496`): its Go half is unblocked the day 0.4 ships.

#### 3.4 A client per tenant for social login

`social.Options.Client` lets one login use its own OAuth client. A panel on tenant domains, or one whose tenants bring their own Microsoft directory, needs that. Halogen passes `Scopes` only (`internal/accountflows/social.go`, `socialRedirect` and `socialCallback`).

Design: `accounts.Provider.ClientFunc(func(ctx context.Context) (config..., error))`, called in both steps. `configured()` and the buttons ask it too. Size S to M. Worth it only if tenancy with social login is a 1.0 claim: otherwise a backlog row.

#### 3.5 Panel logout on this device only

`auth.LogoutCurrentDevice` (`F/auth/guard.go:237`) keeps the user's other remembered sessions. The panel calls `auth.Logout`, which rotates the remember token and so ends them all. The web default is to end this one. A decision, not a fix: keep `Logout` for an admin panel, where "log out" ending everything remembered is the safer default, and note the choice in `users-and-access/login.md`. No setter.

### 4. Use in the demo and the docs

The Forge:

- `bootstrap/app.go` is the sample that everybody copies: after 2.1 and 2.3 it lists the console package and two panels.
- A listener on `auth.LoginFailed[models.User]` and `auth.LoginThrottled` across the site and the panel, in the magazine's security log. It shows 3.2 with one listener for both logins. Fits the coverage map under accounts.
- `handlers/comments/comments.go:30`: `model.FromRoute[models.Post](r, "post")` can drop the name. `.Latest("created_at")` at `database/seeders/events.go:266` and `admin/staff.go:153` can drop the column. Only in files that change anyway.
- `ReindexPost` (`admin/reindex.go`) is dispatched on each save. `UniqueID` by post would fold a burst of saves, but the job also records the reindex of each save. Leave it unless that history goes; a debounced job is the honest fit if it does.
- Tests read with `client.Find` and `client.Refresh`.

Shop: the bootstrap and the tutorial's bootstrap (2.1, 2.3), `FindByEmail` (2.8), `AttachTo` in the tenancy samples, a Precognition test with `WithPrecognition()`.

Docs in `docs/go`, each page rewritten whole:

| Page | Why |
|---|---|
| `getting-started/installation.md`, `panels/index.md`, `panels/multiple-panels.md`, `notifications/database.md`, `tutorial/set-up.md` | what `bootstrap/app.go` lists (2.1, 2.3) |
| `reference/commands.md`, `extending/generators.md`, `deployment/doctor.md`, `deployment/server-rendering.md`, `getting-started/development.md`, `reference/optional-features.md` | `console.New`, `--isolated` |
| `forms/validation.md`, `forms/form-state.md`, `testing/actions.md`, `testing/tenancy.md`, `panels/errors.md`, `forms/text-input.md`, `resources/stale-saves.md`, `actions/rate-limits.md` | Precognition is the framework's now; a host's own form route needs `.Precognitive()` |
| `users-and-access/login.md`, `social-login.md`, `reference/events.md`, `testing/events-and-notifications.md`, `deployment/observability.md` | the framework's events beside Halogen's, email on the reset pages, remember lifetime |
| `deployment/deployment.md` | untrusted proxy and going back, body timeout |
| `shared/renderer-contract.md`, `shared/routes.md`, `shared/flash-and-errors.md` | 400 on an unmarked route, `Vary` |

Also the skill `.agents/skills/writing-halogen-go-packages`, which describes the stack, the registration order and Precognition, and the bundled agent guide if it shows `bootstrap/app.go`.

Roadmap, the "Upstream (Laravel for Go)" table (`roadmap/README.md:418-446`):

| Row | State at `63fbdeeb` |
|---|---|
| LG1 | open, the panel still reads the host's web stack by hand |
| LG2 | open: `Input.Filter` is public, rules keyed by path aren't there. #511 open |
| LG3 | open: `F/routing/router.go` `stack()` still removes a route's own middleware |
| LG4 | open and changed: the lookup is by email now, still a `*web.Request` and the fixed route name `password.reset` |
| LG5 | open, #719 |
| LG6 | unchanged, Halogen's own |
| LG7 | not asked, #486 open |
| LG8 | #718 closed, stays Halogen's own |
| LG9 | mostly answered: `WhereContains` through #663. #631 is still open but superseded. Case folding beyond ASCII on SQLite stays open |
| LG10 | the database report's |
| LG11 | open: no list of batches (`F/queue/batch.go` finds, cancels, retries, prunes). Its workflow half is answered by `workflow.Runs` and `workflow.Retry` |
| LG12 | not needed |
| LG13 | #717 closed, stays Halogen's own |
| LG14 | open, `F/str/str.go:131-139` still splits on an apostrophe |
| LG15 | open, #640, still no `lang` package |
| LG16 | **answered**: `db.ObserveTransaction` with `laravel.OnFinish` (3.1) |
| LG17 | open, `F/validation/rule/text.go:89-97,113-118` still refuses an empty list |
| LG18 | open, no runner for a batch's callbacks |
| LG19 | open, `F/web/request.go:165-169` and `F/web/kernel.go:473-476` |
| LG20 | open, `F/laraveltest/database.go:754-767` |
| LG21 | **answered**: `laravel.Builder` (2.2, 2.3) |
| LG22 | open, `F/inertia/page.go:79-137` unchanged, so `internal/pages.Render` stays |
| T66.10 (workflow rows) | **unblocked** for Go by #665 and #666 once 0.4 is tagged |

#677 (elements on join rows) is still open. The backlog row that asks to raise the minimum and use `AttachTo`, `DetachFrom` and `HasWhere` is 1.2 here.

### 5. Rejected

- `auth.AttemptThrottled` for the panel's login: one bucket per login and address only. It has no per-address bucket, no panel access check before the limit clears, no second factor, no timebox, no page check and an English message (`login.go:118-215` has each).
- Unique export jobs: `Unique` would hold until the plan job ends, not its batch of ranges; `Dispatch` returns an id without saying it ignored the job (`F/queue/queue.go:362-371`), so the panel would tell the user "started" for nothing; exports are already limited to 10 a minute (`exports.go:64`).
- Unique import jobs: the import workflow already starts once per file with `StartOnce` (`queued_import.go:74-77`), for its whole run.
- A unique prune job: it is a scheduled closure, not a job. `OnOneRunner` is the tool (2.4).
- `claimOnce` (`action_runs.go:473`) as a unique job: it claims a download once, nothing is queued.
- Removing the `Precognition` header in Halogen's middleware instead of marking routes: fewer lines, but it hides the request from the framework's session and CSRF handling.
- The framework's own `Precognition-Validate-Only` filter: exact paths only (1.1).
- Renaming Halogen's events to the framework's, or dropping them: they carry the panel and the address, and both editions share them.
- `event.HasListeners` before building a write event: it excludes the framework's own listeners, and the log and broadcast need the event anyway.
- `c.Search` in generators: they take arguments and flags and run in scripts. `make:halogen-user` is the only prompt and has nothing to search.
- `ConfirmToProceed` for `halogen:prune`: it deletes only expired files and runs from cron.
- `GetRoute` in tests: the panel's paths are the contract, so tests spell them out on purpose.
- `AssertPropCount`: no test counts a prop. `halogentest.AssertCountTableRecords` reads the paginator's total, which isn't the prop's length.
- `r.AfterResponse` anywhere: Halogen has no work that fits after the response and isn't queued.
- Model-valued `urls.Route` arguments: Halogen's route keys come from the resource, not from the model's default key.
- `web.PublicMessage`: the panel renders its own error page and toasts from the catalog.
- ULID case: exports parse with `ulid.Parse` (`exports.go:386`), imports with `ParseStrict`, and both read either case. No change. The Rust report has its own case.
- Reverb, broadcasting, notifications and mail: no API change that touches Halogen was found in the diff.

### 6. Order

Lane A goes first and lands alone: nothing compiles on 0.4 without it. B, C and D then run side by side. Until 0.4 is tagged all of this can only build against the `0.x` pseudo-version, which the CI matrix already has a job for.

**Lane A, upgrade** (S to M): 1.2, 2.7, 2.8, the one-line uses in the demo.
Owns `go/go.mod` and every example's `go.mod`, `go/resource_tenant.go`, `go/relation_manager.go`, `go/related_aggregates.go`, `go/accounts/social.go`, `go/console/stubs/page.tenant_registration.go.stub`, `go/console/extending_test.go`, `go/examples/**` but the `bootstrap/` files. It shares the model renames with the database report's first lane: one lane should do both.

**Lane B, Precognition** (M): 1.1, the test of 1.4, the conformance cases, D29, the forms and testing pages.
Owns `go/precognition.go`, `go/step_validations.go`, `go/writes.go`, `go/internal/validate/**`, `go/internal/panelsession/**`, `go/routes.go`, `go/record_page.go`, `go/schema_page.go`, `go/schema_page_parts.go`, `go/custom_page.go`, `go/dashboard.go`, `go/tenancy_menu.go`, `go/user_menu_actions.go`, `go/plugin_mfa.go` (the route marks only), `go/stack.go:167`, `go/halogentest/tenancy.go`.

**Lane C, accounts** (M): 1.3, then 2.5, 2.6, 3.2, and 3.4 if wanted, with the users-and-access pages and `reference/events.md`.
Owns `go/login.go`, `go/password_reset.go`, `go/account_pages.go`, `go/stack.go` (the session part), `go/events.go`, `go/internal/accountflows/**`, `go/accounts/**` after lane A.

**Lane D, registration and queued work** (L), in this order: 2.2, 2.1, 2.3, 2.4, 3.1, then 3.3.
Owns `go/panel.go`, `go/plugin_view.go`, `go/panel_domain.go`, `go/transfers.go`, `go/testhooks.go`, `go/discussions.go`, `go/notification_panel.go`, `go/databasenotifications/**`, `go/discussions/**`, `go/console/**` after lane A, `go/exports.go`, `go/queued_import.go`, `go/internal/upload/**`, the `bootstrap/` files, the installation pages.

Two files are shared: `go/stack.go` between B and C (one line against the session block) and `go/routes.go` between B and D only if 3.3 adds its route there. 3.3 goes last for that reason, and because it needs the contract and the Rust half.

## What lies around the API

Read on 2026-12-16, 01:05 to 01:19 UTC. Nothing was built, tested or posted. Paths are relative to Halogen's main.

**0.4.0 isn't out.** The latest tag is v0.3.0 in both frameworks and both skeletons, crates.io has `laravel-rust` 0.3.0 and the Go proxy has v0.3.0. Both changelogs still say "Unreleased". Before 0.3.0 the upgrade guide's last commit came 12 minutes before the release commit, so there will be no more warning than that.

**Best evidence in this report:** CI run [49668915328](https://github.com/halogenhq/halogen/actions/runs/49668915328), the push to `release/0.4.0` on 2026-12-15, 22:58 UTC. It ran both frameworks' `0.x` legs. Both failed, and `ci` was green.

### 1. Must change

#### 1.1 What the `0.x` legs already say

Rust, at `dd9bd323` (one commit behind today's `0.x`). The `halogen` crate stops with 7 errors, all from two causes:

| Place | Error | Fix |
|---|---|---|
| `rust/halogen/src/console/prune.rs:308`, its test at `:352` | `Ulid::from_parts` is gone | The Rust API report has it |
| `rust/halogen/src/form/rules/modifiers.rs:211`, `:221` | `impl Into<String>: IntoRuleChoice` isn't satisfied | Same |

Go, at `6f99535a` (one commit behind). The root package stops with 3 errors:

| Place | Error | Fix |
|---|---|---|
| `go/relation_manager.go:668`, `:672` | `model.Attach` and `model.Detach` take no relation name | `model.AttachTo`, `model.DetachFrom` |
| `go/resource_tenant.go:212` (`:207` in the run) | Same | `model.AttachTo` |

These lists are the first layer only. Nothing after the `halogen` crate compiled, so the macros' output, Shop, The Forge and Redirects are unread. Go's loop stopped at the first module, so Go Shop, the Go Forge and Redirects never ran. By grep, these calls need the same edit:

- **The generator's stub, `go/console/stubs/page.tenant_registration.go.stub:56`,** which writes `model.Attach(ctx, &tenant, "users", user.ID)` into a host's code. Its test is in `go/console/extending_test.go`.
- The Go Forge: `database/seeders/publications.go:54`, `database/seeders/newsroom.go:235`, `:374`, `admin/accounts.go:151`, `admin/publications.go:60`, `tests/tests.go:122`, and six calls in `tests/{posts,panel,tenancy,audience}`.
- Go Shop: `docs/tenancy/tenant-pages/admin/register_store.go:59`, `tests/samples/tenancy_set_up_test.go:66`.

A host sees the Go change too. Its string IDs compile and then panic before the write (`docs/upgrade.md` in go-framework, "Attaching and detaching models").

#### 1.2 Laravel Cloud's Go starter already runs `0.x`

`laravel/cloud-starter-laravel-go` requires `go.laravel.com v0.3.1-0.20261215155303-a2d7346257b1`. It has followed `0.x` by pseudo-version since 2026-12-08, almost daily. The Rust starter takes `"0.3"` from crates.io and locks 0.3.0.

- Go picks the highest version that anything requires, so an application from that starter builds Halogen against `0.x`. `AttachTo` is in that commit, so Halogen doesn't compile there today.
- Main can't fix this before the tag. `AttachTo` isn't in v0.3.0, and a pseudo-version in Halogen's `go.mod` would move every host onto an unreleased framework.
- **Do:** land the Go port the hour v0.4.0 is tagged. Say in `docs/go/getting-started/compatibility.md` which tag Halogen's main builds on, and that a newer pseudo-version may not compile.
- It will happen again after 0.4.0. For Go, treat a red `0.x` leg as a bug that users have.

#### 1.3 The framework legs of `full.yml` go blind on release day

`.github/workflows/full.yml:170-262`.

| Leg | What happens once 0.4.0 is out | Fix |
|---|---|---|
| Rust `latest` | `cargo update -p laravel-rust` stays inside `^0.3.0`. The lock doesn't change, the tests are skipped, the leg is green. In the run above it locked 0 packages | Keep it for patches and correct its comment. Dependabot reports the new minor (1.4) |
| Rust `0.x` | The branch's version becomes 0.4.0, which `^0.3.0` refuses. Cargo drops the patch with a warning and writes `[[patch.unused]]`, so the lock changes and the suite runs on 0.3.x: a false green | After the update: `cargo tree -p laravel-rust --depth 0 --config "$CONFIG" \| grep -q rust-framework`. Not run |
| Go `0.x` | Can't go green even with a finished port. The job sets `DATABASE_URL` for the root module, whose tests register no driver, so `go/internal/drafts/drafts_test.go:212` and `go/internal/upload/upload_test.go:15` fail. `ci.yml:296-299` runs the same tests without it | Unset it for the root module |
| Go, both | `bash -e` ends the loop at the first module that fails | Run all four, then exit with the result |
| Both `0.x` | `continue-on-error` hides the failure from `ci` | Move them to a workflow of their own (1.4) |

The unused patch is read from Cargo's own tests (`tests/testsuite/patch.rs`), not from a run.

`nightly.yml` has one run in its history (49665757655), cancelled after four and a half minutes. Until it finishes, only a release branch tests `0.x`.

#### 1.4 What CI needs so that Halogen is ready on the day

1. **`laravel-next.yml`, new.** The two `0.x` legs, daily and by dispatch, without `continue-on-error`. A failed schedule mails the maintainer, and a release branch no longer carries an ignored red job. About 60 lines move out of `full.yml`.
2. **Dependabot opens the pull request for a new minor.** In `.github/dependabot.yml`, for cargo and gomod:
   - replace the plain `ignore` of `laravel-rust*`, `inertia-laravel-rust` and `go.laravel.com` with the same names and `update-types: ['version-update:semver-patch']`, so the minimum stays tested;
   - add them to `cooldown.exclude` and to a `laravel` group of their own, before `cargo` and `go`;
   - set `interval: daily`;
   - change cargo's `versioning-strategy` from `lockfile-only`, which ignores a version that needs a manifest change, to `increase-if-necessary`.

   Not confirmed: that Dependabot counts 0.3 to 0.4 as a minor.
3. **Skeletons.** The Rust job pins `ref: v0.3.0` (`full.yml:307`). Run it on the minimum's tag and, in `laravel-next.yml`, on `0.x`. Go has no such job: add one on `laravel/go` with `halogen:install`, `make:halogen-resource`, `go vet` and `go test`, and run it on Cloud's Go starter in `laravel-next.yml`.
4. **A port branch** as soon as a `0.x` leg goes red. One broken crate hides everything behind it, so only a branch that compiles shows how much is left.

#### 1.5 Versions and pages to change with the tag

| Place | Change |
|---|---|
| `rust/Cargo.toml:55` | `laravel-rust = "0.4.0"`, then `cargo update -p laravel-rust` |
| `go/go.mod:17`, `go/examples/shop/go.mod:6`, `go/examples/demo/go.mod:9`, `go/examples/demo/plugins/redirects/go.mod:6` | `go.laravel.com v0.4.0` |
| `docs/rust/upgrade/0-4.md:17` | Says "Keep Laravel for Rust 0.3". Raise `laravel-rust`, `halogen` and `halogen-react` in one edit, link Laravel's guide, and add the lowercase ULID keys |
| `docs/rust/getting-started/compatibility.md:18` | Says "`^0.3.0` for Halogen 0.2". Replace with the table in 3.1 |
| `docs/go/getting-started/compatibility.md:17`, `README.md:113`, `:115` | New minimums |
| `docs/shared/support-policy.md:20` | The 0.4 line |
| `version = "0.3"` in `docs/rust/{tables/search,plugins/publish,realtime/set-up,deployment/observability,reference/optional-features}.md` | `"0.4"` |
| D20 in `roadmap/decisions.md` | New floors |
| `roadmap/README.md:379` (U33), `:425` (LG2) | See 3.2 |

**Breaks a host meets from this section:** `laravel-rust` 0.4 is required, so the host takes Laravel's own 0.4 breaks in the same step. There is no way to take one without the other, because Laravel's types are in Halogen's public API.

The new crate graph adds `aws-lc-sys`, `aws-lc-rs` and `cmake` and moves `ulid` to 3 and `cronexpr` to 2. `aws-lc-sys`'s licenses are all in `rust/deny.toml`'s list. It compiles C, so a host's build image needs a C compiler.

### 2. Replace ours with Laravel's

Little here, since the API reports cover the rest.

| What | Size | Risk | Tests must show |
|---|---|---|---|
| **Vendored skills.** Of the 8 Rust skills in `rust/.agents/skills`, 6 differ from the skeleton's `0.x`. In `go/.agents/skills`, 6 of 8 differ too. They teach new API: `auth.attempt(..).throttle(..)`, `#[validate(authorize(PostPolicy::update, route))]`, `Sometimes<Option<T>>`. Copy both sets from the skeletons' v0.4.0 tags, edit nothing | S | None | Nothing to test |
| **The sessions table.** Rust Shop and the Rust Forge write it by hand in their users migration (`rust/examples/shop/database/migrations/0001_01_01_000000_create_users_table.rs:19`, the Forge's `:34`). The skeleton has a migration of its own with one line, `laravel::session::table!()`. Both Go examples already call `session.CreateTable` | S | A database that already ran the old file. Only for examples that are recreated | Migrate from empty on each engine |

Ours stays, with the reason in part 5: MCP, AI, localization, starter kits.

### 3. Build better on it

#### 3.1 Release policy (proposal for D8 and D20)

**What Laravel does.** Both editions release within minutes of each other, and the skeletons minutes later. Minors came on 12-04 and 12-08, breaking changes only in minors. There is one line, `0.x`. The `1.x` branch has no commit of its own and is 204 behind.

**What we did.** Halogen 0.1.0 came out on `^0.2` and Laravel 0.3.0 replaced that a day later. Halogen 0.2.0 followed 34 hours after Laravel 0.3.0. In between, no host of ours could upgrade.

**What others do.** Of 911 `laravel-rust` dependents on crates.io I read the first 300. About half ask for `0.3` or `0.3.0`. Spatie's packages ask for `>=0.3.0, <1.0`.

1. **One Halogen minor supports one Laravel minor per edition.** `laravel-rust = "0.4.0"`, `go.laravel.com v0.4.0`. A range is wrong for us. Cargo's docs say that a range over incompatible versions generally isn't unified with a narrower one, so a host can get two copies of Laravel whose types don't match. 0.3 and 0.4 also don't compile from one source. `<1.0` promises versions nobody has seen.
2. **A new Laravel minor is a Halogen minor,** never a patch. A Laravel patch needs no Halogen release.
3. **Within one day of Laravel's tag.** A release branch's full matrix took 57 minutes in the run above. The rest is the port, which the `0.x` leg shows beforehand.
4. **That release holds the port and what main already has.** Nothing waits for a feature, and no feature reserves a number. The roadmap promises E1 to E5 as 0.5.0 (`roadmap/README.md:175`), but E1 to E3 and half of E4 are on main and go out with 0.4.0, and Laravel's 0.5 may come first.
5. **Fixes go to the latest minor only,** as `docs/shared/support-policy.md` says.
6. **The compatibility table** in the support policy, one row per release:

| Halogen | laravel-rust | go.laravel.com | Rust | Go |
|---|---|---|---|---|
| 0.4 | 0.4 | v0.4.0 | 1.99 | 1.27 |
| 0.2, 0.3 | 0.3 | not tagged | 1.99 | not tagged |
| 0.1 | 0.2 | none | 1.99 | none |

Go's column starts once the module is tagged. Until then a Go host follows main.

**Pin our crates to each other.** `rust/halogen/Cargo.toml` (`halogen-macros`), `rust/Cargo.toml:54` (`halogen-schema`) and `rust/halogen-react/Cargo.toml:19` (`halogen`) use a caret. A host that stays on `halogen` 0.4.0 can resolve `halogen-macros` 0.4.1, whose output calls `::halogen::macro_support`, a hidden module named 475 times in the macros. Use `"=0.4.0"`, as laravel-rust does between its own crates and as our npm packages do. `cargo set-version` keeps the `=` (cargo-edit's `set_comparator`). Three lines, S.

#### 3.2 Where Laravel is going

| Work | State | For Halogen |
|---|---|---|
| Rust [#1142](https://github.com/laravel/rust-framework/pull/1142), MCP servers | Open since 12-13, updated 12-15, mergeable, no review | U33 says every MCP pull request was closed. That's out of date. It is on `rmcp` 3.11 and ours on 3.13, so one copy. It leaves out OAuth, elicitation and tasks, which P55 needs: **P55 stays**. P57's local server could be its `servers.local` with dynamic tools: **check at the start of wave Y4**, and amend D68 only then |
| Rust [#631](https://github.com/laravel/rust-framework/pull/631), Wayfinder | Open, conflicts. Taylor Otwell edited its docs on 12-15 at 22:48 UTC | It skips routes that packages register, so the panel adds nothing to a host's files. `share` keeps its signature in today's head. Later: say in the custom component guide that `@/wayfinder/models` types a model |
| Rust [#909](https://github.com/laravel/rust-framework/pull/909), AI SDK | Open, conflicts, last commit 12-10, 130 behind | Not in 0.4. It has approvals, resumable runs and the AI SDK's stream. P56 T56.12 waits as planned (U41). Build no new provider code |
| Rust [#1214](https://github.com/laravel/rust-framework/pull/1214), `RequirePassword` | Open since 12-15, conflicts | Our key is `halogen.password_confirmed` (`rust/halogen/src/auth/confirmation.rs:18`, `go/internal/accountsession/accountsession.go:22`). Laravel's is `auth.password_confirmed_at`. When it ships, one confirmation should count for both |
| Rust [#309](https://github.com/laravel/rust-framework/pull/309), localization | Draft, one commit of 11-25, 336 behind | Keep our catalogs (D17) |
| Go [#511](https://github.com/laravel/go-framework/pull/511), routes and rules introspection | Open, rebased 12-15, no review | What LG2 and Go's OpenAPI (P59) want. Watch |
| Go [#640](https://github.com/laravel/go-framework/pull/640) translator, [#324](https://github.com/laravel/go-framework/pull/324) Wayfinder | Outside authors, no review, 324 stale | Watch 640 (LG15) |
| Go MCP, Go AI | No pull request found | Go's halves of P55 to P57 stay on the official SDKs |
| `feature/about-command`, `feature/model-show`, `feature/db-show-table`, `feat/blade`, `mcp-route-parts`, `mcp-servers` | Stale, or already merged into other work | Nothing |

Upstream process changed on 12-15: the Rust framework and skeleton take issues only, and an agent opens the pull request once Laravel labels the issue `approved`. Our notes already say issues only for Rust.

#### 3.3 Laravel Cloud

Cloud has deploy guides for both editions. Halogen's docs name Cloud once, in `docs/go/deployment/realtime.md:35`. Write a "Laravel Cloud" section in `docs/{rust,go}/deployment/deployment.md`. S.

- **Build commands must finish in 15 minutes.** The Forge's release build took 6m16s in a deploy today, with CI's cache on. A cold build isn't measured. This is a second reason for E5.
- **Server rendering.** "Use Inertia SSR" sets `INERTIA_SSR=true`. For Rust, Cloud builds with `npm run build:ssr`, which doesn't run `halogen:ssr`. The host adds that command after the binary's build. Not confirmed that `bootstrap/ssr` is kept when it's written at that point.
- **Queues** need the `sqs` feature in Rust. A job without a timeout gets 60 seconds, so check exports and imports.
- **Files** need a bucket and **several instances** need a shared cache: session locks and upload quotas live there.

#### 3.4 Languages

| What | Where | Size | When |
|---|---|---|---|
| **Filament's names as `#[doc(alias)]`.** Since 1.99, rustc's "no method" error suggests a method with that exact alias. We have none. Someone who types `.modify_query_using(` is told `query_with` | `query_with`: `relation_manager.rs:795`, `form/fields/relation.rs:87`, `form/fields/tree_select.rs:110`, `table/tab.rs:192`, `table/filters/{select_filter.rs:118,ternary_filter.rs:111,custom.rs:216,query_filter.rs:104,145}`. `option_label_with` (`get_option_label_using`): `form/fields/select.rs:471`, `relation.rs:110`, `table/filters/select_filter.rs:132`. `search_results_with`: `select.rs:308`. `format_state_with`, `mutate_dehydrated_state_with`: `form/field/macros.rs:383`, `:427`. All in `rust/halogen/src` | S, one line each and one compile-fail case | After the port, since it touches the same files |
| **The user type once (Go 1.27 generic methods).** `halogen.NewResource[models.Post, models.User]()` repeats the user type at about 220 constructor calls in the two examples, 139 of them `NewResource`. With `var admin = halogen.For[models.User]()`, `admin.NewResource[models.Post]()` infers it and stays checked at compile time | `go/resource.go:184`, `schema_page.go:99`, `record_page.go:52`, `relation_manager.go:66`, `custom_page.go:130`, `dashboard.go:70`, `navigation/navigation.go:107-441` | M, breaks every Go host | Decide with E5 (T74.20), which rewrites that surface. It changes the `NewX` convention, so the maintainer decides |

**For E5:**

- Go compiles every method of a generic type in each package that names the type. A method with its own type parameter is compiled only where it's called (`cmd/compile/internal/noder/writer.go`, "encode a pointer to each generic method").
- `Panel[U]` has 155 exported methods and 358 unexported ones, `Resource[M, U]` 96 and 288. The cost is the 646 unexported ones. Move those first; the typed setters can stay.
- Laravel did the same in Rust in [#1100](https://github.com/laravel/rust-framework/pull/1100), which 0.4 brings: plain structs under generic shims took a 70,000-line application's release build from 50.7 s to 37.3 s. It is the pattern of T74.21. Measure The Forge on 0.4 before E5, or E5 gets credit for Laravel's work.

Nothing in Rust 1.99 to 1.100 shortens the compile of generic code by itself.

#### 3.5 Frontend

- **Inertia:** we lock 3.11.0, the latest. Its `3.x` branch has no change since. We use live props in both editions and send JSON through Inertia's own `http`. Nothing to do.
- **`inertia-laravel-rust`** is still 0.1.2.
- **React starter kit:** no change in its React code since our last comparison at `50a9f6c`. There is no starter kit for Rust or Go.
- **Skeletons:** `@inertiajs/react ^3.11.0`, our floor already, and `ssr.noExternal` for the production SSR build. Our server rendering page shows a host's own entry (`docs/rust/deployment/server-rendering.md:90`) and doesn't mention `noExternal`: say it there.
- **`INERTIA_DEVTOOLS_HOSTS`** is new in both. One line in the development guide.

### 4. Use in the demo and the docs

- The Rust Forge already runs on mimalloc, which the skeleton uses too.
- Upgrade guide: name Laravel's own agent skill, `upgrading-laravel-rust`, and the order of the two guides.
- A Go guide for 0.4 in `docs/go/upgrade`, which holds only `index.md`. The `AttachTo` change is its first entry.
- The Laravel Cloud section (3.3) and the compatibility table (3.1).

### 5. Rejected

- `laravel-rust = ">=0.3, <0.5"` or `<1.0`: see 3.1.
- A pseudo-version of `0.x` in Halogen's `go.mod`: moves every host to an unreleased framework.
- Moving P55 to #1142: no OAuth, elicitation or tasks.
- Waiting for Laravel's localization: no activity since November.
- A custom job that polls crates.io: Dependabot does it.
- `cargo::unused_dependencies` (1.100) for cargo-machete: it doesn't check dev-dependencies.
- `[hints] mostly-unused`: still unstable.
- `AsyncFn` in the setters that take `Fn(..) -> BoxFuture`: stable Rust can't require its future to be `Send`.
- Rust 1.100's library additions: our minimum is 1.99, as Laravel's.
- A non-generic `*Panel`: D74 stands.
- React Compiler, which the starter kit uses: our notes keep it off for TanStack Table's issue 6677.
- `errors.AsType` and `strings.CutLast` sweeps: right, but they earn nothing in this release.

### 6. Order

| Lane | Tasks, in order | Files |
|---|---|---|
| **A. CI** | Fix the four faults of 1.3. `laravel-next.yml`. Dependabot. The Go skeleton job. Can start now, and should land before the port so that its result can be trusted | `.github/**` |
| **B. Versions** | `=` pins now. On the tag: 1.5's manifests, locks and `go.sum` | `rust/Cargo.toml`, `rust/Cargo.lock`, `rust/halogen*/Cargo.toml`, `go/**/go.mod`, `go/**/go.sum` |
| **C. Docs and records** | Both upgrade guides, compatibility, support policy, Cloud, D8, D20, U33, LG2, the skills | `docs/**`, `README.md`, `roadmap/**`, `rust/.agents/**`, `go/.agents/**` |
| **D. After the port** | `doc(alias)` with its compile-fail case | `rust/halogen/src/{form,table}/**`, `relation_manager.rs`, `rust/halogen-macros/tests/ui/**` |

The API ports of the other reports run beside A and C. B's second half waits for the tag, and D for the ports.

**Before 0.4.0:** all of A, B and C. **Later:** D can slip to a patch. The Go factory goes with E5. P57 on #1142 is checked at Y4, the confirmation key when #1214 ships, the AI SDK when #909 ships.

### Not confirmed

- The date of 0.4.0, and whether Wayfinder or #1142 gets in.
- How much breaks behind the first compile errors.
- Dependabot's reading of a 0.x minor.
- Whether Cloud keeps files that a build command writes to `bootstrap/ssr`, and whether its dashboard creates Go applications from the starter repository I read.
- The versions that Go packages require: pkg.go.dev counts 504 modules that import Laravel for Go, and I sampled about 40 through GitHub's search. Most are on v0.3.0.

Seen on the way: every Go browser shard failed in the same run and is ignored too (`e2e.yml:178`). The one log I read, PostgreSQL shard 1, has 40 failures, all screenshot differences.
