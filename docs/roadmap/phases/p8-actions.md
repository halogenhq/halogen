# P8: Actions and modals

- **Milestone:** M3
- **Status:** todo
- **Depends on:** P7, R2, P22 (write events and typed URLs)
- **Effort:** about 10 d

Builders target the R2 schema keys `record_actions`, `toolbar_actions` and `header_actions`, which use the Filament 6.x names (D10). The full source list is in `docs/research/filament-parity-2026-12-02.md`, section 5, and the typed shape in `docs/research/rust-first-differentiators-2026-12-02.md`, section 3.5.

**Why not Filament's shape (D23, D26):** Filament identifies actions by string in code and tests (`F5/packages/actions/src/Testing/TestsActions.php:84`). Halogen's action ID becomes part of the wire contract at P18, so it is derived from a type, and a renamed action or a mistyped input fails `cargo check`.

| Task | Scope | Status |
|---|---|---|
| T8.1 | Action API (the trait is sketched below):<br>- an action is a type implementing `halogen::Action<R>`, with `type Input`, `fn definition()`, `async fn authorize` and `async fn handle`;<br>- `Input` is `#[derive(halogen::Input)]` and `Serialize + DeserializeOwned`, so P39 can queue it; `ActionDefinition::schema([..])` declares the modal fields over its typed keys;<br>- `ActionDefinition` carries the label, icon, color and `requires_confirmation()`, plus the per-record `.visible(\|r\| ..)` and `.disabled(\|r\| ..)` closures;<br>- `authorize` calls a policy ability, and `Access::deny` messages become authorization tooltips;<br>- the wire ID is the kebab-case type name, produced by a small derive, so a rename shows in the schema snapshot;<br>- a trait rather than an attribute macro, which keeps the proc macro small;<br>- `handle` returns `ActionResult { notification, redirect }`, with the T22.3 typed URL;<br>- routes go to `http/handlers/action_runs.rs` (`store`), which dispatches `ActionRan` (T22.5). | todo |
| T8.2 | Modals:<br>- props: `modal_heading`, `modal_description`, `modal_submit_action_label`, `modal_icon`, `modal_width`;<br>- `slide_over()`;<br>- a confirmation dialog;<br>- loading and result states. | todo |
| T8.3 | Presentation and grouping:<br>- `.button()`, `.link()`, `.icon_button()` and `.tooltip()`; `.icon_button()` requires a label or tooltip (T35.3);<br>- `ActionGroup` and `BulkActionGroup`, so the row menu becomes schema-driven;<br>- URL-only actions are `UrlAction::new(label).url(..)`, with no handler and no endpoint, a scheme allow-list and `open_url_in_new_tab()`. | todo |
| T8.4 | Bulk actions:<br>- `BulkAction<R>` uses the same trait, with `Input: Serialize + DeserializeOwned` so P39 can queue it;<br>- each record is authorized by default;<br>- results come back as a `BulkOutcome` summary toast, and `BulkActionRan` is dispatched;<br>- records are processed in chunks;<br>- `deselect_records_after_completion()`;<br>- the schema carries the `queued` key (reserved in R2.1), which is false in v1. | todo |
| T8.5 | Built-in actions:<br>- `EditAction`, `ViewAction` (`in_modal()`), `DeleteAction` and `DeleteBulkAction` are types implementing the trait;<br>- `DeleteAction` is the default header action on the Edit page;<br>- per-record availability is sent as `recordActions: { [key]: ActionId[] }`. Built-in IDs are a ts-rs union. Host IDs are `string` on the wire, because the prebuilt bundle can't know them, but Rust can't produce an ID that doesn't exist. | todo |
| T8.6 | `.rate_limit(n)` through the framework limiter. `halogen::Color` moves up from `table::columns`. | todo |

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

- **Per-record state:** a record's actions reach the page as `recordActions: { [key]: { [name]: RecordActionState } }`, from `Actions::states`, rather than `ActionId[]`: a state carries what an ID list can't, a disabled action's authorization tooltip (T8.1) and a URL action's URL for that record. An action that a record hides has no state.
- **Relationship selects in modals:** an action's input isn't a model, so `Select::relationship(ChangeAuthorInput::user_id, User::name)` chooses among the records of the form's relationship select of the same column and title. It searches through that select's options endpoint, the run checks its value as a save checks the form's, and `Panel::resource` fails at boot when the form has no such select. The related resource's query scope and policy bound both alike, with no second options endpoint.
- **One modal per page:** a run re-renders its record, which remounts the row's cell and may take the trigger away, so the table holds the modal (`useActionRunner`), and the focus falls back to the row's first control or the table's caption. The modal's chunk loads when it first opens.
- **Row menu:** the row's Edit and Delete join the last `ActionGroup` whose trigger is the default "Open actions" icon button, until T8.5 makes them actions.

## Acceptance

- Demo actions work end to end:
  - "Publish", a row action with confirmation;
  - "Change author", a modal with a relationship select;
  - "Publish selected", a bulk action with one record denied.
- An action is hidden on records where its policy denies, and a forced request gets 403.
- A rate-limited action returns 429 with a toast.
- Running an action dispatches `ActionRan`, and a bulk action dispatches `BulkActionRan` (`assert_write_event`).
- A test that calls `call_action::<Unpublish>()` for an action that doesn't exist fails to compile (trybuild).
