# P39: Durable background work

- **Status:** in progress
- **Effort:** 6.5 d (+2 d for the v1 audit additions)
- **Source:** `roadmap/research/rust-first-differentiators-2026-12-02.md`

- **Milestone:** M6
- **Depends on:** P8 (typed actions), P13, P17. P38 T38.1 is optional: it pushes progress over a live prop, and `usePoll` is the fallback.
- **Priority:** must-v1 (moved into v1 by the maintainer's decision of 2026-12-04)
- **Goal:** long bulk actions and imports run off the request, authorize every record, and survive worker restarts, using public framework APIs only. Queued and durable paths are generated per resource in the host crate, so the `halogen` crate stays driver-free.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T39.1 | **Queued actions and bulk actions.** `Action::queued()` and `BulkAction::queued()` run as chunked, re-authorized queue batches with progress and cancel. See the notes below. | `rust/halogen-macros/src/resource/**`, `rust/halogen-macros/src/action.rs`, `rust/halogen/src/action/queued.rs` (new), `packages/react/src/components/action-progress.tsx` (new) | done |
| T39.2 | **Durable imports on a host-generated workflow.** P17's batch import becomes a resumable workflow. See the notes below. | `rust/halogen-macros/src/import.rs` (new), `rust/halogen/src/import/workflow.rs` (new) | done |
| T39.3 | **Fake assertions (D35).** `assert_action_queued::<Publish>()` and `assert_bulk_batch(n)` over `queue::fake()`, and `run_import_workflow(..)` over the workflow test helpers. | `rust/halogen/src/testing/queue.rs` (new) | done |
| T39.4 | **Queued export on key ranges (PF-17).** The export is planned as key ranges snapshotted at dispatch, each job keyset-paged within its range; jobs append parts that `finish` concatenates as streams, with a streaming XLSX writer (verified on crates.io); parts are cleaned up on failure and timeout; T38.2's bench asserts its memory. Demo: the Posts export above the 50k cap. | `rust/halogen/src/export/queued.rs`, `rust/halogen-macros/src/resource/**` (export jobs) | done |
| T39.5 | **Queued actions in relation managers, and their boot check.** A `.queued()` action of a relation manager answers `404` at dispatch, since `Resource::queue_run` is generated for a resource's own record and toolbar actions alone: the relation manager's macro generates its job, re-authorized through the owner and the related resource's policy. A panel with a queued action and no `database_notifications` fails to boot, as one with a queued export does, rather than at dispatch through `can_send()`. Demo: no relation manager of The Forge needs a queued action yet, so it stays under Not placed; the boot check covers Issues' Send and Subscribers' Unsubscribe. | `rust/halogen-macros/src/resource/**`, `rust/halogen-macros/src/relation_manager.rs`, `rust/halogen/src/resource/**`, `rust/halogen/src/boot.rs` | done |
| T39.6 | **The durable import's tables in the installer and the doctor.** `halogen:install` writes the workflow tables' and the `imported_rows` table's migrations for a panel with an import, and `halogen:doctor` reports a missing one, as it does the activity log's table. Demo: the subscribers import (audience). | `rust/halogen/src/console/install/**`, `rust/halogen/src/console/doctor.rs` | done |
| T39.7 | **A relation manager's queued run in the test kit (D35).** `QueueAssertions::queued_run::<R>()` takes a resource (`R: Resource<U> + QueuedActions + Default`), so a test can't run the jobs of a relation manager's queued action, which `assert_action_queued` alone sees. Demo: none, as T39.5 says, since no manager of The Forge queues an action. | `rust/halogen/src/testing/queue.rs`, `rust/halogen-macros/src/relation_manager.rs` | done: `QueueAssertions::queued_relation_manager_run::<R, M, _>()` finds the last batch named `halogen.action.{R's slug}.{M's relation}.` whose jobs are `M::Job`, which the manager's own `QueuedActions` names (the macro's unit test) |
| T39.8 | **Tests of three queued paths.** Go's import that runs a chunk again after part of it was written adds no reader twice, which Rust's `a_chunk_that_runs_again_after_its_worker_stopped_skips_the_rows_that_it_wrote` checks and Go's tests don't (`go/imports.go` skips the written lines); in both editions, an in-request bulk run past its 20 s budget leaves the rest not attempted, of which Rust tests the budget's type alone; and in both, a relation manager's queued action runs through the test kit's helper, which no test calls. Demo: the subscribers' import for the first; fixtures for the others, since no manager of The Forge queues an action. | `go/examples/demo/tests/audience/imports_test.go`, `go/queued_test.go`, `rust/halogen/tests/**` | todo |

**T39.1 notes**
- **Opt-in:** synchronous stays the default, capped by D12's processing caps.
- **Generated jobs:** the macro generates one job per resource, because a `Queueable` can't be generic (`REG/laravel-rust-queue-macros-0.1.4/src/queueable.rs:74-78`).
- **Selection:** the selected keys are frozen at dispatch.
- **Chunks** run as a `queue::batch`, and each chunk re-authorizes every record.
- **Progress** comes from `find_batch`, and cancel uses `cancel_batch` (`REG/laravel-rust-queue-0.1.4/src/queue/batch.rs:498,520`).
- **Outcome:** a `BulkOutcome` notification is sent through P13, and `BulkActionRan` is dispatched (T22.5).
- **Input:** the action's `Input` is already `Serialize + DeserializeOwned` (P8, D26).
- **Schema:** the `queued` key was reserved in R2.1 and is set by `.queued()`.

**T39.2 notes**
- **Workflow steps:**
  - plan: count the rows and split them into chunks;
  - fan out with `queue::batch`, then wait with a single `run.wait_for` per batch, because an inbox fails after 1,000 reads (`LR/docs/workflows.md:861`);
  - finalize.
- **Run options:** `.unique("halogen.import.{user}.{slug}")` and `.purge_when_finished()`; cancel uses `workflow::cancel`.
- **Retry:** retrying from the failed step in the panel needs a public `workflow::retry`, which other contributors' open pull requests add (U9); without it, retry is documented as the framework's CLI command, and P66's Operations plugin takes it up if it ships.
- **Rows once:** P17's chunk job runs once at most (`tries = 1`), because a row's write isn't idempotent: an import without `resolve_record` would create the row twice, and an upsert would run its hooks twice. A resumed or retried chunk records each row's outcome with its write, in the same transaction, and skips the rows already written, with a test that replays a chunk after part of it was written.

**As built**
- **Imports keep a failed run's state.** The run isn't purged when it finishes, so `workflow:retry` resumes a failed step with its chunk files and its `imported_rows` receipts. The last step, `forget`, deletes them after the notification of a run that finished; a failed run keeps them until `halogen:prune`, which deletes the import's receipts older than the exports retention, and `workflow:prune` deletes the run.
- **The queued export freezes its records' keys** rather than the sort values at every 10,000th place. `plan_export` reads the keys once in the list's order, through one query of the qualified key, and writes them to the files disk in files of 10,000; each job reads its file's records by key and writes them in the frozen order. A record is in the file once however it moves in the list's order while the jobs run, a record deleted meanwhile is left out, and one added waits for the next export. Every order is split, a `#[sort]` method's and a relationship column's included, and a sort column that the model's JSON hides needs no value.

**Acceptance**
- **Queued bulk action:** `UnsubscribeSelected` on 10k demo subscribers returns at once, and the progress toast reaches 100%. One denied record is counted as skipped. Cancel stops the remaining chunks.
- **Queued action:** an issue's `Send` runs queued over its subscribers and notifies the sender when it finishes.
- **Resumed import:** a subscribers import whose worker is killed mid-run resumes from the pending batch, not from row 1 (workflow test helper).
- **Test kit:** each new path has its assertion helper.

**v1 audit notes**
- **T39.1 (PF-18):** until a selection is queued, an in-request bulk run checks a time budget between records and stops with a summary of what ran, rather than hitting the request timeout halfway.
- **T39.1 and T8.10:** `BulkCollectionAction::queued()` too. A collection action's `handle` takes every allowed record at once, so its queued run is one job over the re-authorized set rather than chunks, under the same selection cap; until then it runs in the request. Demo: Subscribers "Email the selected subscribers" (`EmailSelectedSubscribers`).

**Acceptance of the v1 audit additions**
- A 1M-row queued export finishes within the bench's memory bound, and rows inserted during it are neither duplicated nor skipped.
