# P8: Actions and modals

- **Milestone:** M3; the v1 audit additions (T8.7–T8.12) in M6
- **Status:** todo
- **Reopened:** on 2026-12-04 by the v1 audit (`docs/research/v1-audit-2026-12-04.md`); its additions are T8.7–T8.12, and the earlier tasks stay done.
- **Depends on:** P7, R2, P22 (write events and typed URLs)
- **Effort:** about 10 d (+14 d for the v1 audit additions)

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
| T8.7 | **Resource page actions (ACT-01).** `index_header_actions`, `create_header_actions`, `edit_header_actions` and `view_header_actions` take typed `Actions<Self>`, defaulting to today's (Delete on Edit, Edit on View) plus View on Edit when the resource has a View page. A record-less `ResourceAction<R>` (`authorize(user)`, `handle(user, input)`) runs at `/actions/{name}` without a key. Toolbar actions mix `Action` and `BulkAction`, and a bulk action shows disabled with a hint until rows are selected. `ExportAction` and `ImportAction` become built-in resource actions, placed like any other. Demo: Publish, Change author and Open original in the post's Edit and View headers; Import, Export and "Sync partner feed" on the Posts list; Send on the Issue View. | todo |
| T8.8 | **Actions in forms (ACT-02).** `.hint_action::<A>()`, `.prefix_action::<A>()` and `.suffix_action::<A>()` on fields, and `Actions::new().add::<A>()` as a form component, where `A: FormAction<M>` receives the typed form state and returns typed changes through T7.4's patch. A client-only variant takes a typed transform, never a JavaScript string. Authorized per record as record actions are. Demo: Staff `api_token` Regenerate and copy; Venue "Locate on map"; Post `slug` "Generate from title"; Settings "Send test email" beside the mail address. | todo |
| T8.9 | **Modal content and flow (ACT-03–ACT-05, ACT-15, ACT-16).** `fn fill(record, user) -> Input`, served when the modal opens as an optional prop authorized like the run; `content(Infolist<M>)`, `modal_heading_with` and `modal_description_with` evaluated per record; `steps([..])` with local step state (no query key) and Precognition on every action endpoint; unsaved-changes alerts on dirty modals, `without_closing_by_clicking_away()`, slide-over position, icon color, sticky header and footer, alignment; typed `extra_footer_action::<A>()` whose input reads the parent's validated input, with stacked modals and focus returned. Demo: ChangeAuthor opens with the current author; Approve shows the comment; "Schedule a meetup" on the Venue View as a wizard; Publish's "Schedule instead". | todo |
| T8.10 | **Results and bulk (ACT-08–ACT-11).** `ActionResult` gains a streamed download (the action declares `.downloads()`), `redirect_external` through `inertia::location` and `open_in_new_tab`, keeping the scheme allow-list; `BulkCollectionAction<R>` handles the authorized set once, under the same cap and P39's queueing; typed `Skip(reason)` and `Fail(reason)` grouped in the toast, notification titles and `.atomic()`; a built-in `ReplicateAction` through the form minus excluded columns, authorized by `create`, dispatching `RecordCreated` and redirecting to the copy. Demo: Staff "Download fee statement"; Subscribers "Email the selected subscribers"; PublishSelected's "3 were not ready"; Meetups "Duplicate as next month's meetup". | todo |
| T8.11 | **Presentation (ACT-06, ACT-07, ACT-12–ACT-14, ACT-17, ACT-18).** Every `Color` maps to a button style through P44's tokens, solid or `.outlined()`, with a test per view; `label_with`, `icon_with` and `color_with` per record; nested, divided groups with placement, width and height, and `button_group()`; badge triggers, count badges, size, icon position and `labeled_from`; `authorization_notification()` and a fallback message; deep links (`?action=publish&record=12`) that open the modal after the page's own authorization and never run a modal-less action; `rate_limit_with(Limit)` and `rate_limited_notification`. Demo: Publish in success and Mark as spam in warning; Feature and Unfeature as one action on posts; "Pending" with a count in the Comments header; the reviewer's "Review now" notification opens Publish. | todo |
| T8.12 | **Selection bar and row actions (ACT-19–ACT-23).** Two or three bulk actions as buttons with an overflow menu, in a bar that overlays the table (at the bottom on touch screens) and stays in view, with "Select all matching" merged in; row actions in stable slots, with one default (the row opens the record, secondary actions in a trailing menu, no inline destructive links); solid danger confirms that name what goes, action-specific copy, and focus on the heading or primary button unless a field opts in; disabled reasons linked by `aria-describedby` and shown on tap; `Table::selectable()` and `access_selected_records()` with typed keys. Demo: the Comments queue; Posts "Copy category to selected". | todo |
| T8.14 | **Outcomes, partial success and read identifiers (Filament spec S-RD-04, S-AC-16, S-AC-20, S-AC-21; D55).** Per-record bulk outcomes, partial success of one record, typed result data beside the presentation, and `requires_version()` on record and bulk actions. See the D55 notes below. Files: `crates/halogen/src/action/{mod,bulk,definition}.rs`, `crates/halogen/src/http/handlers/{action_runs,bulk_action_runs,resource_action_runs}.rs`, `crates/halogen-schema/src/action.rs`, `packages/react/src/components/actions/**`, `crates/halogen/src/testing/**`, `examples/demo/src/admin/actions/{publish,publish_selected}.rs`, `examples/demo/tests/posts/**`, `examples/demo/README.md`. | todo |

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

**Acceptance of the v1 audit additions**
- A post's Edit header shows Publish to an editor and not to a writer whose post isn't ready, and a forged run gets 403 (feature test).
- The Staff `api_token` suffix action regenerates it and the field shows the new value without a reload (E2E).
- ChangeAuthor opens with the current author, and a half-filled modal warns before it closes (E2E).
- A download action streams its file, and a `javascript:` redirect is refused (unit test).
- On a 390 px phone the Comments selection bar stays in view while scrolling, and selecting a row doesn't move the rows (E2E).
- `call_action::<ReplicateAction>()` creates a copy through the form and dispatches `RecordCreated` (`assert_write_event`).

**D55 additions (Filament's specification)**

On 2026-12-05 D55 made Filament's cross-language specification v1's parity contract (`docs/research/filament-spec-2026-12-05.md`), and T8.14 closes its action gaps, about 2.5 d.

**T8.14 notes**
- **Per-record outcomes:** a bulk run's `BulkOutcome` holds one `RecordOutcome` per selected route key: `Succeeded`, `Rejected(reason)` (its `authorize`, its definition's `visible` or `disabled`, or a `Skip`), `Failed(reason)` (a `Fail` or an error from `handle`, rolled back) or `NotAttempted(reason)` (the rest of an `.atomic()` run that rolled back, or of a run that stopped at its time limit, P39 T39.1). The counts and grouped reasons of today's toast derive from them, and the toast's body names the records by title, up to a cap. P55 T55.8 and P59 T59.4 return the whole list.
- **Partial success of one record:** `ActionResult::partial(completed, incomplete)` reports the steps an action finished and those it didn't, each a label with an optional reason, for an action that does useful work before a later step fails. The panel shows it as a warning that lists both, never as a success.
- **Data beside presentation:** `ActionResult::data(value)`, with `value: impl Serialize`, carries the action's application data. The panel's toast, redirect and download stay presentation; the agent and API interfaces return the outcome and the data instead of the toast's words.
- **Read identifiers:** `ActionDefinition::requires_version()` makes a record action carry the version token (D24) of the record as the page or row showed it, and a stale one is refused before `handle`, with the conflict message, and runs nothing. A bulk action that requires versions takes them per key from the list's rows, and a record changed since is `Rejected` ("changed since you selected it"); "select all matching" carries no versions, so such an action runs on chosen rows only.
- **Test kit (D35):** `call_bulk_action(..)` returns the outcome, with `assert_outcome(key, Outcome::Rejected)`, and `call_action(..)` gains `assert_partial()`.
- **Demo:** `Publish` requires the version the editor reviewed, so a writer's edit after the editor opened the post refuses the publish with "The post changed since you opened it"; `PublishSelected` reports which posts it published, which it rejected as not ready, and which failed.

**Acceptance of the D55 additions**
- Publishing a post that its writer changed after the editor opened it writes nothing and shows the conflict (feature test).
- A bulk run's outcome lists each selected key once, as succeeded, rejected, failed or not attempted, and an atomic run that fails reports the records it rolled back as not attempted (feature test).
