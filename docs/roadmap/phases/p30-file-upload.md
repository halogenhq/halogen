# P30: FileUpload

- **Status:** todo
- **Effort:** 6 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M2
- **Depends on:** R4, P27, P22 (transactions)
- **Priority:** must-v1

| Task | Scope | Owns | Status |
|---|---|---|---|
| T30.1 | **Server.** `POST {panel}/uploads` (action `store`) validates through `UploadedFile` (`LR/docs/requests.md:337-433`) and returns an opaque token bound to the session. Store and update accept only fresh tokens from this session, paths already on the record (re-read from the database), or null. This is 6.x tamper protection (`F6/docs/14-upgrade-guide.md:112-130`) with **no v1 opt-out**. Files move to `disk`/`directory` on save inside the transaction, and replaced files are deleted after commit. | `crates/halogen/src/http/handlers/uploads.rs` (new), `crates/halogen/src/form/fields/file_upload.rs` | todo |
| T30.2 | **Builder.** `FileUpload::new(Post::cover)` on `String`/`Option<String>` or a `List` column, with `disk`, `directory`, `visibility`, `image()`, `accepted_file_types`, `max_size_kb`, `multiple` and `reorderable`. Previews of private files use `storage::temporary_url` (`LR/docs/filesystem.md:322`) gated by the resource `view` policy. `ImageColumn::disk(..)` is upgraded to match. | `crates/halogen/src/form/fields/file_upload.rs`, `crates/halogen-schema/src/components/file_upload.rs`, `crates/halogen/src/table/columns/image_column.rs` | todo |
| T30.3 | **React.** Drop zone, progress, preview, reorder and remove. The form store switches to multipart only when a file is pending. | `packages/react/src/components/fields/file-upload.tsx`, `packages/react/src/lib/form-store.ts` | todo |

**Acceptance:** submitting another record's stored path or a forged token is rejected with 422 (feature test); a private-disk preview URL expires; the demo post cover uploads, replaces and deletes cleanly.
