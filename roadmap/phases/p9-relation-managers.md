# P9: Relation managers

- **Milestone:** M3; the v1 audit additions (T9.4–T9.6) in M6
- **Status:** in progress
- **Reopened:** on 2026-12-04 by the v1 audit (`roadmap/research/v1-audit-2026-12-04.md`); its additions are T9.4–T9.6, and the earlier tasks stay done.
- **Effort:** +7 d for the v1 audit additions
- **Depends on:** P8, P22

| Task | Scope | Status |
|---|---|---|
| T9.1 | `#[halogen::relation_manager(relationship = User::posts)]`:<br>- `table()` and `form()` scoped to the owner record, with the owner key filled in automatically;<br>- the owner is authorized (`update` on edit, `view` on View), the related resource's policies and `query` scope apply;<br>- `AttachAction`, `DetachAction`, `AssociateAction` and `DissociateAction`;<br>- the `relationship = User::posts` argument is the relation-typed form (D21);<br>- **lazy by default (D33):** manager tables are sent as `inertia::optional(..)` (`REG/inertia-laravel-rust-0.1.1/src/props/mod.rs:317`) and rendered in `<WhenVisible>` with a Skeleton fallback (`LR/docs/inertia.md:301-320`). Every partial reload re-checks the owner's authorization, the related resource's authorization and the `query` scope. `RelationManager::eager()` opts out, and a deep link to a manager tab forces the load | done |
| T9.2 | React:<br>- tabs under the edit form, each with an embedded data table and a create/edit modal;<br>- table state lives in a namespaced query string (`posts[page]`) through a namespaced `TableQuery::parse`, which P11 table widgets reuse;<br>- managers are read-only on the View page | done |
| T9.3 | `make:halogen-relation-manager User posts --generate` | done |
| T9.4 | **Manager actions (RM-01, RM-05, RM-06).** A manager's `record_actions`, `header_actions` and `toolbar_actions` take the typed `Actions<M>` and `BulkActions<M>` that resources take, so `impl Action<PostsRelationManager> for Publish` works, with built-in `ViewAction` (in a modal), `DetachBulkAction`, `DissociateBulkAction` and `DeleteBulkAction`; each run is authorized by the owner's ability plus the related resource's policy and scope. The manager's modals take the action modal options (slide-over, width, steps) and "create another", and its create button says "New {label}". Demo: Publish in Staff → Posts; detaching several tags in Post → Tags; Cancel meetup in Venue → Meetups, in a slide-over. | done |
| T9.5 | **Pivots and pickers (RM-02, RM-03).** A typed pivot column set on `belongs_to_many` (an upstream ask first if laravel-rust has no pivot columns: verify), `AttachAction::schema(..)` over pivot columns, a pivot-aware EditAction and pivot columns in the manager's table; attach pickers with `preload`, `search_columns`, `options_scope`, `allow_duplicates` and `pick_from_table`. Demo: Staff → Beats with "lead editor" and "since"; Post → Tags searched by handle or name. | done: the pickers, `pick_from_table` with P28 T28.4's dialog (Staff → Reviews and Beats, case `relation-managers/pick-from-table`), the join row's columns in the manager's table, the join-row form on `AttachAction`, and the join row's edit: a manager's `join_row_form` in Rust and `JoinRowForm` in Go also give its Edit and View modals the join row's fields, in a group under `join_row` that P66 T66.11's related values write in the save's transaction, and the boot refuses a field of the manager's own form named `join_row`. Staff → Beats edits a beat's lead and start beside its section (`tests/staff/relation_managers.rs`, `tests/staff/relation_managers_test.go`). The repeater over a `#[belongs_to_many]` relation's join rows, which P32 T32.6 moved here as `belongs_to_many_pivot`, is `Repeater::belongs_to_many(relation, title)` in Rust and `form.NewBelongsToManyRepeater(&relation, title)` in Go: a select of the related record heads each item, its key under the related model's key column, beside the join row's fields that `schema` lays out, and a save syncs the links with each join row's values inside its transaction, the macro's `LinkFact::rows` in Rust and the related value `joinRowsValue` in Go. It is under the coverage map's Not placed, since Staff → Beats already edits the magazine's one join row with columns; a desk panel of each edition's tests covers it (`tests/staff/join_row_repeater.rs`, `tests/staff/join_row_repeater_test.go`) |
| T9.6 | **Manager tabs (RM-04).** A lazy `badge(\|owner\| ..)`, `RelationGroup`, `visible(\|owner\| ..)` and `combine_with_form_tabs()`; a single manager renders as a section under a heading; the heading and header actions share one row, and search and Columns the next. Demo: Posts (12) and Reviews (3) on the Staff edit page; Post → Tags as a section. | done |
| T9.7 | **Extra inputs and form locks in managers.** `#[halogen::relation_manager]` takes the resource's `input = ..` (typed extra inputs, received by its hooks) and `fn form_locked(record, user)`, checked on the related record that the update locks, as a resource takes them (`rust/halogen-macros/src/relation_manager.rs`). The edit modal of a locked record shows the read-only form under the reason (`lockedForm` in the edit endpoint's JSON), with nothing to save. Demo: no manager of The Forge needs either yet; the first whose form does uses it there, and until then it waits here rather than in the "Not placed" list. | done |

**T9.6 notes**

- **Badges and visibility are functions of the manager**, `async fn badge(owner: &User) -> laravel::Result<Option<Badge>>` and `fn is_visible(owner: &User) -> bool` in its `impl` block, rather than closures stored on a builder as the task's `badge(|owner| ..)` and `visible(|owner| ..)` read: an `async` closure can't be stored without boxing, and the function form matches a resource's `navigation_badge`. A badge loads after the page as the deferred prop `relationManagerBadges`; a manager that `is_visible` hides has no tab, and its endpoints answer `404`.
- **Header actions** hold only Create, Attach and Associate; a record-less host action doesn't go in a manager's header.
- **`RelationGroup`'s name** is the slug of its label, and names its tab in `?relation=`.
- **Not placed:** `RelationGroup`, `combine_with_form_tabs`, `allow_duplicates`, the header's `slide_over` and `modal_width`, and `DissociateBulkAction` are in the demo's "Not placed" list, with unit tests and Vitest covering them.

## Acceptance

- The demo user edit page manages that user's posts, including attaching and detaching tags.
- An owner the user can't update gets 403.
- A related record outside the related resource's scope is invisible.
- A manager's table is absent from the first response and loads when its tab becomes visible. A partial reload by a user who has lost access to the owner gets 403.

**Acceptance of the v1 audit additions**
- A host action in a manager is refused when the owner's ability or the related policy denies (feature test).
- Attaching a tag with pivot data writes it in the sync's transaction, and a failure rolls both back.
- A manager tab's badge is absent from the first response and loads with the tab.
