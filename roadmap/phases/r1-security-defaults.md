# R1: Security defaults

- **Status:** done
- **Effort:** 4 d
- **Source:** `roadmap/research/filament-parity-2026-12-02.md`

- **Milestone:** M2 (redo)
- **Depends on:** R0

| Task | Scope | Owns | Status |
|---|---|---|---|
| R1.1 | **Record projection.** The macro projects each index row to the route key, `recordTitleAttribute` and the declared table columns, and the edit `record` to the key, the title and the form's field columns. It picks those attributes from the model's own serialization, so `#[serde(skip)]` fields and custom serializers still keep secrets out (typed getters would bypass them), leaves out password inputs' values, and keeps the paginator metadata (framework-owned JSON, D6). Opt-out: `#[halogen::resource(without_projection)]` (D6 `without_`). **Authorized filter options.** `index_schema` uses `user` and calls `panel.can_view_related`; when access is denied the relationship filter renders with no options. **Per-record abilities.** For the rows on the page, compute `can: { [routeKey]: ["update", "delete"] }` with `check_record` (`crates/halogen-macros/src/resource.rs:295-301`). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/resource.rs`, `crates/halogen/src/table/filters/select_filter.rs` | done |
| R1.2 | **Typed shared user:** `schema::PanelUser { id, name, email, avatarUrl }` instead of the serialized model. **History:** `HandleInertiaRequests::configure` returns `c.encrypt_history(true)`, with the opt-out `Panel::without_history_encryption()`; `auth::logout` calls `inertia::clear_history()?`. **React:** render the Edit item, Delete item, row link and selection cell only when `can` allows; hide the selection column when no row on the page is deletable, while the bulk bar stays for a selection made on another page; the edit page receives `can.delete` for the later header action. | `crates/halogen/src/http/middleware/handle_inertia_requests.rs`, `crates/halogen/src/http/handlers/{resources,auth}.rs`, `crates/halogen/src/panel.rs` (one opt-out), `crates/halogen-schema/src/components/panel_user.rs` (new), `packages/react/src/components/{data-table,data-table-bulk-bar}.tsx`, `packages/react/src/types/index.ts` | done |
| R1.3 | **Fail-closed install.** The scaffolded `view_panel` returns `laravel::config().app.env.is_local() && user.email_verified_at.is_some()`, or `is_local()` when there is no verified column. Print a warning naming the file to edit. Document `halogen::any_user` (`crates/halogen/src/panel.rs:127-130`) as development-only. | `crates/halogen/src/console/install.rs`, `examples/demo/tests/install.rs` | done |

**Acceptance**
- A demo model column that is neither in the table nor in the form (add one if needed, such as `api_token`) is absent from the index and edit Inertia props (feature test).
- The `auth.user` shared prop has exactly the `PanelUser` keys.
- A user who can list posts but lacks `view_any` on users gets an author filter with no options (feature test). The form `Select` behaviour is unchanged.
- A row whose `delete` policy denies has no Delete item and no checkbox (E2E). A forced request still returns 403 plus a toast (existing test).
- The page object has `encryptHistory: true`, and the logout response sets `clearHistory` (feature test).
- With `APP_ENV=production`, the scaffolded policy denies a verified user (install test).
- All existing tests, clippy `-D warnings`, `tsc --strict` and E2E pass.
