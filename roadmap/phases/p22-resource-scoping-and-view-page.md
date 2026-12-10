# P22: Resource scoping, View page and write lifecycle

- **Status:** done
- **Reopened:** on 2026-12-04 by the v1 audit (`roadmap/research/v1-audit-2026-12-04.md`); its additions are T22.6–T22.7, and the earlier tasks stay done.
- **Effort:** 11.5 d (+4 d for the v1 audit additions)
- **Source:** `roadmap/research/filament-parity-2026-12-02.md`; `roadmap/research/rust-first-differentiators-2026-12-02.md` (T22.4, T22.5)

- **Milestone:** M3; the v1 audit additions (T22.6–T22.7) in M6
- **Depends on:** R1, R2, R4 (T22.4's merge dialog uses the R4.1 form store)
- **Priority:** must-v1. T22.4 and T22.5 are freeze-critical: they fix wire keys and the event contract before P18.
- **Goal:** the resource boundary Filament calls `getEloquentQuery` (`F5/docs/03-resources/01-overview.md:537-548, 666`), a read-only record page behind a `view` policy, transactional writes with hooks, stale-write protection and typed write events (D24, D25).

| Task | Scope | Owns | Status |
|---|---|---|---|
| T22.1 | **Query hook.** Optional `fn query(query: Builder<Post>, user: &User) -> Builder<Post>`, applied to `filtered`, `find`/`find_by_route_key` (show, edit, update, destroy), `matching_keys`, `destroy_many`, and to relationship options and filters that target this model. A record outside the scope returns 404. **Transactions and hooks:** `Panel::database_transactions()` plus a per-resource `database_transactions = false` override, wrapping validate→write in `db::transaction` (`LR/docs/database.md:722`). Optional `before_create`, `after_create`, `before_save` and `after_save(record, user)` hooks; an `Err` halts and shows a danger toast. First verify that model hooks and events inside the closure use the transaction connection (unverified); T22.5 depends on the answer. | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/{resource,panel}.rs` | done |
| T22.2 | **View page.** `GET {panel}/{resource}/{key}` (action `show`, D6) renders `Halogen/Resources/View`. An optional `view` policy method is declared with `#[halogen::resource(.., view = true)]`; without it the page falls back to `update`. The page renders the form read-only (`Operation::View`); infolists replace this in P33. Rows link to View when update is denied. Rename the macro's internal `show` that backs edit to `edit_record`. | `crates/halogen/src/routes.rs` (one line), `crates/halogen/src/http/handlers/resources.rs`, `crates/halogen-macros/src/args.rs`, `packages/react/src/pages/Resources/View.tsx` (new) | done |
| T22.3 | **Table defaults.**<br>- `Table::default_sort(Post::created_at, SortDirection::Desc)`, echoed in `query` so the header shows the arrow (`F5/packages/tables/docs/02-columns/01-overview.md:255-292`).<br>- Record URLs: rows are an Inertia `<Link>` to edit (or view) when allowed, with `Table::record_url(\|post\| ..)` (relative or http(s) only) and `without_record_url()`.<br>- Row links prefetch with the cache tags `halogen:{slug}` and `halogen:{slug}:{key}` (R2.3), with `prefetch="click"` when `per_page > 50`. Handlers skip side effects when `request.prefetch()` is set (`REG/laravel-rust-http-0.1.4/src/http/request.rs:596`).<br>- Typed URL helpers `PostResource::url(ResourcePage::Edit(&key))`.<br>- "Create & create another" (`_another=1`), opted out with `without_create_another()`. | `crates/halogen/src/table/mod.rs`, `crates/halogen/src/resource_url.rs` (new), `packages/react/src/components/{data-table,resource-form}.tsx` | done |
| T22.4 | **Stale-write protection (D24).** Edits carry a version token, and `update` rejects a stale save with a per-field merge instead of silently keeping the last write. See the notes below. Runs after T22.1, because it needs the transaction. | `crates/halogen-macros/src/{resource,args}.rs`, `crates/halogen/src/http/handlers/resources.rs`, `crates/halogen-schema/src/components/conflict.rs` (new), `packages/react/src/components/{resource-form,conflict-dialog}.tsx` (dialog new) | done |
| T22.5 | **Write events and the actor (D25).** Typed events dispatched inside the write transaction, and the actor in the request context. See the notes below. Runs after T22.1, because it needs the transaction. | `crates/halogen/src/events.rs` (new), `crates/halogen/src/lib.rs`, `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/http/middleware/authenticate.rs`, `crates/halogen/src/testing/events.rs` (new) | done |
| T22.6 | **Form data and delete hooks (RES-13).** Typed `mutate_before_fill`, `mutate_before_create(data: &mut FormData<M>, user)` and `mutate_before_save`, with typed get and set, run after validation and before the typed setters; `Hidden::fill_on_create(col, \|user\| ..)`, which the server sets and never reads from input; `before_delete` and `after_delete`, bulk deletes included. Demo: a post's author is set to the creating writer with no field, replacing the visible select and the string rule (`src/admin/resources/posts.rs:95-99,296-300`). | `crates/halogen-macros/src/{lib,resource}.rs`, `crates/halogen/src/form/fields/hidden.rs` | done |
| T22.7 | **Create, redirect and save details (RES-14–RES-16, NTF-07).** `?fill[post_id]=12` on the create page, limited to writable fields the user sees and validated as a default, with a typed `create_url_with(..)`; `Panel::resource_create_page_redirect(..)` and `resource_edit_page_redirect(..)`, and a per-resource hook returning a typed page; `Section::footer_actions([SaveSectionAction])` saving that section alone under the same policy and version check; default toasts that name the model and the record with a View link, replaced by `created_notification` and `saved_notification(record) -> Option<Notification>`. Demo: "Add comment" on the Post View opens the comment form with the post chosen; Subscribers return to the list after a create; the Staff "Security" section saves alone. | `crates/halogen/src/http/handlers/resources.rs`, `crates/halogen/src/{panel,resource_url}.rs`, `crates/halogen/src/form/layouts/section.rs`, `crates/halogen/resources/lang/en.json` | done |

**T22.1 notes**
- **Finding: hooks and events inside `db::transaction`** (verified on laravel-rust 0.1.2, which the lock resolves):
  - `db::transaction` runs the closure inside a task-local transaction frame (`REG/laravel-rust-database-0.1.2/src/db/transaction.rs:100`, `callbacks::scope`), and every query on the transaction's connection joins it, even one that doesn't go through `tx` (`LR/docs/database.md:763`).
  - So the model's own write and its `Hooks` (`creating`, `updating`, ..), which run in the same task, join it, as do the `unique` and `exists` rules and the resource's hooks. The feature test `a_failing_after_save_rolls_the_write_back` shows it: the `updating` hook rewrites the slug, `after_save` fails, and the title and slug both roll back.
  - Events dispatched inside the closure, model events included, wait for the outermost commit and are dropped on a rollback (`LR/docs/events.md:330`, `LR/docs/models.md:1588`). Only `#[listener(at_dispatch)]` listeners, or every listener of an `#[event(at_dispatch)]` event, run at dispatch inside the transaction and commit or roll back with it (`LR/docs/events.md:376-398`). T22.5 can rely on this.
  - Only the transaction's connection joins. Halogen opens it on the model's connection (`Model::META.connection`, else the default), so a hook that writes to another connection, or queries from a `task::spawn`ed task (which fails inside a transaction), stays outside it.
- **Shape:**
  - `Panel::database_transactions()` is off by default, as Filament's. `#[halogen::resource(.., database_transactions = false)]` opts a resource out, and `= true` opts one in.
  - The transaction wraps validate → `before_*` → write → `after_*` for creates and updates, and each delete, one transaction per record in a bulk delete. The policy check and the lookup run before it; T22.4's `lock_for_update` re-read goes inside.
  - Hooks are `before_create(user)`, `after_create(record, user)`, `before_save(record, user)` and `after_save(record, user)`, returning `laravel::Result<()>`, sync or `async`. `before_save` sees the record as stored.
  - An error halts the write. A client error other than `404` and `422`, such as `laravel::abort_with(409, "..")`, redirects back with its message as a danger toast, as a policy denial does. `InvalidInput` shows field errors; a server error stays an error page.
  - Relationship options and filter options come from the related model's resource (`Resource::record_options` and `record_options_for`), so they keep to its `query`.
  - So do the writes. On create and update, the value a relationship select writes must be a record that the related model's resource returns for the user through `record_options_for`, whether or not the user may `view_any` it: the scope is the boundary, and `view_any` only hides the options. Any other value is a `422` on the field, with the `exists` rule's message and the field's label, and nothing is written.
    - Only the values the operation writes are checked, after the fields' rules and before the `before_*` hooks, inside the write's transaction. A null value isn't checked, nor on update the value the record already holds, so a record that already points outside the user's scope stays editable.
    - The handlers pass the related resources to `Resource::store` and `update`, by foreign key, as they pass them to `index_schema`. They come from `Panel::related_resources`, which finds them without the user's `view_any`.
    - A related model without a resource in the panel has no scope, so the `exists` rule alone checks the value.
  - The list's `can` carries `view` (T22.2), so the table can link a row the user may view but not update to its View page.

**T22.4 notes**
- **The version token** is carried by the edit and View `record` (the `version` key reserved in R2.1, a field of the R2.4 row struct) and by inline-edit payloads (P26). It is:
  - an integer `version` column if the model has one;
  - otherwise `updated_at`, which laravel-rust maintains;
  - otherwise a hash of the projected form columns.
- Override it with `#[halogen::resource(.., version = Post::lock_version)]`, or opt out with `without_version_check`.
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
- **As built:**
  - An integer version column is declared with `version = Post::lock_version` rather than found by name. A macro can't tell whether the model has a `version` field, and a column found at run time has no typed setter, so nothing could increment it through the instance write. The declared column is type-checked, and each save increments it.
  - `Conflict` already lives in `halogen-schema`'s `flash.rs` (R2.1), so there is no `components/conflict.rs`. `Resource::update` returns `Update::{Saved, Conflict}`.
  - A save without a `version` isn't checked, which leaves API clients and tests as they were. The check runs before validation, so a stale save gets the conflict rather than field errors.
  - A save that sends a version runs in a transaction even when the panel's transactions are off, since the row lock lasts only until the transaction ends. The locked row is authorized again before the check, since a save that came first may have taken it out of the user's reach.
  - The dialog is built on `ui/alert-dialog`, since the conflict must be resolved before the save goes on.

**T22.5 notes**
- **Events:** `halogen::events::{RecordCreated, RecordUpdated, RecordDeleted, ActionRan, BulkActionRan}`. They are non-generic, so plugins can listen to them. Each carries:
  - `panel`, `resource` (the slug), `key` and `actor` (the user's key);
  - `changes: Vec<FieldChange { field, old, new }>`, limited to projected, policy-visible fields.
- **Masking:** `PasswordHash` and `Encrypted<T>` values are masked by type. Their type paths are unverified, so confirm them first.
- **Dispatch:** inside the T22.1 transaction, so `#[listener(at_dispatch)]` listeners commit or roll back with the write (`LR/docs/events.md:376-396`). `ActionRan` and `BulkActionRan` are dispatched by P8's handlers.
- **Actor:** `Authenticate` calls `context::add_hidden("halogen.actor", key)` (`REG/laravel-rust-core-0.1.4/src/context/values.rs:61`), so jobs and workflows started from hooks inherit it.
- **Instance writes stay the only write path.** Bulk query writes, `insert` and `upsert` fire no events (`LR/docs/models.md:1638-1642`). `destroy_many` already writes per instance (`crates/halogen-macros/src/resource.rs:726-750`).
- **Test kit (D35):** `halogen::testing::assert_write_event::<RecordUpdated>(..)` over the framework's event fake.
- **Audit storage and the timeline UI** are P53's activity log, in core since the maintainer's decision of 2026-12-04 (D34).
- **As built:**
  - The type paths are `laravel::hash::PasswordHash` and `laravel::crypt::Encrypted<T>` (laravel-rust 0.1.2), with their `Option`s. A column the model doesn't serialize is masked too, and a `null` stays `null`.
  - `ActionRan` and `BulkActionRan` are left to P8, which dispatches them and knows an action's identity (D26).
  - `key` and `actor` are JSON values, the record's key and the user's `auth_id()`. `panel` is the panel's path, which `Authenticate` adds to the context as `halogen::events::PANEL` beside `ACTOR`. An update that changes no column of the form dispatches nothing.
  - The events derive `Event` and `Queueable`, so a plugin's listener may be queued.

**Acceptance**
- A demo `query` hook limits authors to their own posts on index, edit, bulk delete and options. Out-of-scope keys return 404 (feature tests).
- A user with `view` but no `update` opens a read-only page; a user without `view` gets 403.
- A failing `after_save` rolls back the write.
- The default sort arrow shows. Clicking a row opens edit. "Create another" returns to a blank create form with a toast.
- A prefetch request for a row link runs no side effects, and a save invalidates the row's tags (E2E).
- **Conflicting saves:** two sessions edit the same post. The second save writes nothing and returns `back()` with a `conflict` flash; the status is never 409 or 423 (feature test).
- **Merge:** non-overlapping changes merge with no dialog (Vitest), and overlapping changes open the dialog (E2E).
- **Projection:** a column outside the projection never appears in `theirs` (feature test).
- **Hash fallback:** a model without `updated_at` uses the projection hash (unit test).
- **Rollback:** a demo `at_dispatch` listener writes an audit row, and a failing `after_save` rolls back both the write and the row.
- **Masking and context:** a password change is masked in `changes`. A job dispatched from `after_save` sees `halogen.actor` in its context.

**Acceptance of the v1 audit additions**
- A post created by a writer has that writer as author with no author field in the form, and a forged `user_id` is ignored (feature test).
- A `fill` key for a field the user can't see or write is ignored (feature test).
