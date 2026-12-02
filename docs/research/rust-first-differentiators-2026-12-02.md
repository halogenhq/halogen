# Roadmap amendment: D23 Rust-first ideas (2026-12-02)

- **Status:** proposed. No files were modified.
- **Inputs:**
  - the critic review, whose verdicts are authoritative;
  - the four idea sets: A (durable work and realtime), B (typed core and performance), C (SPA UX), D (devtools and AI).
- **Extends:** `docs/roadmap/README.md`, `docs/roadmap/decisions.md` (D1–D23), `docs/research/filament-parity-2026-12-02.md` section 5.
- **Path shorthands:**
  - LR = `.claude/references/laravel-rust-framework/docs`;
  - REG = `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f`;
  - IN = `.claude/references/inertia` (3.11.0);
  - F5 / F6 = `.claude/references/filament-5.x` / `filament-6.x`;
  - RA = `.claude/references/react-admin`;
  - TT = `.claude/references/table`.
- **Verification:**
  - I re-checked these citations for this amendment: `crates/halogen/src/panel.rs:65-69,87`, `crates/halogen/src/routes.rs:37,45`, `crates/halogen-macros/src/resource.rs:358-364,404,726-750`, `REG/laravel-rust-queue-macros-0.1.4/src/queueable.rs:74-78`, `REG/laravel-rust-http-0.1.4/src/broadcast/channels.rs:77-84,463-477`, `IN/packages/core/src/response.ts:136-141`, `IN/packages/core/src/pusher.ts:1-12`, `REG/laravel-rust-database-0.1.4/src/model/relation.rs:121-123`, `REG/laravel-rust-database-0.1.4/src/db/builder.rs:620`, `REG/laravel-rust-core-0.1.4/src/context/values.rs:61`, `REG/laravel-rust-cache-0.1.4/src/cache.rs:528`, `REG/inertia-laravel-rust-0.1.1/src/props/mod.rs:317`, `REG/laravel-rust-http-0.1.4/src/http/request.rs:596`, `REG/laravel-rust-http-0.1.4/src/http/download.rs:71`, `LR/events.md:376-396`, `LR/models.md:1638-1642`, `LR/queries.md:475`, `LR/inertia.md:301-320`, `LR/middleware.md:451-454`, `F6/docs/09-advanced/06-security.md:516`, `F6/packages/actions/docs/12-export.md:7-10`, `F6/packages/tables/docs/01-overview.md:629-637`, `RA/docs/Realtime.md:15`.
  - Other citations come from the idea sets or the critic. Unverified claims are marked **(unverified)**.

---

## 1. What sets Halogen apart

Each point is something Filament, React-Admin or Refine can't do the same way, because Halogen's stack is different.

1. **Renames fail `cargo check`, not production.** Columns are already typed constants. With this amendment, actions (§3.5), relations (S5 and D21), test input (T10.4) and plugin config (P18) are typed too. Filament identifies actions by string in code and tests (`F5/packages/actions/src/Testing/TestsActions.php:84`). Halogen catches a renamed action, an ability on the wrong record type or a mistyped modal input at compile time.

2. **No silent lost updates, and an audit trail that can't drift from the data.**
   - The record is re-read with `lock_for_update` inside the P22 transaction (`REG/laravel-rust-database-0.1.4/src/db/builder.rs:620`), and a stale save gets a per-field merge.
   - Typed write events are dispatched to `#[listener(at_dispatch)]` listeners, so they commit or roll back with the write (`LR/events.md:376-396`).
   - Filament silently keeps the last write. React-Admin sells locks and realtime in its Enterprise Edition (`RA/docs/Realtime.md:15`).

3. **Nothing to set up by default, durable work when you need it.**
   - CSV export streams from a cursor through `Download::try_stream` (`REG/laravel-rust-http-0.1.4/src/http/download.rs:71`), with no worker, batch table or notification.
   - Filament needs job batches, database notifications and its own export tables before export works at all (`F6/packages/actions/docs/12-export.md:7-10`).
   - Queued and durable paths are generated per resource in the host crate (`queueable.rs:74-78`), so the `halogen` crate stays driver-free.

4. **Realtime needs no app code.**
   - Panel writes broadcast a Halogen-owned, IDs-only event after commit.
   - Each page's `records` prop is an Inertia live prop that re-runs the policy-scoped query for each user (`REG/laravel-rust-http-0.1.4/src/inertia/mod.rs:596,635`). The transport is Inertia's Pusher-protocol client (`IN/packages/core/src/pusher.ts`), with no Echo.
   - Filament 6 can only poll (`F6/packages/tables/docs/01-overview.md:629-637`).

5. **It behaves like a real SPA.** Halogen uses Inertia 3 primitives that a Livewire round trip can't offer:
   - prefetch with resource-tagged invalidation (`IN/packages/core/src/response.ts:136-141`);
   - native optimistic visits (`IN/packages/core/src/router.ts:102`);
   - `optional` plus `<WhenVisible>` lazy sections (`LR/inertia.md:301-320`);
   - Precognition (`IN/packages/react/package.json:94`);
   - remembered drafts in encrypted history.

6. **Security and accessibility are enforced by the code, not by audits.**
   - Projection is a generated row struct, so an undeclared column can't reach the browser.
   - The script CSP is strict, with a nonce, `strict-dynamic` and no `unsafe-eval`. Filament must keep `'unsafe-eval'` and has no strict `style-src` (`F6/docs/09-advanced/06-security.md:516`).
   - Builder types require labels and alt text.

7. **The schema contract and plugin compatibility are checked in CI.**
   - A frozen fixture corpus per schema version is rendered by Vitest with axe, which proves that the renderer accepts schema N-1.
   - Typed plugins fail at boot with a named error, which delivers D2's "plugins don't break across majors".

8. **Single binary, no Node, ready for coding agents.**
   - The panel ships in the crate (`crates/halogen/src/panel.rs:11`).
   - A bundled agent skill translates Filament PHP into Halogen Rust, and its examples compile, as the framework's own skill does (`REG/laravel-rust-0.1.4/docs/development.md:156-190`).

---

## 2. Accepted ideas: new tasks and new phases

The numbers (#1–#37) are the critic's merged item numbers. Rewrites of existing task text are in §3. This section has only new tasks and new phases.

**Packaging rule.** must-v1 items are added to phases that are already in the gate. should-v1 items go into new 1.x phases (P39–P42) or existing 1.x phases (P26, P38), so the gate doesn't grow through mixed-priority phases. Priorities are exactly the critic's.

### 2.1 must-v1 at a glance

| # | Item | Lands in | Effort | Freeze-critical |
|---|---|---|---|---|
| 1 | Stale-write protection | P22 new T22.4 | 3 d | yes |
| 2 | Typed write-event contract with the actor | P22 new T22.5, P18 | 2.5 d | yes |
| 3 | Streamed CSV export by default | P17 (§3.9) | 2 d (P17 shrinks) | no |
| 4 | Actions as typed items | P8 T8.1/T8.4/T8.5, P10 T10.3 (§3.5) | +2 d | yes |
| 5 | D21 spike, then relation-typed overloads | new S5 spike; P24/P9/P25/P28/P32 (§3.12) | 0.5 + 2 d | yes |
| 6 | Boot-time panel validation | P36 new T36.4 | 1 d | no (can slip) |
| 7 | Cross-language schema corpus and N-1 gate | P18 T18.2, T36.2 | 2.5 d | no |
| 8 | Typed test input `FormData<M>` | P10 new T10.4 | 1 d | no |
| 9 | Typed plugin API | P18 T18.1 (§3.10) | 2 d | no |
| 10 | Bundled agent skill and version-matched docs | P19 T19.2, T36.3 | 1.5 d | no (can slip) |
| 11 | Resource-tagged prefetch and invalidation | R2.3, T22.3 (§3.3, §3.4) | 1 d | no (can slip) |
| 12 | Strict script CSP | T36.3 (§3.17) | 1.5 d | no (can slip) |
| 13 | Wizard steps over Precognition | P29 T29.3 (§3.15) | about 0 net | no |
| 14 | Lazy relation managers and sections | P9, P33 (§3.7) | 0.5 d | no |
| 15 | Typed trend and stat aggregates | P11 (§3.8) | 2 d inside P11 | no |
| 16 | A11y requirements in builder types | P35 new T35.3, P8 T8.3 | 1.5 d | no (can slip) |
| 17 | Theme from a cookie, with no flash | T23.2/T23.3 (§3.11) | 1 d | no (can slip) |
| 18 | Projection as a generated row struct | R1.1 (§3.2) | about 0.5 d | yes |
| 19 | Reserve the `live` and `queued` schema keys | R2.1 (§3.3) | 0.5 d | yes |

### 2.2 S5: Typed relations spike (new, must-v1)

- **Status:** todo
- **Effort:** 0.5 d
- **Depends on:** R2
- **Runs:** alongside R3 and R4, before wave C
- **Priority:** must-v1 (freeze-critical)
- **Goal:** decide D21 before P24, P9, P25, P28 and P32 ship two forms (§3.12).

| Task | Scope | Owns | Status |
|---|---|---|---|
| S5.1 | Name `laravel::model::Relation<M>` and `R::Related` in generic, driver-free Halogen code (`REG/laravel-rust-database-0.1.4/src/model/relation.rs:121-123`), using only public items. Don't use `__relation` (`relation.rs:205`) or any `#[doc(hidden)]` item (AGENTS.md rule). Prototype three things:<br>- `TextColumn::count(Post::comments)`;<br>- `RelationManager::new(User::posts)`;<br>- `SelectFilter::relationship(Post::user, User::name)`, where `User::name` must be a column of `R::Related`.<br>Look up the related resource by the related model, not by the foreign-key string. The foreign-key name isn't public, so the foreign-key form stays wherever a column is written. | `docs/spike/s5-typed-relations.md` (new), `docs/spike/s5/**` (throwaway crate) | todo |

**Acceptance**
- A trybuild pass case compiles each of the three forms against demo models.
- A fail case (a title column on the wrong model) gives a spanned error.
- If the spike fails, the write-up says why, D21 keeps the foreign-key form, and T24.1 and T32.2 are rewritten to it (§3.12).

### 2.3 P22 additions (must-v1)

P22's effort goes from 6 d to 11.5 d. Both tasks run after T22.1, because they need the transaction.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T22.4 | **Stale-write protection (#1, D24).** See the T22.4 notes below. | `crates/halogen-macros/src/{resource,args}.rs`, `crates/halogen/src/http/handlers/resources.rs`, `crates/halogen-schema/src/components/conflict.rs` (new), `packages/react/src/components/{resource-form,conflict-dialog}.tsx` (dialog new) | todo |
| T22.5 | **Write events and the actor (#2, D25).** See the T22.5 notes below. | `crates/halogen/src/events.rs` (new), `crates/halogen/src/lib.rs`, `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/http/middleware/authenticate.rs` | todo |

**T22.4 notes**
- **The version token**, carried by the edit and View `record` and by inline-edit payloads, is:
  - an integer `version` column if the model has one;
  - otherwise `updated_at`, which laravel-rust maintains;
  - otherwise a hash of the projected form columns.
- Override with `#[halogen::resource(.., version = Post::lock_version)]` and opt out with `without_version_check`.
- **The check:** `update` re-reads the row with `lock_for_update` (`REG/laravel-rust-database-0.1.4/src/db/builder.rs:620`) inside the T22.1 transaction and compares versions.
- **On a mismatch:**
  - nothing is written;
  - the response is `Redirect::back()` with a typed `conflict` flash `{ theirs: { field: value }, version }`, limited to projected, policy-visible fields;
  - never 409 or 423: Inertia treats 409 as a version or location conflict, and any other non-Inertia status opens its error modal.
- **React** does a three-way merge in the R4 store, comparing base (the `useForm` defaults), mine and theirs:
  - fields only the other user changed are adopted silently;
  - fields both users changed open a shadcn dialog with "keep mine" or "take theirs" per field;
  - the resubmit carries the new version.
- **Documented limit:** the hash fallback misses changes to unprojected columns.

**T22.5 notes**
- **Events:** `halogen::events::{RecordCreated, RecordUpdated, RecordDeleted, ActionRan, BulkActionRan}`. They are non-generic so plugins can listen to them. Each carries:
  - `panel`, `resource` (the slug), `key` and `actor` (the key);
  - `changes: Vec<FieldChange { field, old, new }>`, limited to projected, policy-visible fields.
- **Masking:** `PasswordHash` and `Encrypted<T>` values are masked by type (paths cited by idea set B, **unverified** here).
- **Dispatch:** inside the P22 transaction, so `#[listener(at_dispatch)]` listeners commit or roll back with the write (`LR/events.md:376-396`).
- **Actor:** `Authenticate` calls `context::add_hidden("halogen.actor", key)` (`REG/laravel-rust-core-0.1.4/src/context/values.rs:61`), so jobs and workflows started from hooks inherit it.
- **Instance writes stay the only write path.** Bulk query writes, `insert` and `upsert` fire no events (`LR/models.md:1638-1642`). `destroy_many` already writes per instance (`crates/halogen-macros/src/resource.rs:726-750`).
- **Precondition:** the P22 check that model events inside `db::transaction` use the transaction connection.
- **Paid plugin boundary:** timeline UI and storage stay in the paid audit plugin (commercial #4, D34).

**Acceptance (added to P22)**
- **Conflicting saves:** two sessions edit the same post. The second save writes nothing and returns `back()` with a `conflict` flash (feature test). The response status is never 409 or 423.
- **Merge:** non-overlapping changes merge with no dialog (Vitest), and overlapping changes open the dialog (E2E).
- **Projection:** a column outside the projection never appears in `theirs` (feature test).
- **Hash fallback:** a model without `updated_at` uses the projection hash (unit test).
- **Rollback:** a demo `at_dispatch` listener writes an audit row, and a failing `after_save` rolls back both the write and the row.
- **Masking and context:** a password change is masked in `changes`. A job dispatched from `after_save` sees `halogen.actor` in its context.

### 2.4 Other new must-v1 tasks in existing phases

| Phase / Task | Scope | Owns | Effort |
|---|---|---|---|
| **P10 T10.4** (#8) | Typed test input. `FormData::<Post>::new().set(Post::title, "Hi").set(Post::published, true)`, with `set<C: ModelColumn<Post>>(col, v: <C::Value as FormValue>::Input)` (`crates/halogen/src/model_column.rs`, `crates/halogen/src/form/input.rs`). `store`, `update` and `call_action` take `FormData<M>` instead of `impl Serialize`. Raw JSON stays only for negative tests, as `store_raw`. | `crates/halogen/src/testing/{form_data.rs (new), panel.rs}` | 1 d |
| **P18 T18.1** (#9) | Typed plugin API. Spec text is in §3.10. | `crates/halogen/src/plugin.rs` (new), `crates/halogen/src/panel.rs`, `crates/halogen/src/testing/plugin.rs` (new) | 2 d |
| **P18 T18.2** (#7, D31) | Schema corpus and N-1 gate. See the P18 T18.2 notes below. | `crates/halogen-schema/fixtures/components/**`, `crates/halogen-schema/src/corpus.rs` (new, test-only), `packages/react/src/corpus.test.tsx` (new) | 2.5 d |
| **P19 T19.2** (#10) | Agent skill and version-matched docs. See the P19 T19.2 notes below. | `crates/halogen/docs/**`, `crates/halogen/Cargo.toml` (`include`), `crates/halogen/resources/agents/halogen/**` (new), `crates/halogen/src/console/install.rs` | 1.5 d |
| **P35 T35.3** (#16) | A11y requirements in builder types. See the P35 T35.3 notes below. | `crates/halogen/src/table/columns/image_column.rs`, `crates/halogen/src/infolist/entries/image_entry.rs`, `crates/halogen/src/action/**`, `crates/halogen/src/panel.rs` (boot check), `packages/react/src/components/{live-region.tsx (new), ui/dialog.tsx}` | 1.5 d |
| **P36 T36.4** (#6) | Boot-time panel validation. See the P36 T36.4 notes below. | `crates/halogen/src/panel.rs`, `crates/halogen/src/boot.rs` (new), `crates/halogen-macros/src/resource.rs` (assertions to errors), `crates/halogen/src/testing/boot.rs` (new), `crates/halogen/src/console/install.rs` | 1 d |

**P18 T18.2 notes**
- **Fixtures:** a Rust test generates `crates/halogen-schema/fixtures/components/v{VERSION}/*.json` from the real builders, covering every built-in component, layout and action in each of its states. It extends the pattern of `crates/halogen-schema/fixtures/expr-cases.json`.
- **Vitest** renders each fixture through `FormRenderer`, `DataTable` and entries. A render fails on any `UnknownComponent`, any console error, or any axe violation.
- **Frozen corpus:** once v1 ships, `v1/` is frozen and a later renderer must still render it. This settles P18's open "accepts v N-1" question in favour of yes.
- **Proptest:** cases for `Expr` are appended to `fixtures/expr-cases.json`.

**P19 T19.2 notes**
- **Bundled docs:** the halogen crate ships its Markdown docs (`include = ["/docs"]`).
- **Install flag:** `halogen:install --agents` writes `.agents/skills/halogen/SKILL.md` and a `docs-path.sh` that resolves docs for the locked halogen version. This mirrors `REG/laravel-rust-0.1.4/docs/development.md:156-190`.
- **Translation table:** the skill translates Filament PHP into Halogen:

| Filament | Halogen |
|---|---|
| `make()` | `new()` |
| string columns | `Post::title` |
| `form()` / `->form()` | `schema()` |
| `actions()` | `record_actions` |
| `callAction('x')` | `call_action::<X>()` |

- **Compiled examples:** every code sample in the skill is a doctest.

**P35 T35.3 notes**
- **Required names:** `Action::icon_button()` needs a label or tooltip.
- **Images:** `ImageColumn` and `ImageEntry` need either `alt(..)` or `decorative()`.
- **Empty labels** fail at boot, naming the resource and the field.
- **Announcements:** optimistic rollbacks and undo or restore results go to a polite live region.
- **Focus:** it returns to the trigger after a modal or slide-over closes, and moves to the next row or the caption after a delete.

**P36 T36.4 notes**
- **One report:** `Panel` registration collects every problem and fails once with a single report.
- **The checks:**
  - duplicate slugs (today the first match wins: `crates/halogen/src/panel.rs:65-69`);
  - slugs that collide with panel routes such as `login` and `logout` (`crates/halogen/src/routes.rs:37` against `:45`);
  - relationship fields or filters whose related model has no resource (today they silently render no options: `panel.rs:87`);
  - the existing `new()` panics (unique, required, cursor sort, regex).
- **Test helper:** `halogen::testing::assert_panel_boots()`, and `halogen:install` emits a `panel_boots` test.

**Acceptance (these tasks)**
- **T10.4:** a wrong value type, or a column of another model, fails to compile (trybuild).
- **T18.2:**
  - deleting a renderer, or renaming a schema key without an alias, fails Vitest on the corpus;
  - the `v1/` corpus is read-only in CI (a checksum test).
- **T19.2:** the skill's doctests pass, and `halogen:install --agents` writes the skill.
- **T35.3:**
  - `ImageColumn::new(Post::cover)` with neither `alt` nor `decorative` fails to compile, or fails at boot if typestate is too heavy (decide in T35.3);
  - axe is clean on the corpus.
- **T36.4:** two resources with the slug `posts` produce a single boot error that names both.

### 2.5 P39: Durable background work (new, should-v1, 1.x)

- **Status:** todo
- **Effort:** 6.5 d
- **Depends on:** P8 (typed actions), P13, P17
- **Optional:** P38 T38.1, for progress pushed over a live prop; `usePoll` is the fallback.
- **Priority:** should-v1
- **Goal:** long bulk actions and imports run off the request, are authorized for each record, and are durable. All of it uses public framework APIs only.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T39.1 | **Queued actions and bulk actions (#22).** See the T39.1 notes below. | `crates/halogen-macros/src/{resource,action}.rs`, `crates/halogen/src/action/queued.rs` (new), `packages/react/src/components/action-progress.tsx` (new) | todo |
| T39.2 | **Durable imports on a host-generated workflow (#23).** See the T39.2 notes below. | `crates/halogen-macros/src/import.rs` (new), `crates/halogen/src/import/workflow.rs` (new) | todo |
| T39.3 | **Fake assertions (#35, D35).** `assert_action_queued::<Publish>()` and `assert_bulk_batch(n)` over `queue::fake()`, and `run_import_workflow(..)` over the workflow test helpers. | `crates/halogen/src/testing/queue.rs` (new) | todo |

**T39.1 notes**
- **Opt-in:** `BulkAction::queued()` and `Action::queued()`. Synchronous stays the default, capped by D12.
- **Generated jobs:** the macro generates one job per resource, because a `Queueable` can't be generic (`REG/laravel-rust-queue-macros-0.1.4/src/queueable.rs:74-78`).
- **Selection:** the selected keys are frozen at dispatch.
- **Chunks** run as a `queue::batch`, and each chunk re-authorizes every record.
- **Progress** comes from `find_batch`, and cancel uses `cancel_batch` (`REG/laravel-rust-queue-0.1.4/src/queue/batch.rs:498,520`).
- **Outcome:** a `BulkOutcome` notification is sent through P13, and `BulkActionRan` is dispatched.
- **Input:** the action `Input` is `Serialize + DeserializeOwned` (§3.5).
- **Schema:** the `queued` key was reserved in R2.1.

**T39.2 notes**
- **Workflow steps:**
  - plan: count the rows and split them into chunks;
  - fan out with `queue::batch`, then wait with a single `run.wait_for` per batch, because an inbox fails after 1,000 reads (`LR/workflows.md:861`);
  - finalize.
- **Run options:** `.unique("halogen.import.{user}.{slug}")` and `.purge_when_finished()`; cancel uses `workflow::cancel`.
- **Retry:** retrying from the failed step in the panel waits for U9. Until then, retry is documented as the framework's CLI command.

**Acceptance**
- **Queued bulk action:** on 10k records it returns at once, and the progress toast reaches 100%. One denied record is counted as skipped. Cancel stops the remaining chunks.
- **Resumed import:** an import whose worker is killed mid-run resumes from the pending batch, not from row 1 (workflow test helper).
- **Test kit:** each new path has its assertion helper.

### 2.6 P40: Large-table search and counts (new, should-v1, 1.x)

- **Status:** todo
- **Effort:** 6 d
- **Depends on:** P24, P25, P22 (query hook). T40.2 also feeds P12.
- **Priority:** should-v1
- **Goal:** search and pagination stay fast at tens of millions of rows. Today's search ORs `LIKE '%x%'` across columns, which can't use an index (`crates/halogen-macros/src/resource.rs:314-327`). Every page also runs `COUNT(*)`.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T40.1 | **Full-text search (#24).** See the T40.1 notes below. | `crates/halogen-macros/src/resource.rs` (`filtered`), `crates/halogen/src/table/search.rs` (new) | todo |
| T40.2 | **Search-engine mode (#25).** See the T40.2 notes below. | `crates/halogen/src/table/search.rs`, `crates/halogen-macros/src/resource.rs`, `packages/react/src/components/data-table.tsx` | todo |
| T40.3 | **`Count::Capped(n)` (#26).** See the T40.3 notes below. | `crates/halogen-macros/src/resource.rs` (`paginate`), `crates/halogen/src/table/count.rs` (new), `packages/react/src/components/data-table-pagination.tsx` | todo |

**T40.1 notes**
- **API:** `Table::search_mode(SearchMode::FullText)` through `db::search(columns, terms)`.
- **Ordering:** by relevance when the user hasn't chosen a sort.
- **Engines:** Postgres, MySQL and MariaDB only, not SQLite (`LR/queries.md:475`). The schema says when the mode isn't available.

**T40.2 notes**
- **API:** `SearchMode::Engine`, available when `M: laravel::search::Searchable`.
- **Query:** `Post::search(q).keys()` is capped at N and intersected with the policy-scoped `filtered()` query.
- **Approximate results:** totals are labelled approximate, and past the cap the UI says "Refine your search".
- **Packaging:** behind a Halogen cargo feature, with code generated in the host. Filament has no Scout integration (`F6/packages/tables/docs/01-overview.md:726-742`).

**T40.3 notes**
- **API:** `Table::count_strategy(Count::Exact | Count::Capped(10_000) | Count::None)`.
- **Capped:** a key-only `LIMIT cap+1` probe, built with `Paginator::new` (`REG/laravel-rust-database-0.1.4/src/pagination/mod.rs:232`). The UI shows "10,000+".
- **None** maps to simple pagination.
- **Probe semantics are unverified,** so prototype them on Postgres and SQLite first.

**Acceptance**
- **FullText:** a demo `EXPLAIN` on Postgres shows the index is used.
- **Engine mode** (database engine) never returns a record outside the `query` scope (feature test).
- **Capped:** the count query on the 1M-row bench table is bounded (P38 bench harness), and the page shows "10,000+".

### 2.7 P41: Operability and developer kit (new, should-v1, 1.x)

- **Status:** todo
- **Effort:** 9.5 d
- **Depends on:** P36, P18
- **Priority:** should-v1
- **Goal:** catch the panel that works at 10k rows and times out at 5M, let operators explain latency and 403s, and give each resource test coverage from day one.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T41.1 | **`halogen:doctor` (#27).** See the T41.1 notes below. | `crates/halogen/src/console/doctor.rs` (new), `crates/halogen-macros/src/resource.rs` (generated `doctor` fn) | todo |
| T41.2 | **Tracing child spans (#28).** Spans `halogen.authorize`, `halogen.validate`, `halogen.write` and `halogen.query`, with the attributes `halogen.resource` and `halogen.action`. Record values are never attached. Static per-resource routes are rejected (§2.10). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/http/handlers/**` | todo |
| T41.3 | **Precompressed embedded assets (#29).** See the T41.3 notes below. | `packages/react/package.json` (build step), `crates/halogen/src/routes.rs`, `crates/halogen/src/http/handlers/assets.rs` (new), `crates/halogen/dist/**` | todo |
| T41.4 | **Schema snapshot per role (#36).** `assert_schema_snapshot::<PostResource>(&user)` writes `tests/snapshots/<slug>.<role>.json`. It rewrites the file and fails on a mismatch, the pattern already used in `crates/halogen-schema/src/typescript.rs`. Redaction rules are documented: CSRF, timestamps, host URLs and secrets. | `crates/halogen/src/testing/snapshot.rs` (new) | todo |
| T41.5 | **Smoke tests and `make:halogen-resource --all` (#37).** See the T41.5 notes below. | `crates/halogen/src/console/{make_resource,model}.rs`, `crates/halogen/src/testing/smoke.rs` (new), `crates/halogen/src/console/stub.rs` | todo |

**T41.1 notes**
- **Database checks** use `schema().columns/indexes/foreign_keys` (`LR/schema.md:504`, "Inspecting the schema") and report:
  - missing columns;
  - nullability mismatches;
  - `.unique()` with no unique index;
  - unindexed foreign keys, sort columns and search columns.
- **Policy inventory:** a matrix of ability to policy function, for each resource.
- **Unsafe-default lints:**
  - `any_user` or an allow-all `view_panel` outside `local`;
  - `without_projection`;
  - history encryption turned off.
- **Advisory by default,** with non-zero exit only under `--strict`.
- **Scope of comparison:** presence, nullability and indexes only, because type names differ per engine.
- **Driver-free:** database code lives in host-generated code.

**T41.3 notes**
- **Measure first.** The framework's asset route has no `Content-Encoding` negotiation (`REG/laravel-rust-http-0.1.4/src/routing/assets.rs`), but a host can already add `layer(CompressionLayer::new())` (`LR/middleware.md:451-454`). If that layer already covers embedded assets, close the task with documentation only.
- **Otherwise:**
  - build `.br` and `.gz` in Halogen's own repo, with no Node in the host;
  - serve them through a Halogen asset route that keeps `?id=` versioning and sends `Vary: Accept-Encoding`;
  - file upstream ask U12.

**T41.5 notes**
- **`assert_resource_smoke::<PostResource>(&admin, PostFactory::new())`:**
  - visits index, create and edit;
  - stores and updates;
  - sorts by every sortable column and applies every filter;
  - deletes;
  - repeats each ability with a denied user and expects 403.
- **`make:halogen-resource --all`** scaffolds every `#[model]` that has no resource yet.
- **Inference with syn:**
  - enums become `Select` and badges;
  - `#[belongs_to]` becomes a relationship select;
  - `has_many` becomes a relation-manager stub;
  - `PasswordHash` becomes `password().revealable()`.
- **Generated tests:** each scaffolded resource gets a smoke test and a snapshot test.
- **Later:** `halogen:sync` (§2.10).

**Acceptance**
- **doctor** flags the demo's unindexed `posts.user_id` on a fixture migration.
- **Spans** appear in a `tracing` test subscriber with `halogen.resource = "posts"`.
- **Snapshots:** adding a field visible to admins changes only `posts.admin.json`.
- **`--all`** scaffolds the demo models with passing smoke tests.

### 2.8 P42: SPA speed and power-user UX (new, should-v1, 1.x)

- **Status:** todo
- **Effort:** 8 d
- **Depends on:** R4, P22, P23, P8, P24, P35
- **Priority:** should-v1
- **Goal:** fast navigation, no lost drafts, and keyboard-first triage, using Inertia 3 primitives (D33).

| Task | Scope | Owns | Status |
|---|---|---|---|
| T42.1 | **Draft recovery (#31).** See the T42.1 notes below. | `packages/react/src/components/resource-form.tsx`, `packages/react/src/lib/remember.ts` (new) | todo |
| T42.2 | **Instant Create (#32).** The Create button is `<Link component="Halogen/Resources/Create" pageProps={(p) => ({ resource: p.resource })}>`, rendered from the `once` schema prop (R2.2; `IN/packages/core/src/router.ts:345-363,658-670`). Seeding the Edit page from row data comes later, because the inputs could be replaced while the user types. | `packages/react/src/pages/Resources/Index.tsx`, `packages/react/src/components/data-table.tsx` | todo |
| T42.3 | **Typed key bindings (#33a).** See the T42.3 notes below. | `crates/halogen/src/action/key_binding.rs` (new), `crates/halogen-schema/src/components/key_binding.rs` (new), `packages/react/src/hooks/use-key-bindings.ts` (new), `packages/react/src/components/shortcut-sheet.tsx` (new) | todo |
| T42.4 | **Navigation command palette (#33b).** See the T42.4 notes below. | `packages/react/src/components/command-palette.tsx` (new), `packages/react/src/layouts/app-layout.tsx` | todo |
| T42.5 | **Column manager (#34).** Column order, pinning, sizing and density, using TanStack v9 features (`TT/packages/table-core/src/features/{column-ordering,column-pinning,column-sizing}`). The state is stored in localStorage per panel and resource (D22, try/catch), and unknown keys are dropped on load. Named saved views stay in the paid "Advanced tables" plugin (commercial #2, D34). | `packages/react/src/components/{data-table,column-manager}.tsx` (manager new) | todo |

**T42.1 notes**
- **Remembered form:** `useForm(\`halogen:${slug}:${key ?? 'new'}\`, ..)` with a `rememberKey` (`IN/packages/react/src/useForm.ts:108-131`).
- **Excluded fields:** `dontRemember` is derived from the schema for password, file and secret fields.
- **Clearing:** a draft is discarded after a save and when the record's version changes (T22.4).
- **Network failures:** `onNetworkError` keeps the form, and the save retries once on the `online` event. This is safe because writes are version-guarded.
- **Restored drafts** show a "Restored unsaved changes · Discard" bar.
- **Safety:** drafts live in encrypted history (D12).

**T42.3 notes**
- **API:** `Action::key_bindings([KeyBinding::primary(Key::S)])` is serialized as `keyBindings`.
- **Boot check:** conflicts on one page fail at boot, naming both actions.
- **Shortcut sheet** opens on `?`, rendered with the shadcn `Kbd` component.
- **WCAG 2.1.4:** single-key shortcuts can be turned off per user.
- **Implementation:** an in-house hook, not `@tanstack/react-hotkeys`, which is pre-1.0.

**T42.4 notes**
- **Opens on** cmd+K or ctrl+K, using shadcn `Command` (cmdk 1.1.1, last published 2025-08-27).
- **Contents:**
  - navigation items, already filtered by policy;
  - "Create {Model}" wherever `canCreate` holds;
  - header actions that declare key bindings;
  - recently visited records, as titles and keys only, in localStorage and cleared on logout.
- **Record search** stays in P12.

**Acceptance**
- **Drafts:** a reload during data entry restores the draft, but never a password field (E2E).
- **Instant Create:** the empty form paints before the response arrives (E2E with a throttled network).
- **Key bindings:** a conflicting binding fails at boot.
- **Palette:** it hides resources the user can't list.
- **Column manager:** the layout survives a reload, and a removed column doesn't crash it.

### 2.9 should-v1 additions to existing 1.x phases

| Phase | Addition | Effort |
|---|---|---|
| **P38** | The realtime foundation, reshaped (#20); the full rewrite is in §3.18. New **T38.3**, presence and the "someone else saved" banner (#21), is in the T38.3 notes below. | +5 d (4 d → 9 d) |
| **P26** | Native Inertia optimistic updates (#30): the T26.1 rewrite in §3.14. | about 0 net (replaces hand-rolled rollback) |
| **P10** | The rule that each async feature ships its fake assertion (#35, D35). | 0.5 d per feature |

**P38 T38.3 notes**
- **Presence:** the channel `halogen.{panel}.{slug}.{key}` is authorized by `view`. Its member data is `{ id, name, avatarUrl }` from `PanelUser`.
- **Banner:** when `RecordsChanged` arrives for a dirty form, a banner reads "Bob saved this · Review changes" and opens the T22.4 merge dialog.
- **Locks** are deferred.

### 2.10 Recorded but not scheduled

**Later (backlog):**
- undo through server-issued inverse patches (needs #1 and #22);
- scheduled actions;
- approval-gated maker-checker actions (keep the action `Input` serializable so this stays possible);
- record locks;
- an operations console (waits for U9–U11);
- a feature-flags management page (could be a plugin);
- semantic and hybrid search;
- infinite, virtualized tables;
- concurrent request fan-out (only if the T38.2 benchmarks show sequential queries dominate);
- the resource contract as JSON Schema;
- the MCP gateway and agent tokens (D34);
- a devtools inspector;
- docs generated from builders and Markdown negotiation;
- OpenAPI and a JSON API;
- an AI query bar;
- `halogen:sync`;
- brand-color derivation with a contrast check (the `palette` 0.7.7 Oklch API is **unverified**).

**Rejected:**

| Idea | Reason |
|---|---|
| WASM shared evaluator | The corpus (#7) already fixes drift between the two evaluators. |
| Client-delayed undoable deletes | The delete is lost when the tab closes. The P37 restore toast covers the case. |
| A separate feature-flag gating API | Ship a recipe instead: policies can already call `feature::active`. |
| Static per-resource routes | The span attribute (T41.2) gives the same observability. |
| Upstream U14 (package channel registration) | Already supported (`channels.rs:77-84`). |

---

## 3. Changes to existing roadmap items (exact spec edits)

### 3.1 `docs/roadmap/decisions.md`: rewrite D21 and D11, amend D22 and D12

**D21: replace the body with:**

> Reads use the relation-typed form: `TextColumn::count(Post::comments)`, `RelationManager::new(User::posts)`, `SelectFilter::relationship(Post::user, User::name)` and `Repeater::has_many(Post::comments)`. These are bounded on the public `laravel::model::Relation<M>` and `R::Related` (`REG/laravel-rust-database-0.1.4/src/model/relation.rs:121-123`), as verified in S5 (`docs/spike/s5-typed-relations.md`). Written columns keep the foreign-key form `Select::relationship(Post::user_id, User::name)`, because the foreign-key name of a relation is internal (`__relation`). If S5 fails, the foreign-key form applies everywhere.

**D11: add this sentence:**

> Projection is a generated `#[derive(Serialize)]` row struct per page (index, edit, view), not a runtime map, so an undeclared column can't be serialized.

**D22: add this sentence:**

> Column order, pinning, sizing and density are per-viewer layout and live in `localStorage`. Named saved views are not in core (D34).

**D12: add this bullet:**

> - a strict script CSP: a per-request nonce, `'strict-dynamic'`, and no `'unsafe-eval'` (D30).

### 3.2 `docs/roadmap/phases/r1-security-defaults.md`, R1.1 (#18)

Replace:

> It builds a `Map<String, Value>` from typed getters instead of `to_value(model)`

with:

> It generates a `#[derive(Serialize)]` row struct per page (`PostIndexRow`, `PostEditRecord` and later `PostViewRecord`). The struct's fields are the route key, the title and the declared columns. It replaces `to_value(record)` (`crates/halogen-macros/src/resource.rs:404`). An undeclared column can't leak, because it isn't a field. Relationship and aggregate columns (T24.1) are owned fields.

Add to the R1 acceptance:

> A unit test serializes a generated row and finds exactly the declared keys.

### 3.3 `docs/roadmap/phases/r2-schema-contract.md` (#19, #11)

R2.1: append a bullet.

> - Reserved keys, optional and absent by default:
>   - `live` on `Table`, the record page, `NavigationItem.badge` and widgets;
>   - `queued` and `keyBindings` on `Action`;
>   - `version` on the edit and View `record`;
>   - the `conflict` flash type.

R2.3: append a bullet.

> - `lib/cache-tags.ts`: prefetched links carry `cacheTags: ['halogen:{slug}']`, and every mutation visit passes `invalidateCacheTags` for its resource. Today Inertia flushes only the URL it lands on (`IN/packages/core/src/response.ts:136-141`), so the sidebar's prefetch (`packages/react/src/components/nav-main.tsx:40`, 30 s default) would show a stale list after R4.4's redirect to edit.

R2.3 Owns: add `packages/react/src/lib/cache-tags.ts` (new).

Add to the R2 acceptance:

> After a save, visiting the list through a prefetched sidebar link shows the new row (E2E).

### 3.4 `docs/roadmap/phases/p22-resource-scoping-and-view-page.md`

- **Header:** effort `6 d` becomes `11.5 d`. The goal gains "stale-write protection and typed write events (D24, D25)".
- **T22.3:** append a bullet.

  > - Row links prefetch with tags `halogen:{slug}` and `halogen:{slug}:{key}` (`prefetch="click"` when `per_page > 50`). Handlers skip side effects when `request.prefetch()` is set (`REG/laravel-rust-http-0.1.4/src/http/request.rs:596`).

- **Rows:** add T22.4 and T22.5, with their acceptance criteria, as written in §2.3.

### 3.5 `docs/roadmap/phases/p8-actions.md` (#4, #16, D26)

- **Header:** effort becomes "about 10 d". Add a "Why not Filament's shape (D23)" line:

  > Filament identifies actions by string in code and tests (`F5/packages/actions/src/Testing/TestsActions.php:84`). Halogen's action ID becomes part of the wire contract at P18, so it is derived from a type.

- **T8.1:** replace the scope with:

  > - **A typed handler trait:**
  >
  >   ```rust
  >   pub struct Publish;
  >   impl halogen::Action<PostResource> for Publish {
  >       type Input = PublishInput; // #[derive(halogen::Input)], Serialize + DeserializeOwned
  >       fn definition() -> ActionDefinition { ActionDefinition::new().label("Publish").requires_confirmation() }
  >       async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> { PostPolicy::publish(user, post).await }
  >       async fn handle(post: &mut Post, user: &User, input: PublishInput) -> laravel::Result<ActionResult>;
  >   }
  >   ```
  >
  > - **The wire ID** is the kebab-case type name, produced by a small derive. A rename is visible in the schema snapshot.
  > - **Closures** (`.visible(|r| ..)`, `.disabled(|r| ..)`) stay builder methods on `ActionDefinition`.
  > - **URL-only actions** (T8.3) have no handler and no endpoint, so they use `UrlAction::new(label)`. Nothing that reaches the server is identified by a string.
  > - **The trait, not an attribute macro,** keeps the proc macro small.
  > - **Routes:** `http/handlers/action_runs.rs` (`store`) dispatches `ActionRan` (T22.5).
  > - **The handler** returns `ActionResult { notification, redirect }`, with the T22.3 typed URL.

- **T8.3:** append:

  > `.icon_button()` requires a label or tooltip (T35.3).

- **T8.4:** append:

  > `BulkAction<R>` uses the same trait, with `Input: Serialize + DeserializeOwned` so P39 can queue it. It dispatches `BulkActionRan`. The schema carries the `queued` key (reserved in R2.1), which is false in v1.

- **T8.5:** replace the last bullet with:

  > - `EditAction`, `ViewAction`, `DeleteAction` and `DeleteBulkAction` are types implementing the trait.
  > - Per-record availability is sent as `recordActions: { [key]: ActionId[] }`. Built-in IDs are a ts-rs union. Host IDs are `string` on the wire, because the prebuilt bundle can't know them, but Rust can't produce an ID that doesn't exist.

- **Acceptance:** add:

  > A test that calls `call_action::<Unpublish>()` for an action that doesn't exist fails to compile (trybuild).

### 3.6 `docs/roadmap/phases/p10-test-helpers.md`

- **T10.3:** replace `call_action`, `call_bulk_action`, `assert_record_action_visible`/`hidden` with:

  > `call_action::<Publish>(&post, PublishInput { .. })`, `call_bulk_action::<PublishSelected>(&keys, input)` and `assert_record_action_visible::<Publish>(&post)`/`hidden`

- **New row:** T10.4, as in §2.4.
- **New rule after the table:**

  > Every async feature ships a fake-based assertion in `halogen::testing`: `assert_write_event` with P22, `assert_record_broadcast` with P38 and `assert_bulk_batch` with P39 (D35).

### 3.7 `p9-relation-managers.md` T9.1 and `p33-infolists.md` (#14)

- **T9.1:** append:

  > Manager tables are sent as `inertia::optional(..)` (`REG/inertia-laravel-rust-0.1.1/src/props/mod.rs:317`) and rendered in `<WhenVisible>` with a Skeleton fallback (`LR/inertia.md:301-320`). Every partial reload re-checks the owner's authorization, the related resource's authorization and the `query` scope. `RelationManager::eager()` opts out. A deep link to a manager tab forces the load.

  The manager's own argument `relationship = User::posts` stays as it is, because it matches the rewritten D21.

- **P33 T33.1:** append:

  > `Section::lazy()` sends a section's entries as an `optional` prop inside `<WhenVisible>`.

### 3.8 P11 (parity doc section 5 P11 row; the spec is not yet written) (#15)

Add these bullets to the "Spec to include" list:

> - Typed aggregates: `Trend::count(Post::query(), Post::created_at).per(Interval::Day).last(30)` and `Stat::sum(Order::total)`, so a `sum` of a `String` column fails to compile. Date bucketing is checked on Postgres, MySQL and SQLite in CI.
> - Opt-in `.cache(fresh, stale)` through `cache::flexible` (`REG/laravel-rust-cache-0.1.4/src/cache.rs:528`). The cache key includes the widget, the validated filters and the user's scope.

### 3.9 P17 (README row, parity doc P17 row; the spec is not yet written) (#3, D27)

- **README phases row:** replace

  > | P17 | Import/export over queue batches | M4 | P13, P30 | todo |

  with:

  > | P17 | Import/export: streamed CSV export by default; queued XLSX export and import over batches | M4 | P22, P24 (T17.1); P13, P30 (T17.2–T17.3) | todo |

- **Spec tasks, when the spec is written:**

| Task | Scope |
|---|---|
| T17.1 | **Streamed CSV export.** See the T17.1 notes below. |
| T17.2 | `.queued()` for XLSX (rust_xlsxwriter 0.105.0, registry-verified) or for very large exports, over `queue::batch`. The download goes only to the initiator, through P13. |
| T17.3 | Import over batches: `create` or `update` is checked per row, rows are validated with the form's typed rules, and default `max_rows` and `chunk_size` apply. A failure CSV has formula protection. The workflow orchestration comes in P39 T39.2. |
| T17.4 | `make:halogen-exporter` and `make:halogen-importer`. |

**T17.1 notes**
- **The stream:** `ExportAction` streams `Download::try_stream` (`REG/laravel-rust-http-0.1.4/src/http/download.rs:71`) over `cursor()` on the policy-scoped `filtered()` query, with whitelisted search and filters.
- **Columns** default to the table's typed columns and formatting, and `ExportColumn` overrides are optional.
- **Formula-injection protection** stays on (D12).
- **Limits:**
  - a row cap (default 50k) and a timeout;
  - above the cap, or with `.queued()`, it falls back to T17.2;
  - panel access is re-checked before the first byte.

### 3.10 P18 (parity doc P18 row; the spec is not yet written) (#9, #7, #2, #19, D31, D32)

Replace

> `trait halogen::Plugin<U> { fn id(); fn register(panel) -> Panel<U> }`

with:

> `trait halogen::Plugin<U> { const ID: &'static str; type Config: laravel::config::Section; const SCHEMA: u32; fn register(&self, panel: Panel<U>, config: &Self::Config) -> Panel<U>; }`
>
> Boot fails, naming the plugin, on:
> - a schema version mismatch;
> - a duplicate ID;
> - a slug collision;
> - a component declared in Rust that has no renderer in the plugin's asset module manifest.
>
> `halogen::testing::assert_plugin_conforms::<P>()` boots the plugin in a test panel and checks its schema against the corpus rules.

Then append:

> - **T18.2:** the corpus and the N-1 gate (§2.4), which settle the "accepts v N-1" decision as yes (D31).
> - **The frozen contract** includes the T22.5 write events, and the reserved `live`, `queued`, `keyBindings`, `version` and `conflict` keys.

### 3.11 `p23-navigation-and-panel-shell.md` T23.2 and T23.3 (#17, D30)

- **T23.2:** keep the colors as `<style>` token overrides. Add:

  > Color derivation from one brand color is later (§2.10).

- **T23.3:** append:

  > - **Server-side theme:**
  >   - The user menu's Light/Dark/System choice is stored in an `appearance` cookie.
  >   - Halogen's own middleware, never `web()`, reads it and renders `<html class="dark" style="color-scheme:dark">` in `crates/halogen/resources/views/app.html`. This is the pattern in `.claude/references/react-starter-kit/app/Http/Middleware/HandleAppearance.php:19`.
  >   - next-themes is replaced by a small cookie-backed hook, which removes its inline script and therefore any need for a CSP nonce on it.

- **Owns:** add `crates/halogen/resources/views/app.html`, `crates/halogen/src/http/middleware/handle_appearance.rs` (new), `packages/react/src/hooks/use-appearance.ts` (new), and `packages/react/package.json` (remove next-themes).

### 3.12 Relation-typed specs after S5 (#5)

- **`p24-table-columns-and-search.md` T24.1:** replace

  > `TextColumn::relationship(Post::user_id, User::name)`, with the same FK form as `Select::relationship`; the relation-typed form is deferred until generic naming is verified.

  with:

  > `TextColumn::relationship(Post::user, User::name)` (relation-typed for reads, D21 as verified by S5).

  Keep `TextColumn::count(Post::comments)` as it is. It already contradicts the current D21, and the rewritten D21 settles the conflict.

- **`p25-table-filters-and-pagination.md`:** relationship filters use `SelectFilter::relationship(Post::user, User::name)`.

- **`p28-relationship-and-choice-inputs.md`:** `Select::relationship` stays in the foreign-key form, because it writes a column.

- **`p32-repeater-and-builder.md` T32.2:** unchanged if S5 passes. If S5 fails, it becomes `Repeater::has_many(Comment::post_id)`.

### 3.13 `p25-table-filters-and-pagination.md` T25.3

Append (must-v1, trivial):

> - Fix the second paginate when the page is past the last one (`crates/halogen-macros/src/resource.rs:358-364`). Reuse the first result's `total` and fetch only the last page's rows, built with `Paginator::new`, so `COUNT(*)` runs once.
> - `Count::Capped` is in P40.

### 3.14 `p26-inline-editing-and-reordering.md` T26.1 (#30, D33)

Replace

> Optimistic UI with rollback

with:

> Optimistic updates use Inertia's native optimistic visits: `router.patch(url, data, { optimistic: (props) => ({ records: patchRow(..) }), only: ['records'] })` (`IN/packages/core/src/router.ts:102`). Inertia snapshots the baseline, replays stacked updates and restores on failure. Handlers answer with `back()` and a typed `Notification`. The payload carries `version` (T22.4), so an optimistic write can't overwrite a newer one. `without_optimistic()` opts out.

### 3.15 `p29-tabs-wizard-and-groups.md` T29.3 (#13, D29)

Replace

> through `POST {panel}/{resource}/validations` (action `store`)

with:

> over the Precognition protocol on the existing `store` and `update` routes:
> - A request with `Precognition: true` and `Precognition-Validate-Only: <step fields>` authorizes first (policy and `editable_by`), then validates, then stops before any write.
> - It answers 204 with `Precognition: true` and `Precognition-Success: true`, or 422 with `{ errors }`.
> - The route is throttled.
> - The client is Inertia's `useForm(..).withPrecognition(..)` (`IN/packages/react/package.json:94`, laravel-precognition).
> - The same mechanism later powers per-field live validation (should-v1, a P27 follow-up).

Owns: remove `crates/halogen/src/http/handlers/validations.rs` (new). Add `crates/halogen/src/http/precognition.rs` (new) and `crates/halogen/src/http/handlers/resources.rs`.

### 3.16 `p35-localization-and-accessibility.md`

Add T35.3 as in §2.4. Priority: must-v1.

### 3.17 `p36-release-hardening.md` T36.3 (#12, #10, D30)

- **CSP:** replace

  > the CSP nonce meta in `app.html`, passed to `<ThemeProvider nonce>`

  with:

  > `Panel::content_security_policy(|csp| ..)`:
  > - It sends a per-request nonce (registered with the framework's view nonce support), `script-src 'nonce-…' 'strict-dynamic'` and no `'unsafe-eval'`. P7's `Expr` interpreter never evaluates code.
  > - Hosts can add sources, and the websocket origin is added to `connect-src` when P38 broadcasting is on.
  > - A Playwright test fails on any CSP violation report.
  > - Whether `style-src` can be strict (Recharts, sonner and shadcn inline styles) is **unverified**. Measure it before claiming it.

- **Install flag:** append:

  > `halogen:install --agents` (T19.2).

- **New row:** add T36.4 as in §2.4.
- **Priority line:** T36.3's CSP and T36.4 are must-v1.

### 3.18 `p38-realtime-and-performance.md` (#20, #21, D28)

- **Header:**
  - Effort becomes `9 d`.
  - Depends on becomes `P25, P13, P22`.
  - The title becomes "Realtime, collaboration and performance evidence".

- **T38.1:** replace the scope with:

  > - **Opt-in:** `Panel::broadcasting()`.
  > - **Channel auth** is a Halogen-owned `Channels` POST route at `{panel}/broadcasting/auth` under the panel middleware. This is documented at `REG/laravel-rust-http-0.1.4/src/broadcast/channels.rs:77-84`. `Routing::channels` is not used, because it mounts in `web` (`:463-477`). Channels:
  >   - `halogen.{panel}.{slug}`, authorized by `view_any`;
  >   - `halogen.{panel}.{slug}.{key}`, authorized by `view`, or by `update` when there is no View page.
  > - **Event:** panel writes broadcast the Halogen-owned `RecordsChanged { panel, resource, key }`. It carries IDs only, is sent after commit, and uses `to_others()`. Generated `Updated<M>` listeners can optionally cover writes made outside the panel.
  > - **Live records:** `records` becomes `.live(inertia::on_channel(..)).throttle(..)` (`REG/inertia-laravel-rust-0.1.1/src/props/prop.rs:285,312`), so the per-user scope and projection still run on the server.
  > - **Default UI:** a "N updated · Refresh" pill, by cancelling Inertia's cancelable `live` event. `.auto()` opts into automatic refresh.
  > - **Transport:** Inertia's `pusher.ts` (`IN/packages/core/src/pusher.ts`) with lazily loaded `pusher-js` (8.6.0; chunk size **unverified**, kept inside the bundle budget). No `laravel-echo` or `@laravel/echo-react`.
  > - **Override:** `Table::live_on::<E>()` stays for host events.
  > - **Shared with P13:** P13's unread count reuses this transport.
  > - **Fallback:** without Reverb, `usePoll` with `background: false`.

- **New row:** add T38.3 (presence and the "someone else saved" banner, §2.9). T38.2 (benchmarks) is unchanged.

- **Acceptance:** add:

  > A record outside the second user's `query` scope never appears after a live refresh (E2E).

### 3.19 `docs/roadmap/README.md`

- **Phases table:**
  - add rows S5 (M2), P39, P40, P41 and P42 (1.x);
  - change P17's row (§3.9) and P38's title.

- **Must-v1 set:** add S5.

- **1.x milestone row:** becomes `P12, P15, P16, P20, P26, P37, P38, P39, P40, P41, P42`.

- **Upstream table:** U8's status becomes "optional (Halogen speaks Precognition itself, D29)". Append these rows, after checking for existing issues:

| ID | Ask | Unblocks | Status |
|---|---|---|---|
| U9 | Public `workflow::list(Filter)` and `workflow::retry(id)`. Today retry needs the hidden `advance::schedule` (`REG/laravel-rust-workflow-0.1.4/src/workflow/commands.rs:297`). | Retrying P39 T39.2 from the panel; the operations console | todo |
| U10 | A public failed-jobs API (list, retry, forget). `queue::models` is `#[doc(hidden)]` (`REG/laravel-rust-queue-0.1.4/src/queue.rs:23-24`). | The operations console; retrying queued actions | todo |
| U11 | List batches, not only `find_batch(id)` | The operations console; P39 progress | todo |
| U12 | Precompressed `.br` and `.gz` serving for `embed!` assets | P41 T41.3 without a Halogen asset route | todo |
| U13 | A typed client config section for Reverb (key, host, port, scheme). Whether one exists today is **unverified**. | P38 without reading `REVERB_*` env vars | todo |

- **Upstream asks not to file:**
  - package channel registration (already supported);
  - a programmatic command runner;
  - pausing and continuing queues.

### 3.20 `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`

Only the header comment needs to change. The script already prefers bundled docs (the `bundled` check at line 20), but the comment claims 0.1.x doesn't ship docs. Replace

> laravel-rust 0.1.x doesn't ship its docs (laravel/rust#94), so they are fetched once per version

with:

> laravel-rust 0.1.4 and later bundle `docs/` in the crate (`REG/laravel-rust-0.1.4/docs`), which this script prefers. For older versions (the lock still resolves 0.1.2), the docs are fetched once per version

---

## 4. Where it fits in the order, and the gate

```
R0  merge P6/P7/P10 (done)
R1 security defaults (+R1.1 row structs) ─▶ R2 schema contract (+reserved keys, cache tags) ─┬─▶ R3 table and testing vocabulary
                                                                                          ├─▶ R4 form state and P6 vocabulary
                                                                                          └─▶ S5 typed-relations spike (0.5 d; decides D21)
B   P22 (+T22.4 stale writes, +T22.5 write events) ‖ P35 (+T35.3 typed a11y) ‖ P6 rest
C   P8 typed actions ‖ P24 (relation-typed reads) ‖ P27 ‖ P7 T7.3
D   P9 (lazy managers) ‖ P25 (+double-paginate fix) ‖ P28 ‖ P29 (Precognition steps)
E   P30 ‖ P33 (lazy sections) ‖ P23 (server-side theme) ‖ P10 (+T10.4 FormData)
F   P31 ‖ P32 ‖ P34
M4  P11 (typed aggregates) ‖ P13 ‖ P14 ─▶ P17 (streamed export first) ‖ P36 (+T36.4, strict CSP)
    ─▶ P18 (typed plugins, corpus and N-1 gate, contract freeze) ─▶ P19 (+agent skill)
    ══ gate ══ ─▶ P21 launch
1.x P38 realtime and presence ‖ P42 SPA UX ─▶ P40 search and counts ‖ P26 optimistic ─▶ P39 durable work ‖ P20 ─▶ P41 operability ‖ P12 ‖ P15 ‖ P16 ‖ P37
```

**Scheduling notes**
- **S5 placement:** S5 runs alongside R3 and R4 because it touches only `docs/spike/**`. It must finish before wave C, where P24 is the first relation-typed consumer.
- **P22 is now the longest task on the critical path** (11.5 d). If a wave B run is too large, run T22.1–T22.3 in one call and T22.4–T22.5 in a second call, still before wave C. T22.4's React half needs the R4.1 store, and R4 precedes wave B.
- **P17:** T17.1 no longer depends on P13 or P30. It can move up to wave E if lanes are free. P17's queued path keeps its M4 slot.
- **Shared macro file:** `crates/halogen-macros/src/resource.rs` is touched by P38, P39, P40 and P41, as well as P22, P24, P25 and P28. Each 1.x row above has at most one owner of that file, except where a P26 lane takes it alone. P42 is React-only, apart from `key_binding.rs`.
- **Contract freeze:** P18 can't start until #1, #2, #4, #5, #18 and #19 are merged, because they fix wire keys or API shapes.

**Gate effect (D16)**
- **Gross must-v1 additions:** about 28.5 d.
- **Net:** about 18–20 d, matching the critic, for three reasons:
  - P17 shrinks (the export no longer needs batches or notifications);
  - P29 loses its bespoke endpoint;
  - #14, #15 and #18 replace work already in P9, P11 and R1.1.
- **Freeze-critical, and in the gate even if it's trimmed:** #1, #2, #4, #5 (S5 plus the overloads), #18 and #19.
- **Cheap differentiators that may slip to should-v1 if the gate slips:** #6 (T36.4), #10 (T19.2), #11 (tags), #12 (strict CSP), #16 (T35.3) and #17 (cookie theme).
  - If #16 slips, its `alt` and `label` schema keys must still be reserved in R2.1 before the freeze.
- **Not in the gate:**
  - P39 (6.5 d), P40 (6 d), P41 (9.5 d) and P42 (8 d);
  - P38's growth (+5 d) and P26's shape change.
  - Together that is about 35 d of 1.x minors.

---

## 5. Decisions to record (D24+)

Rewrites of D11, D12, D21 and D22 are in §3.1. Their IDs stay the same, following the register's rule.

| ID | Decision | Recommendation | Reason |
|---|---|---|---|
| D24 | Stale-write protection is on by default | Every edit carries a version token: an integer `version` column, else `updated_at`, else a projection hash. `update` re-reads with `lock_for_update` inside the P22 transaction. A conflict returns `Redirect::back()` with a typed `conflict` flash limited to projected, policy-visible fields, and React merges per field. Never 409 or 423. Opt-out: `without_version_check`. | Lost updates are the most common integrity bug in panels with several admins, and Filament keeps the last write silently. Inertia reserves 409 for version and location conflicts, and any other non-Inertia status opens its error modal. The flash key must exist before the P18 freeze. |
| D25 | Write events are a core contract | `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` are dispatched inside the P22 transaction. They carry a projected diff, with `PasswordHash` and `Encrypted<T>` masked by type. The actor comes from `context::add_hidden("halogen.actor")`. Instance writes remain the only path. | `at_dispatch` listeners commit with the write (`LR/events.md:376-396`), and bulk query writes skip events (`LR/models.md:1638-1642`). The event shape is plugin API, so it must be frozen by P18. Storage and the timeline UI stay paid (D34). |
| D26 | Actions are typed items | `impl halogen::Action<R>` with `type Input: Serialize + DeserializeOwned`, `authorize`, `handle` and a wire ID derived from the type. URL-only actions use `UrlAction`. The tests are `call_action::<A>()`. | Action IDs become wire contract at P18. Renamed actions and mistyped inputs then fail `cargo check`, whereas Filament uses strings (`F5/packages/actions/src/Testing/TestsActions.php:84`). A serializable `Input` keeps P39 and later approval flows possible. |
| D27 | Export streams by default | CSV export is a `Download::try_stream` over the policy-scoped cursor, with a row cap and a timeout. `.queued()` (XLSX via rust_xlsxwriter 0.105.0, or very large exports) and imports use batches. Durable workflow imports come in 1.x (P39). | It works on a fresh install with no worker, batch table or notification. Filament needs all three (`F6/packages/actions/docs/12-export.md:7-10`). In-panel retry from the failed step waits for U9, so workflows don't belong in the gate. |
| D28 | Realtime transport | Panel writes broadcast an IDs-only `RecordsChanged` after commit with `to_others`. `records` is a throttled live prop on that channel. Inertia's `pusher.ts` with lazily loaded `pusher-js` is the transport, with no Echo. Channel auth is a Halogen-owned `Channels` POST route under the panel middleware. The default UI is a manual "N updated" pill. | It needs no app code and keeps D11, because each user's data is re-queried. Echo isn't needed (`IN/packages/core/src/pusher.ts`). `Routing::channels` mounts in `web`, which AGENTS.md forbids for panel routes (`channels.rs:463-477`). Rows that move under the cursor hurt usability. |
| D29 | Halogen speaks the Precognition protocol | The `store` and `update` routes answer Precognition requests: authorize, validate, then stop before writing. Wizard steps use it now, and per-field live validation later. U8 becomes optional. | Halogen owns its validation pipeline, so it doesn't need to wait for upstream. The client already ships with Inertia (`IN/packages/react/package.json:94`), and one mechanism replaces a bespoke endpoint. |
| D30 | Strict script CSP and a theme set on the server | Default `script-src 'nonce-…' 'strict-dynamic'` with no `'unsafe-eval'`, plus a Playwright violation test. Claim a strict `style-src` only after measuring it. The theme comes from an `appearance` cookie read by Halogen middleware, replacing next-themes' script. | Filament can't drop `'unsafe-eval'` (`F6/docs/09-advanced/06-security.md:516`). With no SSR, the server is the only place to set the theme before first paint, and dropping the inline script avoids a nonce for it. |
| D31 | Schema compatibility is a CI fact | A per-version fixture corpus is generated from the builders, frozen at release, and rendered by Vitest with axe on every change. The renderer accepts schema N-1. | This answers P18's open question and enforces D2. It extends the existing `fixtures/expr-cases.json` pattern. |
| D32 | Plugins are typed and checked at boot | `Plugin<U>` with `const ID`, `type Config: config::Section`, `const SCHEMA` and `register(panel, &config)`. Boot fails, naming the plugin, on a version mismatch, a duplicate ID, a slug collision or a component with no renderer. Conformance is checked with `assert_plugin_conforms`. | Plugins that fail fast at boot keep D2's promise. P18 defines the trait once, so it should be right from the start. |
| D33 | Inertia 3 primitives before hand-rolled code | Use native optimistic visits, cache tags and invalidation, `optional` plus `WhenVisible`, instant visits, `rememberKey`/`dontRemember`, live props and Precognition before writing custom equivalents. Spec authors cite the Inertia source. | Hand-rolled rollback, prefetch and lazy loading duplicate tested code (`IN/packages/core/src/router.ts`, `response.ts:136-141`). This is D23 applied to the frontend. |
| D34 | Open-core boundary for the D23 features | Core ships contracts: write events, `Resource<U>`, per-viewer table layout. The paid plugins ship storage and UI: the audit timeline (commercial #4), named saved views and per-user layouts (#2), and the AI/MCP assistant (#6). **The maintainer decides the MCP gateway; I recommend the paid plugin,** built on `Resource<U>`. | It avoids undercutting `docs/roadmap/commercial.md` items 2, 4 and 6 while keeping core complete. An MCP gateway exposes real permissions to prompt-injected agents, so it needs its own security design (tokens, scopes) beyond v1. |
| D35 | Every async feature ships its test assertion | Each async feature (write events, broadcasts, queued actions, workflows) adds an assertion to `halogen::testing` built on the framework's fakes, in the same PR. | Async features are tested deterministically in CI without Reverb, workers or sleeps. It is a rule, not a phase. |

**Open items carried forward (unverified):**
- whether model events inside `db::transaction` use the transaction connection (P22 precondition; blocks D25);
- the size of the `pusher-js` chunk;
- whether `style-src` can be strict with shadcn, sonner and Recharts;
- whether `CompressionLayer` covers embedded assets;
- the semantics of the `Count::Capped` probe;
- whether a typed Reverb client config exists (U13);
- the `palette` 0.7.7 Oklch API;
- the competing crate `laravel-rust-admin` 0.1.1, which nobody has audited; compare it before P19's positioning page.