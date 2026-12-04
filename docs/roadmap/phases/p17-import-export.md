# P17: Import and export

- **Status:** review
- **Effort:** about 6 d (estimate)
- **Source:** `docs/research/filament-parity-2026-12-02.md` (section 5, P17); `docs/research/rust-first-differentiators-2026-12-02.md` (streamed export)

- **Milestone:** M4
- **Depends on:** P22 and P24 for T17.1; P13, P30 and P8 for T17.2–T17.4
- **Priority:** must-v1
- **Goal:** export that works on a fresh install and imports that can't bypass policies (D27). CSV export streams a page at a time through `Download::try_stream`, with no worker, batch table or notification; Filament needs all three before export works (`F6/packages/actions/docs/12-export.md:7-10`). Queued XLSX export and imports run over queue batches. Durable, resumable imports come in 1.x (P39 T39.2).

| Task | Scope | Owns | Status |
|---|---|---|---|
| T17.1 | **Streamed CSV export.** See the notes below. It doesn't need P13 or P30, so it can run as early as wave E if lanes are free. | `crates/halogen/src/export/{mod,column,csv}.rs` (new), `crates/halogen-macros/src/resource.rs` (export pages), `crates/halogen/src/http/handlers/exports.rs` (new), `crates/halogen/src/routes.rs` | done |
| T17.2 | **Queued export.** `ExportAction::queued()`, for XLSX (rust_xlsxwriter 0.105.0, registry-verified) or for exports above the row cap, over `queue::batch` (`REG/laravel-rust-queue-0.1.2/src/queue.rs:780`). Panel access is re-checked for every chunk. The file is stored on P30's disk, and the download link goes only to the initiator, through a P13 notification. The batch job is generated per resource in the host crate, because a `Queueable` can't be generic, so `halogen` stays driver-free. | `crates/halogen/src/export/{queued,xlsx}.rs` (new), `crates/halogen-macros/src/resource.rs` (export job) | done |
| T17.3 | **Import over batches.** See the notes below. | `crates/halogen/src/import/{mod,column}.rs` (new), `crates/halogen-macros/src/resource.rs` (import job), `packages/react/src/components/import-dialog.tsx` (new) | done |
| T17.4 | **Generators.** `make:halogen-exporter` and `make:halogen-importer`. | `crates/halogen/src/console/{make_exporter,make_importer}.rs` (new), `crates/halogen/src/console/stub.rs` | done |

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
- **Compiles:** `tests/install.rs` runs both on a users resource and compiles the result (`tests/fixtures/resources/users.rs`) against the demo's `User`.

**Acceptance**
- With no queue worker running, exporting 10k demo posts streams a CSV that respects the `query` scope, the active search and the filters (feature test).
- A cell starting with `=` is escaped, unless its column opted out.
- A user who loses panel access gets 403 before any byte is sent.
- An export above the row cap is queued, and only its initiator receives the download notification.
- An import row denied by the policy, or failing validation, appears in the failure CSV, and the other rows are written.
- An import above `max_rows` is rejected before any row is written.
- In the demo, as P43's coverage map places them: posts export a streamed CSV and import syndicated posts, which sets `canonical_url`; subscribers import a CSV (upsert by email) and export a queued XLSX.
- Each generator produces code that compiles.
