# P62: Resources beyond one ORM

- **Status:** todo
- **Effort:** about 10 d (estimate)
- **Source:** `docs/research/filament-spec-2026-12-05.md` (S-PR-29 and S-AC-27); Filament's `specification/panels-and-resources.md` (§ Resources) and `actions.md` (§ Saving data) at `bc124d5`; D55

- **Milestone:** M6
- **Depends on:** P22 (the write path, its hooks, events and version check), P49 (T49.5's `TableSource` and `#[derive(halogen::Row)]`), P33 (the View page), P50 (resource configuration). P55 and P59, which come after it, serve store-backed resources through the same generated paths.
- **Priority:** must-v1 (D55)
- **Goal:** a resource can stand on something other than a laravel-rust model, and any resource can replace the write itself for one operation while keeping everything around it. The specification says resources don't depend on one ORM, and that persistence can be used as is, modified or replaced per action, with preparing the data, performing the write and following it up customizable apart. Halogen covers the first and the last today (P22 T22.6's `mutate_before_*` and before and after hooks); P62 adds the write itself and the store.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T62.1 | **Replaceable writes (S-AC-27).** See the notes below. | `crates/halogen-macros/src/resource.rs` (the write path), `crates/halogen/src/resource.rs`, `crates/halogen/src/action/builtin.rs` (`using` on the create, edit and delete actions), `examples/demo/src/admin/resources/staff.rs` | todo |
| T62.2 | **Record stores (S-PR-29).** See the notes below. | `crates/halogen/src/store/{mod,query}.rs` (new), `crates/halogen-macros/src/{resource,args}.rs` (`store = ..`), `crates/halogen/src/table/source.rs` (P49 T49.5), `crates/halogen/src/http/handlers/**` (the store's branch), `crates/halogen/src/boot.rs` | todo |
| T62.3 | **Test kit, docs and demo (D35).** `halogen::testing::assert_store_conforms::<S>(&app, fixtures)` runs a store through list, search, sort, find, create, update with a stale version and delete, and checks its stable order with equal sort values and its not-found for a key outside its scope; the guide page `resources.md` gains a section on stores and replaced writes. Demo: see the notes below. | `crates/halogen/src/testing/store.rs` (new), `crates/halogen/src/testing.rs`, `crates/halogen/docs/resources.md`, `examples/demo/src/admin/{mod,resources/media}.rs` (`media` new), `examples/demo/src/stores/media.rs` (new), `examples/demo/tests/{staff,media}/**`, `examples/demo/README.md` | todo |

**T62.1 notes**
- **Replace the write, keep the rest.** A resource may define `create_using(data, user)`, `save_using(record, data, user)` and `delete_using(record, user)`, each returning the saved record or an error. The generated path still authorizes, validates the input, runs `mutate_before_*` (preparing), opens the transaction unless `database_transactions = false`, calls the replacement in place of the model write, then runs the after hooks (following up), the write events and the log. A replacement can't skip any of them.
- **Per action.** `CreateAction::using(..)`, `EditAction::using(..)` and `DeleteAction::using(..)` replace the write for one action, a relation manager's or a modal's, without changing the resource's pages.
- **Demo.** Creating a staff member from Staff's Create page calls the invitation service that Settings' `InviteStaff` uses, so a new staff member set up either way gets the same account and invitation mail and no password typed by someone else.

**T62.2 notes**
- **The trait.** `pub trait RecordStore: Send + Sync + 'static` with a `Record: Serialize` that has a key, and async `list(&self, query: &TableQuery, user) -> laravel::Result<Page<Self::Record>>`, `find`, `create`, `update(key, version, data)` and `delete`, each optional behind a capability that boot checks against the resource's pages and actions. The record's fields bind columns, fields and entries through `#[derive(halogen::Row)]` (P49 T49.5), so a misspelled field still fails `cargo check`.
- **The resource.** `#[halogen::resource(store = MediaStore, policy = MediaPolicy)]` in place of `model = ..`. The policy, the scope, the form's validation, the version check (the store returns a version token, such as a hash or a modification time), the write events and the log apply as to a model; relationships reach model resources only by key.
- **Stable order.** The store sorts by its key after every requested sort (P49's D55 note), and boot fails for a store that can't.
- **Every interface.** MCP's tools (P55) and the API (P59) call the same generated paths, so a store-backed resource exposed there keeps the same rules (S-AC-26).

**T62.3 notes**
- **Demo.** A Media library over the public disk, through laravel-rust's storage (`LR/docs/filesystem.md`): the images that writers attach in the rich editor (P31), which editors browse by name, size and date, rename and delete. A `MediaStore` lists the disk's `media/` folder; there is no media table.

**Acceptance**
- A staff member created from Staff's Create page gets the invitation mail and no password, and a failure in the invitation leaves no account (feature test with the mail fake).
- `CreateAction::using(..)` on one relation manager leaves the resource's own Create page on the model write (feature test).
- `assert_store_conforms::<MediaStore>` passes, and an editor renames and deletes an image from the Media library while a writer gets a `403` (feature tests).
- A store-backed resource with an Edit page whose store has no `update` fails at boot, naming both (unit test).

**Design notes**
- **Why a store trait, not another ORM:** the macro already generates the write path around a model; a store is that path with the model's calls swapped, so the panel's guarantees come with it, and the `halogen` crate stays without a database driver.
- **Why replaceable writes on the resource:** behavior every caller needs, an invitation instead of an insert, belongs where the UI, MCP and the API all reach it, not in one page.
- **Shared wiring.** P62 runs in wave Q beside P51, P60 and P61. `crates/halogen-macros/src/resource.rs` is P62's in that wave; the other files they share are P60's list, each given to one lane by the README's scheduling notes.
