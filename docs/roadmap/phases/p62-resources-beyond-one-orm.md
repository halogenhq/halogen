# P62: Resources beyond one ORM

- **Status:** in progress
- **Effort:** about 10 d (estimate)
- **Source:** `docs/research/filament-spec-2026-12-05.md` (S-PR-29 and S-AC-27); Filament's `specification/panels-and-resources.md` (§ Resources) and `actions.md` (§ Saving data) at `bc124d5`; D55

- **Milestone:** M6
- **Depends on:** P22 (the write path, its hooks, events and version check), P49 (T49.5's `TableSource` and `#[derive(halogen::Row)]`), P33 (the View page), P50 (resource configuration). P55 and P59, which come after it, serve store-backed resources through the same generated paths.
- **Priority:** must-v1 (D55)
- **Goal:** a resource can stand on something other than a laravel-rust model, and any resource can replace the write itself for one operation while keeping everything around it. The specification says resources don't depend on one ORM, and that persistence can be used as is, modified or replaced per action, with preparing the data, performing the write and following it up customizable apart. Halogen covers the first and the last today (P22 T22.6's `mutate_before_*` and before and after hooks); P62 adds the write itself and the store.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T62.1 | **Replaceable writes (S-AC-27).** See the notes below. | `crates/halogen-macros/src/resource.rs` (the write path), `crates/halogen/src/resource.rs`, `crates/halogen/src/action/builtin.rs` (`using` on the create, edit and delete actions), `examples/demo/src/admin/resources/staff.rs` | done |
| T62.2 | **Record stores (S-PR-29).** See the notes below. | `crates/halogen/src/store/{mod,query}.rs` (new), `crates/halogen-macros/src/{resource,args}.rs` (`store = ..`), `crates/halogen/src/table/source.rs` (P49 T49.5), `crates/halogen/src/http/handlers/**` (the store's branch), `crates/halogen/src/boot.rs` | done |
| T62.3 | **Test kit, docs and demo (D35).** `halogen::testing::assert_store_conforms::<S>(&app, fixtures)` runs a store through list, search, sort, find, create, update with a stale version and delete, and checks its stable order with equal sort values and its not-found for a key outside its scope; the guide page `resources.md` gains a section on stores and replaced writes. Demo: see the notes below. | `crates/halogen/src/testing/store.rs` (new), `crates/halogen/src/testing.rs`, `crates/halogen/docs/resources.md`, `examples/demo/src/admin/{mod,resources/media}.rs` (`media` new), `examples/demo/src/stores/media.rs` (new), `examples/demo/tests/{staff,media}/**`, `examples/demo/README.md` | blocked on T62.2: `assert_store_conforms` with `StoreFixtures`, the resources guide and The Forge's `MediaStore` with its conformance test are done; the Media library resource, `MediaPolicy` and its HTTP tests wait for the store-backed resource |

**T62.1 notes**
- **Replace the write, keep the rest.** A resource may define `create_using(data, user)`, `save_using(record, data, user)` and `delete_using(record, user)`, each returning the saved record or an error. The generated path still authorizes, validates the input, runs `mutate_before_*` (preparing), opens the transaction unless `database_transactions = false`, calls the replacement in place of the model write, then runs the after hooks (following up), the write events and the log. A replacement can't skip any of them.
- **Per action.** `CreateAction::using(..)`, `EditAction::using(..)` and `DeleteAction::using(..)` replace the write for one action, a relation manager's or a modal's, without changing the resource's pages.
- **Demo.** Creating a staff member from Staff's Create page calls the invitation service that Settings' `InviteStaff` uses, so a new staff member set up either way gets the same account and invitation mail and no password typed by someone else.

**T62.2 notes**
- **The trait.** `pub trait RecordStore: Send + Sync + 'static` with a `Record: Serialize` that has a key, and async `list(&self, query: &TableQuery, user) -> laravel::Result<Page<Self::Record>>`, `find`, `create`, `update(key, version, data)` and `delete`, each optional behind a capability that boot checks against the resource's pages and actions. The record's fields bind columns, fields and entries through `#[derive(halogen::Row)]` (P49 T49.5), so a misspelled field still fails `cargo check`.
- **The resource.** `#[halogen::resource(store = MediaStore, policy = MediaPolicy)]` in place of `model = ..`. The policy, the scope, the form's validation, the version check (the store returns a version token, such as a hash or a modification time), the write events and the log apply as to a model; relationships reach model resources only by key.
- **Stable order.** The store sorts by its key after every requested sort (P49's D55 note), and boot fails for a store that can't.
- **Every interface.** MCP's tools (P55) and the API (P59) call the same generated paths, so a store-backed resource exposed there keeps the same rules (S-AC-26).

**T62.2 status**
- **Built:** `crates/halogen/src/store/{mod,query}.rs`: `RecordStore<U>` over `TableSource<U>` with `CAPABILITIES` (`Find`, `Create`, `Update`, `Delete`), `version`, `find`, `create`, `update(key, version, data)` returning `Stored::{Saved, Stale}`, `delete` and `record_key`, and `store_problems`, which names the resource and the store for a page or an action that needs a capability the store lacks, with the opt-out that leaves a page out, and for a store that can't sort by its key.
- **Built:** `crates/halogen/src/store/resource.rs`: `StoreResource`, which `#[halogen::resource(store = MediaStore, policy = MediaPolicy)]` implements beside `ModelResource` (whose `Model` is the record), and `halogen`'s implementation of `Resource<U>` for every `StoreResource`: the list, View, Create and Edit pages and the record, header and bulk actions, under the policy, with the form's validation and `rules`, the version check (the store's `version`, or a hash of the edit record), the write events and so the activity log. Each call resolves the store from the container, as `assert_store_conforms` does. A resource has each record page unless `without_create_page`, `without_edit_page` or `without_view_page` leaves it out (`StorePages`), its default action lists follow its pages and its store's capabilities, and its `new` reports `store_problems`, which the panel's boot fails with, with tabs, groups, cursor pagination, `#[filter]`, `#[search]` and `#[sort]` methods and unique fields, which only a model's query serves. `Resource::has_create_page` makes the Create page a `404` for a store that doesn't create.
- **Built:** `crates/halogen-macros/src/{store,args}.rs`: the `store = ..` argument, which rejects `model` and the arguments and hooks that stand on a model, and its trybuild cases; `crates/halogen/tests/store_resources.rs` covers the list, the pages, a rename and its stale save, a delete, the policy's denials, a missing key, and the boot over a store without `update` (the acceptance's unit test).
- **Not built:** a store's records as another resource's relationship options (its `record_options` are empty), relation managers, export and import, global search and navigation badges on a store-backed resource, and atomic bulk actions, which need a transaction that a store doesn't have.

**T62.3 notes**
- **Demo.** A Media library over the public disk, through laravel-rust's storage (`LR/docs/filesystem.md`): the images that writers attach in the rich editor (P31), which editors browse by name, size and date, rename and delete. A `MediaStore` lists the disk's `media/` folder; there is no media table. `examples/demo/src/stores/media.rs` and `tests/media` hold the store and its conformance test; the resource over it (`src/admin/resources/media.rs`, `src/policies/media.rs`) waits for T62.2. The rich editor stores the post's attachments on the `local` disk under `posts/` today, so the library fills only once they go to the public disk's `media/` folder, which this task's demo step moves, or the library names the folder the editor uses.
- **Docs.** `resources.md#testing-a-store` documents `assert_store_conforms` and `StoreFixtures`; `testing.md` lists them once that page is rewritten whole.

**Acceptance**
- A staff member created from Staff's Create page gets the invitation mail and no password, and a failure in the invitation leaves no account (feature test with the mail fake).
- `CreateAction::using(..)` on one relation manager leaves the resource's own Create page on the model write (feature test).
- `assert_store_conforms::<MediaStore>` passes, and an editor renames and deletes an image from the Media library while a writer gets a `403` (feature tests).
- A store-backed resource with an Edit page whose store has no `update` fails at boot, naming both (unit test).

**Design notes**
- **Why a store trait, not another ORM:** the macro already generates the write path around a model; a store is that path with the model's calls swapped, so the panel's guarantees come with it, and the `halogen` crate stays without a database driver.
- **Why replaceable writes on the resource:** behavior every caller needs, an invitation instead of an insert, belongs where the UI, MCP and the API all reach it, not in one page.
- **Shared wiring.** P62 runs in wave Q beside P51, P60 and P61. `crates/halogen-macros/src/resource.rs` is P62's in that wave; the other files they share are P60's list, each given to one lane by the README's scheduling notes.
