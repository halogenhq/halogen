# P8: Actions and modals

- **Milestone:** M3
- **Status:** review
- **Depends on:** P7, R2, P22 (write events and typed URLs)
- **Effort:** about 10 d

Builders target the R2 schema keys `record_actions`, `toolbar_actions` and `header_actions`, which use the Filament 6.x names (D10). The full source list is in `docs/research/filament-parity-2026-12-02.md`, section 5, and the typed shape in `docs/research/rust-first-differentiators-2026-12-02.md`, section 3.5.

**Why not Filament's shape (D23, D26):** Filament identifies actions by string in code and tests (`F5/packages/actions/src/Testing/TestsActions.php:84`). Halogen's action ID becomes part of the wire contract at P18, so it is derived from a type, and a renamed action or a mistyped input fails `cargo check`.

| Task | Scope | Status |
|---|---|---|
| T8.1 | Action API (the trait is sketched below):<br>- an action is a type implementing `halogen::Action<R>`, with `type Input`, `fn definition()`, `async fn authorize` and `async fn handle`;<br>- `Input` is `#[derive(halogen::Input)]` and `Serialize + DeserializeOwned`, so P39 can queue it; `ActionDefinition::schema([..])` declares the modal fields over its typed keys;<br>- `ActionDefinition` carries the label, icon, color and `requires_confirmation()`, plus the per-record `.visible(\|r\| ..)` and `.disabled(\|r\| ..)` closures;<br>- `authorize` calls a policy ability, and `Access::deny` messages become authorization tooltips;<br>- the wire ID is the kebab-case type name, produced by a small derive, so a rename shows in the schema snapshot;<br>- a trait rather than an attribute macro, which keeps the proc macro small;<br>- `handle` returns `ActionResult { notification, redirect }`, with the T22.3 typed URL;<br>- routes go to `http/handlers/action_runs.rs` (`store`), which dispatches `ActionRan` (T22.5). | done |
| T8.2 | Modals:<br>- props: `modal_heading`, `modal_description`, `modal_submit_action_label`, `modal_icon`, `modal_width`;<br>- `slide_over()`;<br>- a confirmation dialog;<br>- loading and result states. | done |
| T8.3 | Presentation and grouping:<br>- `.button()`, `.link()`, `.icon_button()` and `.tooltip()`; `.icon_button()` requires a label or tooltip (T35.3);<br>- `ActionGroup` and `BulkActionGroup`, so the row menu becomes schema-driven;<br>- URL-only actions are `UrlAction::new(label).url(..)`, with no handler and no endpoint, a scheme allow-list and `open_url_in_new_tab()`. | done |
| T8.4 | Bulk actions:<br>- `BulkAction<R>` uses the same trait, with `Input: Serialize + DeserializeOwned` so P39 can queue it;<br>- each record is authorized by default;<br>- results come back as a `BulkOutcome` summary toast, and `BulkActionRan` is dispatched;<br>- records are processed in chunks;<br>- `deselect_records_after_completion()`;<br>- the schema carries the `queued` key (reserved in R2.1), which is false in v1. | done |
| T8.5 | Built-in actions:<br>- `EditAction`, `ViewAction` (`in_modal()`), `DeleteAction` and `DeleteBulkAction` are types implementing the trait;<br>- `DeleteAction` is the default header action on the Edit page;<br>- per-record availability is sent as `recordActions: { [key]: ActionId[] }`. Built-in IDs are a ts-rs union. Host IDs are `string` on the wire, because the prebuilt bundle can't know them, but Rust can't produce an ID that doesn't exist. | done |
| T8.6 | `.rate_limit(n)` through the framework limiter. `halogen::Color` moves up from `table::columns`. | done |

**T8.1: the action trait**

```rust
pub struct Publish;

impl halogen::Action<PostResource> for Publish {
    type Input = PublishInput; // #[derive(halogen::Input)], Serialize + DeserializeOwned

    fn definition() -> ActionDefinition {
        ActionDefinition::new().label("Publish").requires_confirmation()
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        PostPolicy::publish(user, post).await
    }

    async fn handle(post: &mut Post, user: &User, input: PublishInput) -> laravel::Result<ActionResult>;
}
```

Nothing that reaches the server is identified by a string: handlers are types, and URL-only actions have no endpoint.

**T8.2 and T8.3 notes**

- **Per-record state:** a record's actions reach the page as `recordActions: { [key]: { [name]: RecordActionState } }`, from `Actions::states`, rather than `ActionId[]`: a state carries what an ID list can't, a disabled action's authorization tooltip (T8.1) and a URL action's URL for that record. An action that a record hides has no state, and a disabled one has no URL, so that the trigger of a disabled Edit or View is a disabled button rather than a link.
- **Modal fields per user:** the pages receive each modal as the user may see it (`Actions::to_schema_for`, `BulkActions::to_schema_for`): a field's `visible_to` leaves it out, with its default and options, and its `editable_by` shows it read-only, as the run's validation already treats them. Every page's schema carries the table's actions so (`Resource::table_actions_for`), so that the list and the create page still share one schema prop.
- **Relationship selects in modals:** an action's input isn't a model, so `Select::relationship(ChangeAuthorInput::user_id, User::name)` chooses among the records of the form's relationship select of the same column and title. It searches through that select's options endpoint, and `Panel::resource` fails at boot when the form has no such select. The run checks the value that `handle` receives, after the field's default and `dehydrate_state`, against the related resource's scope (`action::Relationships`, which `Resource::run_action` and `run_bulk_action` take as `related`), so neither an omitted field nor a transformed value can choose another record. The related resource's query scope and policy bound both alike, with no second options endpoint.
- **One modal per page:** a run re-renders its record, which remounts the row's cell and may take the trigger away, so the table holds the modal (`useActionRunner`), and the focus falls back to the row's first control or the table's caption. The modal's chunk loads when it first opens.
- **Bulk groups:** `BulkActions::group(BulkActionGroup::new().add::<A>())` shows bulk actions in one dropdown menu of the selection bar, whose trigger is a "Bulk actions" button (Filament's `open_bulk_actions` label) unless the group sets its own. The demo's users use one.

**T8.4 and T8.5 notes**

- **Bulk actions run per record:** `BulkAction<R>` mirrors `Action<R>` (`type Input`, `definition`, `authorize`), and its `handle(record, user, &input)` runs on each selected record, loaded `BULK_CHUNK` (100) at a time with `is_in` over the route keys. The input is validated once. Each record gets its own `authorize` check (and the definition's `visible`/`disabled`), transaction and `BulkActionRan`, which has `ActionRan`'s shape, so that instance writes stay the only write path (P22) and one failing record leaves the others written. `BulkOutcome { total, succeeded, failed }` becomes the toast: success, warning when some were skipped, danger when none ran.
- **Selection:** the list receives `bulkActions: { [key]: string[] }`, the bulk actions each record allows, and only such a record can be selected. The run posts `{ keys | all, input }` to `POST {panel}/{resource}/bulk-actions/{action}`, capped at 1,000 records (D12).
- **Built-ins are actions:** `EditAction`, `ViewAction` and `DeleteAction` implement `Action<R>`, and `DeleteBulkAction` implements `BulkAction<R>`, through `ModelResource::{check, index_url, record_url, delete}`, which the macro generates. Their IDs are `BuiltinActionName`, a ts-rs union, which the renderer words and draws itself; a host action can't take one. Edit and View send their page's URL as their state, so the renderer links them by path. Delete runs at the action endpoint, which superseded `DELETE {panel}/{resource}/{key}` and `bulk-deletions`. A denied delete is now a `403`, as for any action, and a redirect to the list keeps the list's query when the run came from it.
- **Runs on the locked record:** a record action is checked on the record as the request finds it, throttled, then run in its transaction on the record read again with `lock_for_update` and checked again, and each record of a bulk action is read again, locked, and checked again in its own transaction, where a record that no longer allows the action is skipped. A run that came first, such as a change of author, can't leave the record to a user whose authorization it revoked. The panel's `database_transactions` setting decides whether the lock lasts past the read.
- **Defaults:** a resource without `record_actions` shows Edit and Delete in the row menu, one without `toolbar_actions` offers `DeleteBulkAction`, the edit page's header shows Delete and the View page's shows Edit (`headerActions` and `actionStates` props). The resource's `run_action` also runs the header actions.
- **`in_modal()`:** `Actions::add_with::<ViewAction>(|definition| definition.in_modal())` configures a built-in as any action's definition, and `Panel::resource` fails at boot for another action that opens in a modal. The renderer loads the View page's `resource`, `record` and `optionLabels` as a partial reload (Inertia's `http` client with the partial headers, so the server authorizes it as a visit) and shows the form read-only in a dialog. The demo's categories use it.

**T8.6 notes**

- **Rate limits:** `ActionDefinition::rate_limit(n)` allows `n` runs a minute (Filament's `rateLimit(int)`) as a `laravel::rate_limit::Limit`, so a zero panics at boot. Record and bulk actions share it. The run counts after the policy check and before validation, with `rate_limit::attempt` under the panel, resource, action, user ID and, for a record action, the route key. That is Filament's per-record scope, keyed by the user, as the framework's `Throttle` keys a signed-in client, rather than Filament's IP.
- **429 with a toast:** a run over the limit returns `TooManyAttempts`, so the response is a `429` with `Retry-After` and the `X-RateLimit-*` headers. First it flashes a danger toast ("Too many attempts", "Please try again in :seconds seconds."). The error page's response carries that flash. The renderer's global `httpException` listener shows the toast for a `429` that has one and cancels the visit, so the page and an open modal stay put. A `429` without a toast, such as a throttled login, still renders the error page.
- **`halogen::Color`:** it is re-exported at the crate root from `halogen_schema`, and no `table::columns` path is left.

## Acceptance

- Demo actions work end to end:
  - "Publish", a row action with confirmation;
  - "Change author", a modal with a relationship select;
  - "Publish selected", a bulk action with one record denied.
- An action is hidden on records where its policy denies, and a forced request gets 403.
- A rate-limited action returns 429 with a toast.
- Running an action dispatches `ActionRan`, and a bulk action dispatches `BulkActionRan` (`assert_write_event`).
- A test that calls `call_action::<Unpublish>()` for an action that doesn't exist fails to compile (trybuild).
