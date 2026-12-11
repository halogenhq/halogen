# P53: Activity log

- **Status:** in progress
- **Effort:** about 8 d (estimate)
- **Source:** `roadmap/research/v1-audit-2026-12-04.md` (ACT-27, and section 8, decision 3); D25, D34

- **Milestone:** M6
- **Depends on:** P22 (write events, D25), P8 (`ActionRan`, `BulkActionRan`), P33 (View page sections), P49 (T49.5's `TableSource`), P46 (T46.3's `halogen:prune`, T46.4's security events)
- **Priority:** must-v1 (the maintainer's decision of 2026-12-04 put the audit trail in core, free)
- **Goal:** every panel write and action is recorded: who did what to which record, when, and which fields changed. A record's View page shows its timeline with a diff per change, and a panel page lists and filters all activity. Today the write events carry this data (D25), but each host stores it itself, as the demo's hand-written `AuditEntry` does (`rust/examples/demo/src/listeners.rs`). Nova ships an action log ([defining actions](https://nova.laravel.com/docs/v5/actions/defining-actions)); Filament has none in core.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T53.1 | **Recording and store.** See the notes below. | `rust/halogen/src/activity_log/{mod,listeners,store}.rs` (new), `rust/halogen-macros/src/activity_log.rs` (new), `rust/halogen-macros/src/{lib,args}.rs`, `rust/halogen/src/panel.rs` (`activity_log`), `rust/halogen/src/console/install.rs` | done |
| T53.2 | **Record timeline and diffs.** A record's View page gains an Activity section, shown to users whom the resource's optional `view_activity` policy method allows (`view` by default). It is an `inertia::optional(..)` prop rendered in `<WhenVisible>` (D33), in cursor pages of 20, newest first. Each entry shows the actor's avatar and name, what happened (created, updated, deleted, an action's label, or a bulk action's label with its record count), the time relative to now with the exact time in the panel's zone on hover, and a diff per changed field: its label, then the old and new values formatted as its column or entry would be (`lib/format.ts`). Masked values read "changed", and long and rich text collapse behind "Show the change". The changes are narrowed when read to the fields the viewer may see now (the projection and `visible_for`), not only those the actor saw. Demo: the Post View's Activity: the writer's edits, the reviewer chosen, the editor's Publish. | `rust/halogen/src/activity_log/timeline.rs` (new), `rust/halogen/src/http/handlers/resources.rs` (the View prop), `rust/halogen-schema/src/activity.rs` (new), `packages/react/src/components/activity-timeline.tsx` (new), `packages/react/src/pages/Resources/View.tsx`, `rust/halogen/resources/lang/en.json` (`activity.*`) | done |
| T53.3 | **The panel's Activity page and filters.** `{panel}/activity` (`activity::index`), in navigation for users whom the host's ability allows (`Panel::activity_log::<ActivityEntry>().page(AdminPolicy::view_activity)`): a table over the store through P49 T49.5's `TableSource`, newest first, filtered by actor, resource, event and date range, searched by record key, and expanding a row to its diff (P48 T48.4's `expand`). An entry whose record the viewer may not `view` is left out, and a deleted record's entry links nowhere. A record's timeline links to the page filtered by that record. Demo: admins review the day's changes; the Staff View links to the page filtered by that staff member. | `rust/halogen/src/activity_log/page.rs` (new), `rust/halogen/src/http/handlers/activity.rs` (new), `rust/halogen/src/routes.rs`, `rust/halogen/src/navigation.rs` | done |
| T53.4 | **Test kit, retention and demo (D35).** See the notes below. | `rust/halogen/src/testing/activity_log.rs` (new), `rust/halogen/src/testing.rs`, `rust/halogen/src/console/prune.rs`, `rust/halogen/docs/activity-log.md` (new), `rust/examples/demo/src/models/activity_entry.rs` (new), `rust/examples/demo/src/models/audit_entry.rs` (removed), `rust/examples/demo/src/listeners.rs`, `rust/examples/demo/src/admin/mod.rs`, `rust/examples/demo/database/**`, `rust/examples/demo/tests/posts/write_events.rs`, `rust/examples/demo/tests/activity/**` (new), `rust/examples/demo/e2e/activity.spec.ts` (new), `rust/examples/demo/README.md` | done |
| T53.5 | **The Activity page's place and links.** `activity_log_page` takes a navigation group and sort, or `NavigationItem::activity()` places it, since its item leads the sidebar in no group today (`rust/halogen/src/navigation.rs`); a typed URL of the page with a preset actor filter; and a crate test that a resource with `without_activity_log` records nothing and shows no timeline. Demo: the item under Administration, and a staff member's View page, which links to the Activity page filtered by that member. | `rust/halogen/src/{panel,navigation}.rs`, `rust/halogen/src/activity_log/{page,listeners}.rs`, `rust/examples/demo/src/admin/{mod,resources/staff}.rs` | todo |

**T53.1 notes**
- **Panel:** `Panel::activity_log::<ActivityEntry>()` turns the log on; `#[halogen::resource(.., without_activity_log)]` leaves a resource out.
- **Recording:** Halogen's own `#[listener(at_dispatch)]` listeners on `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` (D25) write an entry inside the write's transaction, so it commits or rolls back with the write (`LR/docs/events.md:376-396`). T46.4's security events are recorded too, with their actor and no record.
- **An entry** holds the actor's key, the panel, the resource, the record's key, the event (`created`, `updated`, `deleted`, or the action's wire ID, D26), a batch ID that a bulk run's entries share, the changes as the events carry them (projected and masked, D25) and the time.
- **Store:** host-generated, as P13's notifications keep `halogen` driver-free. `#[halogen::activity_log(user = User)]` on the host's model implements the store with typed queries. `halogen:install --activity-log` writes the model and the `activity_log` migration: a ULID `id`; `user_id` of the user's key type, nullable, set to null when the user is deleted, so the record of what happened outlives the account; `panel`, `resource`, `record_key`, `event`, `batch`, `changes` JSON and `created_at`; indexes on `(panel, resource, record_key, created_at)` and `(user_id, created_at)`.

**T53.4 notes**
- **Assertions:** `halogen::testing::ActivityLogAssertions` reads the panel's store: `app.halogen().assert_activity_logged::<PostResource>(&post.id, |entry| entry.event == ActivityEvent::Updated && entry.changed("title"))` and `assert_activity_not_logged::<PostResource>(&post.id)`.
- **Retention:** `Panel::activity_log_retention(Duration)`; P46 T46.3's `halogen:prune` deletes older entries.
- **Docs:** a guide page, which says that writes outside the panel (host code, jobs) aren't recorded, since only the panel dispatches the write events.
- **Demo:** the `AuditEntry` model, its listeners and their test go (D36); `tests/posts/write_events.rs` asserts with the new helpers; the coverage map's write-events row points at the activity log and the Redirects plugin's listener; a year's retention in the demo's schedule.

**As built**
- **The page's ability** goes through `Panel::activity_log_page(ability)` rather than `.page(..)`, which `Panel::page::<P>()` already names; the panel fails to boot when it's called without `activity_log::<S>()`, or when a resource or page takes the slug `activity`.
- **The page's cost.** No store query expresses each record's `view` policy, so the page reads the entries 100 at a time by key and keeps those the viewer may see. It counts nothing, with previous and next alone, and a deep page reads every entry before it.
- **The changes a viewer may see** are narrowed to the fields of `form_for(user)`, the hidden fields of a repeater's items and a builder's blocks included.

**Acceptance**
- A save that rolls back leaves no entry (feature test).
- A bulk approve of 20 comments records 20 entries with one batch ID (feature test).
- A writer's change to a post's fee is in the admin's timeline, and never in a Viewer's props (feature test).
- The Activity page filters by actor, resource, event and date, and leaves out entries of records the viewer may not view (feature test).
- `halogen:prune` deletes entries past the retention and no others (feature test).
- The Post View's Activity section loads only when it scrolls into view, and passes axe (E2E).

**Design notes**
- **Why in core (D34):** the maintainer decided on 2026-12-04 that the audit trail, its timeline and diff UI and its filters ship in core, free. The write events already carry the data, so the log is a listener, a store and two views on top of a contract Halogen owns.
- **Why from the write events:** they are dispatched inside the write's transaction, and panel writes stay instance writes (D25), so every panel write is recorded once, and none is recorded that didn't commit.
- **Narrowed when read:** an entry keeps the changes that the projection allowed when it was written, already masked, and each read narrows them to what the viewer may see then, so a later change of policy hides old values too.
- **One user type, one foreign key,** as P13's notifications: a panel serves one user type (`Panel<U>`).
- **Shared wiring.** `panel.rs`, `routes.rs`, `install.rs`, `prune.rs`, `en.json` and the demo's `admin/mod.rs` also take other phases' changes in wave P; the README's scheduling notes give each to one lane.
