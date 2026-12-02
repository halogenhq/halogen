# P22: Resource scoping, View page and write lifecycle

- **Status:** todo
- **Effort:** 6 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M2
- **Depends on:** R1, R2
- **Priority:** must-v1
- **Goal:** the resource boundary Filament calls `getEloquentQuery` (`F5/docs/03-resources/01-overview.md:537-548, 666`), a read-only record page behind a `view` policy, and transactional writes with hooks.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T22.1 | **Query hook.** Optional `fn query(query: Builder<Post>, user: &User) -> Builder<Post>`, applied to `filtered`, `find`/`find_by_route_key` (show, edit, update, destroy), `matching_keys`, `destroy_many`, and to relationship options and filters that target this model. A record outside the scope returns 404. **Transactions and hooks:** `Panel::database_transactions()` plus a per-resource `database_transactions = false` override, wrapping validate→write in `db::transaction` (`LR/docs/database.md:722`). Optional `before_create`, `after_create`, `before_save` and `after_save(record, user)` hooks; an `Err` halts and shows a danger toast. First verify that model hooks and events inside the closure use the transaction connection (unverified). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/{resource,panel}.rs` | todo |
| T22.2 | **View page.** `GET {panel}/{resource}/{key}` (action `show`, D6) renders `Halogen/Resources/View`. An optional `view` policy method is declared with `#[halogen::resource(.., view = true)]`; without it the page falls back to `update`. The page renders the form read-only (`Operation::View`); infolists replace this in P33. Rows link to View when update is denied. Rename the macro's internal `show` that backs edit to `edit_record`. | `crates/halogen/src/routes.rs` (one line), `crates/halogen/src/http/handlers/resources.rs`, `crates/halogen-macros/src/args.rs`, `packages/react/src/pages/Resources/View.tsx` (new) | todo |
| T22.3 | **Table defaults.**<br>- `Table::default_sort(Post::created_at, SortDirection::Desc)`, echoed in `query` so the header shows the arrow (`F5/packages/tables/docs/02-columns/01-overview.md:255-292`).<br>- Record URLs: rows are an Inertia `<Link>` to edit (or view) when allowed, with `Table::record_url(\|post\| ..)` (relative or http(s) only) and `without_record_url()`.<br>- Typed URL helpers `PostResource::url(ResourcePage::Edit(&key))`.<br>- "Create & create another" (`_another=1`), opted out with `without_create_another()`. | `crates/halogen/src/table/mod.rs`, `crates/halogen/src/resource_url.rs` (new), `packages/react/src/components/{data-table,resource-form}.tsx` | todo |

**Acceptance**
- A demo `query` hook limits authors to their own posts on index, edit, bulk delete and options. Out-of-scope keys return 404 (feature tests).
- A user with `view` but no `update` opens a read-only page; a user without `view` gets 403.
- A failing `after_save` rolls back the write.
- The default sort arrow shows. Clicking a row opens edit. "Create another" returns to a blank create form with a toast.
