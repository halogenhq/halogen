# P17: Import and export

- **Status:** in progress
- **Reopened:** on 2026-12-04 by the v1 audit (`roadmap/research/v1-audit-2026-12-04.md`); its additions are T17.5–T17.8, and the earlier tasks stay done.
- **Effort:** about 6 d (estimate) (+9 d for the v1 audit additions)
- **Source:** `roadmap/research/filament-parity-2026-12-02.md` (section 5, P17); `roadmap/research/rust-first-differentiators-2026-12-02.md` (streamed export)

- **Milestone:** M4; the v1 audit additions (T17.5–T17.8) in M6
- **Depends on:** P22 and P24 for T17.1; P13, P30 and P8 for T17.2–T17.4; P8 T8.7 (built-in resource actions) for T17.5; P46 T46.3 (`halogen:prune`) for T17.8
- **Priority:** must-v1
- **Goal:** export that works on a fresh install and imports that can't bypass policies (D27). CSV export streams a page at a time through `Download::try_stream`, with no worker, batch table or notification; Filament needs all three before export works (`F6/packages/actions/docs/12-export.md:7-10`). Queued XLSX export and imports run over queue batches. Durable, resumable imports come with P39 T39.2, now in v1.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T17.1 | **Streamed CSV export.** See the notes below. It doesn't need P13 or P30, so it can run as early as wave E if lanes are free. | `rust/halogen/src/export/{mod,column,csv}.rs` (new), `rust/halogen-macros/src/resource/**` (export pages), `rust/halogen/src/http/handlers/exports.rs` (new), `rust/halogen/src/http/routes/**` | done |
| T17.2 | **Queued export.** `ExportAction::queued()`, for XLSX (rust_xlsxwriter 0.105.0, registry-verified) or for exports above the row cap, over `queue::batch` (`REG/laravel-rust-queue-0.1.2/src/queue.rs:780`). Panel access is re-checked for every chunk. The file is stored on P30's disk, and the download link goes only to the initiator, through a P13 notification. The batch job is generated per resource in the host crate, because a `Queueable` can't be generic, so `halogen` stays driver-free. | `rust/halogen/src/export/{queued,xlsx}.rs` (new), `rust/halogen-macros/src/resource/**` (export job) | done |
| T17.3 | **Import over batches.** See the notes below. | `rust/halogen/src/import/{mod,column}.rs` (new), `rust/halogen-macros/src/resource/**` (import job), `packages/react/src/components/import-dialog.tsx` (new) | done |
| T17.4 | **Generators.** `make:halogen-exporter` and `make:halogen-importer`. | `rust/halogen/src/console/{make_exporter,make_importer}.rs` (new), `rust/halogen/src/console/stub/**` | done |
| T17.5 | **Export options and selection (IMP-01–IMP-03).** `ExportAction` opens a modal with the export columns as checkboxes (the visible table columns by default, `without_default_selection()`), their labels, the formats the developer allows and the current row count, then shows a pending state and a toast; `ExportBulkAction` over the selection's keys through the same policy-scoped exporter and caps; `ExportColumn::state`, `format`, `relationship`, typed `count`, `sum` and `avg`, `prefix`, `suffix`, `limit` and `separator`, and typed export options. Demo: partners pick the Posts columns and get author, tags and comment count; Subscribers export the selected readers for a sponsor. | `rust/halogen/src/export/{mod,column,bulk}.rs` (bulk new), `rust/halogen/src/http/handlers/exports.rs`, `packages/react/src/components/export-dialog.tsx` (new) | done |
| T17.6 | **Abilities (IMP-04, IMP-11).** `ResourceAbility::Export` and `::Import`, mapped to optional policy methods (export defaults to `view_any`, import to `create` or `update`), checked before the trigger shows (per-user `canImport` and `canExport`), on every request and in every job; a resource with `import` or an always-queued export and no `database_notifications` fails at boot. P46 T46.2 adds the throttles and the POST that starts an export. Starting an export or an import checks its ability at the top of `exports::store` and `imports::store`, where only `view_any` gates them today. Demo: no Import for Viewer on Posts, whose rows the policy refuses one by one today (`tests/posts/import.rs`); the Subscribers export for admins and moderators only. | `rust/halogen/src/resource/**`, `rust/halogen/src/boot.rs`, `rust/halogen-macros/src/resource/**` (the importer in the schema), `rust/halogen/src/http/handlers/{imports,exports}.rs` | done |
| T17.7 | **Import formats and columns (IMP-05–IMP-07, IMP-10).** A streaming parse with row, column, cell and byte caps that answers 422 at the first one; delimiter detection, UTF-16 and Windows-1252 (encoding_rs, verified), `header_offset`, and XLSX through calamine (verified); `ImportColumn::cast`, `separator`, `ignore_blank_state`, `guess`, `sensitive` and `example`; `ImportAction::update_only()` and typed `options::<I: Input>(..)`; "Download example CSV", built on the server with formula protection. Demo: the Subscribers import of an Excel sign-up sheet with semicolons; the Posts import of partners' dd/mm/yyyy dates with a category for unmatched rows. | `rust/halogen/src/import/{csv,column,mod}.rs`, `rust/halogen/src/http/handlers/imports.rs`, `rust/halogen/Cargo.toml` | done |
| T17.8 | **Import dialog, end and retention (IMP-08, IMP-09, RM-07).** FileUpload's drop zone, the expected columns before a file is chosen, locale numbers and a progress toast; `fn export` and `fn import` on relation managers, scoped to the owner; `Panel::exports_retention(..)`, past which a download answers a `410` Error page that says the file expired and `halogen:prune` deletes it; an activity entry when an import ends, with the rows written and refused, beside the one of its start. See the notes below for the history that isn't built. Demo: Staff → Posts exports one writer's posts for their fee review, the Subscribers workbook stays two days (`tests/audience/export.rs`), and the activity log tells how a sign-up sheet ended (`tests/audience/import.rs`). | `packages/react/src/components/import-dialog.tsx`, `rust/halogen/src/events.rs`, `rust/halogen/src/relation_manager/**`, `rust/halogen/src/import/workflow.rs`, `rust/halogen/src/activity_log/`, `go/queued_import.go`, `go/activitylog/` | done |
| T17.9 | **Go's generated exporter and importer compile in CI.** `go/console/make_transfers_test.go` compares the stubs' text, and nothing builds them: `full.yml`'s `skeleton-go` runs `make:halogen-resource` alone, while its comment says that `go/console` compiles the other generators' output, which it does for themes, icon sets and the tenant pages (`extending_test.go`). Run the exporter, the importer and the other generators in `skeleton-go` before `go vet`, as `skeleton` does for Rust, and correct the comment. Demo: none. | `.github/workflows/full.yml`, `go/console/stubs/page_test.go.stub` | done: the job lists what the generators write on the panel, migrates it and runs its tests too. They showed that the test of `make:halogen-page` failed in every application with `resources/js/pages`, where Laravel's `AssertInertia` looks for the page's file |

**T17.1 notes**
- **The stream:** `ExportAction` streams `Download::try_stream` (`REG/laravel-rust-http-0.1.4/src/http/download.rs:71`) over `chunk(CHUNK_SIZE)` pages of the policy-scoped `filtered()` query, in the list's sort, with the same whitelisted search and filters as the index. Pages rather than `cursor()`: a cursor loads no relation and holds its connection until it ends, so the relation columns (Post author, category, comment count) would need a second connection per export; each page eager-loads them in one query.
- **Columns** default to the table's typed columns and their formatting; `ExportColumn` overrides are optional.
- **Formula-injection protection** is on for every cell (D12). `ExportColumn::without_formula_injection_protection()` opts one column out (`F6/docs/14-upgrade-guide.md:136-148`).
- **Limits:**
  - a row cap (default 50k) and a timeout;
  - above the cap, or with `.queued()`, the export falls back to T17.2. Until T17.2 lands, a list above the cap opens again with a toast that asks to narrow it;
  - panel access is re-checked before the first byte.

**T17.3 notes**
- **Authorization:** each row checks `create` or `update` against the resource's policy, and rows outside the `query` scope can't be updated.
- **Validation:** rows are validated with the form's typed rules.
- **Records:** `resolve_record` decides between create and update (upsert), and relationship columns look up the related record.
- **Limits:** default `max_rows` and `chunk_size`.
- **Failures:** failed rows are collected into a failure CSV, which has formula-injection protection, and the initiator is notified through P13.
- **Writes** go through model instances, so model events and the T22.5 write events fire for every row.

**T17.4 notes**
- **A method, not a class.** Filament's generators write an `Exporter` or `Importer` class; a Halogen resource configures its export and import in `fn export` and `fn import`, so `make:halogen-exporter Post` and `make:halogen-importer Post` add those methods to `PostResource`, with their `use` lines, and say how when they can't find its `impl`. `-F`/`--force` replaces the method.
- **`make:halogen-exporter`** writes `action`, the table's columns as the user sees them; `-G`/`--generate` adds an `ExportColumn` for each of the model's columns that the table doesn't show, other than secrets, and `--xlsx` a queued workbook, with a warning when the panel has no database notifications to send its link.
- **`make:halogen-importer`** writes an `ImportColumn` for each of the model's columns that a field of the form writes, since an import writes each row through the form: `required_mapping()` for a column that the model requires, and `ImportColumn::relationship(Post::category_id, Category::name)` for a relationship select. Entries, hidden fields and passwords are left out.
- **Compiles:** the `skeleton` job of `full.yml` runs both on the Rust skeleton's users resource, then clippy and the tests. `skeleton-go` does the same with `go vet`.

**T17.5 and T17.7 notes: typed options**
- **One input, read last.** `options::<I>(fields)` collects an `Input` as an action's modal does. `state_with_options`, `format_with_options`, `cast_with_options` and `fill_on_create_with` take it last, as a filter's closure takes its form's input. Filament injects `$options`, an array, into every closure; here the boot refuses a closure that reads another input than the dialog collects.
- **The fill reaches the hooks.** An import's fill may write the form's extra input, so a hook reads one typed value whether a person or an import creates the record. In Go, `ImportWithExtra` hands the import the probe of that input, as `FormWithExtra` does the form.
- **On the wire:** `options` in `Exporter` and `Importer` holds the fields, and the request's `options` their values, which an import sends as JSON text since its body holds the file. A live field and a select's search ask under the transfer's own URL, such as `exports/form-state`.
- **Places:** the Subscribers' export masks the addresses for a sponsor, and their import asks the new readers to confirm.

**T17.8 notes**
- **No history of exports and imports (IMP-08).** What a history would show is elsewhere already:
  - the user's queued runs show a transfer while it runs, with cancel and try again;
  - the database notification keeps its result and its file, or its failed rows;
  - the activity log keeps who started it, when, on which resource, with the file or the rows, and how an import ended.
- **Its cost.** A history needs a table, a migration, a model, a page, a policy and a prune in every host. Filament has those tables because its exports and imports run from them; Halogen's run from the framework's batches and workflows.
- **An import's end.** `ImportEnded` is dispatched once the user is told of a finished import, when its run fails, and when it is cancelled, which its batch in flight tells once its jobs have stopped. An import that its user tries again ends once more.

**Acceptance**
- With no queue worker running, exporting 10k demo posts streams a CSV that respects the `query` scope, the active search and the filters (feature test).
- A cell starting with `=` is escaped, unless its column opted out.
- A user who loses panel access gets 403 before any byte is sent.
- An export above the row cap is queued, and only its initiator receives the download notification.
- An import row denied by the policy, or failing validation, appears in the failure CSV, and the other rows are written.
- An import above `max_rows` is rejected before any row is written.
- In the demo, as P43's coverage map places them: posts export a streamed CSV and import syndicated posts, which sets `canonical_url`; subscribers import a CSV (upsert by email) and export a queued XLSX.
- Each generator produces code that compiles.

**Acceptance of the v1 audit additions**
- A Viewer's import request gets 403 and the Import button is absent (feature test).
- A 16 MB CSV of commas is refused at the column cap, before the rest is read (unit test in each implementation).
- An export of a selection contains only the selected records, and an expired export's download says so.
