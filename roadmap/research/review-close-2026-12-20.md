# Closing check of the phases in review, 2026-12-20

The 19 phases that the [full audit](full-audit-2026-12-20.md) left at `review`, each read against `main` at `1aa638ed1c`: every task row's code in both editions, its tests, its docs pages in `docs/rust` and `docs/go`, and its place in [the coverage map](../../rust/examples/demo/README.md#coverage-map). Nothing was built or run here. P71 and D79 are out of scope.

A phase closes when each task is there in both editions and each acceptance bullet has a test. A behaviour with no test in an edition that should have one is a gap, and so is a difference that no document records. A stale name or path isn't, and its text is fixed in the spec.

| Verdict | Phases |
|---|---|
| Done | P10, P29, P44, P61 |
| In progress, code missing | P37, P41 |
| In progress, a CI job missing | P17, P34 |
| In progress, tests missing | P8, P16, P26, P32, P35, P38, P39, P40, P52, P60, P62 |

## CI

- **The code that was read**, [run 50636376431](https://github.com/halogenhq/halogen/actions/runs/50636376431) on `main` at `c80e3cac75`, which differs from `1aa638ed1c` in the roadmap alone: passed. It holds the lints, the crates, the Go module, both Forges on PostgreSQL, Go's on SQLite, both Shops and the frontend, with no browser suite.
- **The full round**, [run 50620158280](https://github.com/halogenhq/halogen/actions/runs/50620158280) on `2de00cd5` (#936's branch): passed, with the four engines, the browser suite against both Forges, the skeletons and the packed crates. `main` has had other changes since, on which neither has run.
- **The nightly** hasn't run on `main` since #936. The four before it, 12-17 to 12-20, failed.

The feature tests, unit tests and HTTP cases named below ran in the first, the browser specs (`*.spec.ts`) and the skeletons in the second, and the bench in runs of its own.

## The phases

Test paths are relative to each Forge, `rust/examples/demo` and `go/examples/demo`, unless they start with a root directory.

| Phase | Verdict | Evidence | Gap and its task |
|---|---|---|---|
| P8 | in progress | `tests/posts/{bulk_actions,actions}.rs`, `tests/events/actions.rs`, Go `tests/events/tour_test.go`, `tests/posts/runs_test.go`; `conformance/http/actions`; `action-modals`, `form-actions` and `list-states.spec.ts` | No E2E test scrolls a phone to see the Comments selection bar stay in view: T8.15 |
| P10 | done | `rust/halogen/src/testing/**` and its unit tests, the trybuild cases of `FormData` and the page assertions, `go/halogentest/**`, `docs/{rust,go}/testing/` | |
| P16 | in progress | `tests/tenancy/**` in both, `rust/halogen/tests/{billing,tenant_domain}.rs`, the case `tenancy/forged-tenant-key`, `tenancy.spec.ts` | T16.7's acceptance: no test reads another title's record through a join table, or a list on a tenant's host: T16.20 |
| P17 | in progress | `tests/posts/export.rs`, `tests/audience/{export,import}.rs`, Go `tests/audience/{exports,imports}_test.go`, the cases of `exports` and `imports` | CI compiles no exporter or importer that Go's generators write: T17.9 |
| P26 | in progress | `tests/posts/editable_cells.rs`, `tests/taxonomy/reordering.rs`, Go `editable_cells_test.go`, `summaries_test.go`; the cases of `editable-columns`, `lists/reorderings` and `lists/summaries`; `optimistic-approval` and `categories-reorder.spec.ts` | No test reads one summary from the list, `list-records` and the API: T26.9. Rust runs no reorder hook in a test: T26.10 |
| P29 | done | `tabs-and-wizard` and `form-width.spec.ts`, the case `precognition/wizard-step`, `tests/audience/issues.rs`, `rust/halogen/tests/custom_page_actions.rs`, Go `tests/events/manager_steps_test.go`, `go/schema_page_test.go` | |
| P32 | in progress | `tests/events/{speakers,agenda}.rs`, Go `speakers_test.go`, `agenda_form_test.go`, the cases `writes/related-items` and `writes/repeater-item-error`, `agenda-reorder.spec.ts` | No test writes a has-many inside a has-many, or runs a child hook, on a database: T32.7 |
| P34 | in progress | `page-capabilities` and `custom-components.spec.ts`, `rust/halogen/tests/schema_pages.rs`, `go/schema_page_test.go`, `tests/pages/{settings,calendar}.rs`, Go `tests/panel/settings_test.go` | The job that builds a host's extension on the packed packages left CI with `assets.yml` in efd4a8ee1e: T34.8 |
| P35 | in progress | `focus-and-announcements`, `accessibility`, `time-zones` and `locale-formatting.spec.ts`, `packages/react/src/rtl.test.tsx`, Go `tests/panel/languages_test.go` | Neither edition tests `formatting_locale_with`, nor Rust `formatting_locale`; two entries of Not placed are missing: T35.11 |
| P37 | in progress | `tests/comments/{undo,trash}.rs`, Go `trash_test.go`, `tests/events/undo_test.go`; the cases `resources/{undo,soft-deletes,related-trash}`; `undo` and `comments-trash.spec.ts` | Go's list shows trashed records in a relationship column of many records, and neither edition tests it: T37.7. Go tests no expired undo: T37.8 |
| P38 | in progress | `realtime`, `presence` and `live-forms.spec.ts`, `tests/comments/realtime.rs`, `packages/core/src/live-record.test.ts`, `packages/react/.size-limit.js`, the bench's [run 50570095327](https://github.com/halogenhq/halogen/actions/runs/50570095327) | Three acceptance bullets name E2E scenarios that don't exist: T38.14 |
| P39 | in progress | The case `actions/queued-collection`, `tests/audience/import.rs`, Go `imports_test.go`, `rust/halogen/src/testing/queue.rs`, `go/halogentest/queue.go`, the doctor's tests | No Go test replays a half-written chunk; neither edition runs a bulk action past its time budget, or a relation manager's queued action: T39.8 |
| P40 | in progress | `tests/posts/table.rs` and its Go mirror, the full-text and count-limit tests, `rust/halogen/src/resource/engine/search.rs`, Go Shop's `tables_search_test.go`, the bench as in P38 | No test holds a search engine's results to the user's `query` scope: T40.9 |
| P41 | in progress | `tests/panel/doctor.rs`, `tests/posts/spans.rs`, `tests/generate.rs`, Go `doctor_test.go`, `trace_test.go`, `tests/console/generate_test.go`, `asset-delivery.spec.ts` | Go opens no span for an export, a reorder or a global search: T41.12. Go's `--generate` skips enums, lists, maps and rich documents, writes no filter, and reads no table for a relation manager: T41.13 |
| P44 | done | `packages/core/src/tokens.test.ts`, `accessibility`, `visual`, `custom-components` and `csp.spec.ts`, `toaster.test.tsx`, the corpus file `custom-colors.json` in both | |
| P52 | in progress | The trybuild cases, `go/form/scalars_test.go`, the case `protected-state/forged-values`, `conformance/vectors/averages.json`, the skeleton jobs, `tests/panel/navigation_test.go` | Rust runs no exact average on a database: T52.9 |
| P60 | in progress | `tests/posts/discussions.rs`, Go `discussions_test.go`, `go/discussions_pages_test.go`, the case `mention-of-a-non-reader`, `discussions.spec.ts` | Go tests neither a pruned thread nor a mention of a member who left before delivery: T60.7 |
| P61 | done | `tests/posts/collaboration.rs`, Go `collaboration_test.go`, `collaborative-text.spec.ts`, the `longblob` migrations in both | |
| P62 | in progress | `rust/halogen/tests/store_resources.rs`, `go/store_test.go`, `tests/media/**`, Go `tests/{events,tenancy}/replaced_writes_test.go`, `media-library.spec.ts` | Go tests no failed invitation, and Rust runs no replaced save of a model: T62.4 |

## Read and located

Most rows were read in the code and in the test's assertions. These were only located, by symbol and test name, and rest on CI: T16.10, T16.13 to T16.15, T38.12, T40.1, T40.4 and parts of T35.3, T35.9, T52.1, T52.3 and T61.3.

## Small holes that keep no phase open

- **P10:** `page_form_state` is documented, and no test calls it. Its route is tested by hand in `rust/halogen/tests/schema_pages.rs`.
- **P16:** Go has no test that each title keeps its own saved views, as Rust's `saved_views.rs` has, and neither edition has a server test of `without_tenant_menu`, which the renderer's covers.
- **P39:** Go's bench bounds no memory for a queued export, as Rust's does.
- **P52:** Rust has no test of a navigation group's heading in Vietnamese, as Go has.
