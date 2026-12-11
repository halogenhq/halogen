# P7: Field conditions and dependent options

- **Milestone:** M3; the v1 audit additions (T7.4–T7.6) in M6
- **Status:** in progress
- **Reopened:** on 2026-12-04 by the v1 audit (`roadmap/research/v1-audit-2026-12-04.md`); its additions are T7.4–T7.6, and the earlier tasks stay done. T7.6 holds what T7.4 left to the forms that send their state through other routes.
- **Effort:** +8 d for the v1 audit additions
- **Depends on:** P5; T7.3 also depends on R4

Visibility, required and disabled state are evaluated in the browser without a server round trip. The server evaluates the same expressions when validating. Filament expresses this with JavaScript strings (`hiddenJs`) that its server ignores. Halogen uses one typed expression on both sides (D23), so `visible_when`, `required_when`, `disabled_when` and `derive_from` are Halogen's own names.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T7.1 | `field(Post::published).is_true()`, `.eq(v)`, `.is_in(..)`, `.filled()` and `.and()`/`.or()`/`.not()` build `Expr`, which drives `visible_when`, `hidden_when`, `required_when` and `disabled_when`.<br>- The server resolves conditions against the effective values, with create defaults applied first.<br>- Hidden and disabled fields are neither required nor written.<br>- A cycle of conditions is rejected when the form is checked at boot. | `rust/halogen/src/form/{expr,rules,input}.rs` | done |
| T7.2 | `packages/core/src/expr.ts` evaluates conditions over live form values. Rust and TypeScript share one fixture, `fixtures/expr-cases.json`. | `packages/core/src/expr.ts`, `form-renderer.tsx` | done |
| T7.3 | Dependent options: `Select::new(Post::city_id).options_from(Post::country_id, \|country: i64\| async move { .. })`. The closure returns `(value, label)` pairs for the parent's value, typed by the parent column through `ParentValue` (an `Option` column's inner type), so it covers a database query and a static mapping alike, as Filament's `options(fn (Get $get) => ..)` does.<br>- Options come from the field-options endpoint, called with the parent value (`?parent=`).<br>- The client debounces requests and clears stale values.<br>- The server checks `exists` together with the parent scope: it reruns the closure for the parent value it writes (or the record's) and rejects a choice outside it, except on an edit that keeps both. An edit that changes only the parent checks the choice the record keeps, so a category can't change under another's subcategory.<br>- Runs on R4's form store. | `form/fields/select.rs`, `http/handlers/field_options.rs`, `fields/select.tsx` | done |
| T7.4 | **Server-side reactivity (FRM-01).** See the notes below. | `rust/halogen/src/form/{live,state}.rs` (new), `rust/halogen/src/http/handlers/form_states.rs` (new), `rust/halogen/src/routes.rs`, `rust/halogen/src/testing/form_state.rs` (new), `packages/react/src/lib/form-store.ts`, `packages/react/src/hooks/use-live-field.ts` (new) | done |
| T7.6 | **Live fields beyond a resource's form.** Each form that T7.4's boot check refuses a live field in sends its state through a route of its own, authorized as its own submit: an action's modal (as the action's run), a schema page (as its `submit`), a relation manager's create and edit forms (as their saves), and a repeater's or builder's item, whose hook reads and sets the item's fields by its path. Done: the items (`update_state` by path, `Items::item_at`), the schema pages (`{page}/form-state`, `form_states::pages`), the relation managers (`.../relations/{relation}/form-state`) and the renderer's live endpoints of each, with the action modal's endpoint wired to `{action URL}/form-state`. Left: the action modal's server side, a runner entry beside `upload_rules` (`ResourceActions` and the page and relation manager runners) that finds the action's form, authorizes the run and calls `update_state`, its routes for record, record-less, bulk, relation-row and page actions, and dropping `live_fields_problem` from `check_modal` (`action/run.rs`). Demo: the Issue story block fills its title, its summary from the post's excerpt and, for a syndicated post, its URL from the post it chooses (`tests/audience/issues.rs`). | `rust/halogen/src/form/state.rs`, `rust/halogen/src/http/handlers/{action_runs,pages,relation_managers}.rs`, `rust/halogen/src/form/fields/{repeater,builder}.rs`, `packages/core/src/form-store.ts`, `packages/react/src/lib/form-store.ts` | blocked: the action modals' server side (Left above) isn't built, so their live fields are still refused at boot |
| T7.5 | **Richer conditions and parents (FRM-02, FRM-03).** Typed `gt`, `gte`, `lt` and `lte` on number and date values, `blank`, `contains`, `starts_with`, `count_gt` and comparisons between fields (`field(Meetup::reserved_seats).gte(field(Meetup::capacity))`), bounded by the value type, in both evaluators and `fixtures/expr-cases.json`; `options_from` over a tuple of parents, validated against each. Demo: a Meetup Callout once the reserved seats reach the capacity. | `rust/halogen/src/form/expr.rs`, `packages/core/src/expr.ts`, `rust/halogen-schema/fixtures/expr-cases.json`, `rust/halogen/src/form/fields/select.rs` | done |

## Acceptance

- In the demo, `published_at` shows only while `published` is on, with no request while toggling (E2E).
- A request that omits a defaulted controller can't write a disabled field or skip a required one (feature tests).
- A cyclic condition fails `Form::check`.
- The Rust and TypeScript evaluators agree on every shared case.

**T7.4 notes**
- **API:** `.live()`, `.live_on_blur()` and `.live_debounced(Duration)` on every field, and `.after_state_updated(|state: &mut FormState<M>, user| async ..)`. `FormState<M>` has typed `get(col)` and `set(col, value)` over `ModelColumn<M>`, and patches options and schema props (hidden, required, disabled) of named fields.
- **Transport:** a changed live field posts the form's state to `POST {panel}/{resource}/form-state` (action `create` or `update`, with the record's key on edit), authorized and projected as a save is, on D29's Precognition path, so nothing is written. The answer is a typed patch merged into the R4 store; an answer older than the latest request is dropped.
- **Why not Filament's shape:** Filament re-renders the whole Livewire component on every live change. Halogen sends one typed patch and keeps `Expr` for the zero-latency cases, so a field can use both.
- **Where:** a resource's create and edit forms. A live field anywhere else fails the boot until T7.6 gives that form its route.
- **Throttle:** the route shares the 60 a minute per user of D29's Precognition requests, whatever headers a request sends.
- **Test kit (D35):** `app.halogen().form_state::<MeetupResource>(..).set(Meetup::venue_id, 3).assert_set(Meetup::capacity, 120)`.
- **Demo:** Meetup `venue_id` fills `capacity` from the venue. The Issue story block's fill is T7.6's.

**Acceptance of the v1 audit additions**
- Choosing a venue fills the capacity with one request and no write (feature test with the query listener, E2E).
- A live update on a record the user can't update gets 403.
- The Rust and TypeScript evaluators agree on every new operator case.
