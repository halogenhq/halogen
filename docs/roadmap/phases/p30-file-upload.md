# P30: FileUpload

- **Status:** todo
- **Reopened:** on 2026-12-04 by the v1 audit (`docs/research/v1-audit-2026-12-04.md`); its additions are T30.4–T30.6, and the earlier tasks stay done.
- **Effort:** 6 d (+6 d for the v1 audit additions)
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3; the v1 audit additions (T30.4–T30.6) in M6
- **Depends on:** R4, P27, P22 (transactions), P58 (UI SDK's image cropper for T30.5)
- **Priority:** must-v1

| Task | Scope | Owns | Status |
|---|---|---|---|
| T30.1 | **Server.** `POST {panel}/uploads` (action `store`) validates through `UploadedFile` (`LR/docs/requests.md:337-433`) and returns an opaque token bound to the session. Store and update accept only fresh tokens from this session, paths already on the record (re-read from the database), or null. This is 6.x tamper protection (`F6/docs/14-upgrade-guide.md:112-130`) with **no v1 opt-out**. Files move to `disk`/`directory` on save inside the transaction, and replaced files are deleted after commit. | `crates/halogen/src/http/handlers/uploads.rs` (new), `crates/halogen/src/form/fields/file_upload.rs` | done |
| T30.2 | **Builder.** `FileUpload::new(Post::cover)` on `String`/`Option<String>` or a `List` column, with `disk`, `directory`, `visibility`, `image()`, `accepted_file_types`, `max_size_kb`, `multiple` and `reorderable`. Previews of private files use `storage::temporary_url` (`LR/docs/filesystem.md:322`) gated by the resource `view` policy. `ImageColumn::disk(..)` is upgraded to match. | `crates/halogen/src/form/fields/file_upload.rs`, `crates/halogen-schema/src/components/file_upload.rs`, `crates/halogen/src/table/columns/image_column.rs` | done |
| T30.3 | **React.** Drop zone, progress, preview, reorder and remove. The form store switches to multipart only when a file is pending. | `packages/react/src/components/fields/file-upload.tsx`, `packages/react/src/lib/form-store.ts` | done |
| T30.4 | **Uploads everywhere (UPL-06).** One upload route for any target: a resource field, an action's field, a page's field or a repeater item path. The token binds to its target, and the save, the action or the page consumes it. `Page::new` accepts a `FileUpload` (the Backlog row). Demo: an "Upload slides" record action on Meetups; the profile's `avatar` (`src/admin/profile.rs`), which staff change themselves. | `crates/halogen/src/http/handlers/uploads.rs`, `crates/halogen/src/form/fields/file_upload.rs`, `crates/halogen/src/page.rs`, `packages/react/src/components/{form-renderer,actions/action-modal}.tsx` | todo |
| T30.5 | **Images and rules (UPL-01, UPL-02).** `.avatar()`, `.image_editor().aspect_ratios([..])` on `@ui-sdk/react/image-cropper` (its `aspectRatio`, with `cropImage` producing the file) since P58 (D54), `.circle_cropper()`, `.automatically_crop_to(..)`, `.automatically_resize_to_width(..)` and EXIF orientation, in the browser before upload; typed `min_size_kb`, `max_files`, `min_files` (list columns), `image_dimensions(..)` and `image_aspect_ratio(..)`, checked at upload and on save. Demo: Staff `avatar` with a circle crop; Post `cover` at 16:9 and at least 1200 px wide; at most 10 Venue photos. | `crates/halogen/src/form/fields/file_upload.rs`, `packages/react/src/components/fields/{file-upload,image-editor}.tsx` (editor new) | todo |
| T30.6 | **File handling and layout (UPL-03–UPL-05).** `downloadable`, `openable`, `previewable`, `deletable` and `pasteable` over signed URLs gated by `view`; `store_file_names_in(col)` and `file_name_using(..)`, with generated names by default; `panel_layout(PanelLayout::Grid)`, `append_files()` and `max_parallel_uploads(n)`. Demo: Meetup `slides` keep their names and download; Venue photos in a grid. | `crates/halogen/src/form/fields/file_upload.rs`, `packages/react/src/components/fields/file-upload.tsx` | todo |

**Acceptance:** submitting another record's stored path or a forged token is rejected with 422 (feature test); a private-disk preview URL expires; the demo post cover uploads, replaces and deletes cleanly.

## Design notes

- **Stateless tokens.** A token is the upload's temporary path, its `resource.field`, the session's CSRF token and an expiry a day out, encrypted with `laravel::crypt`. laravel-rust saves the whole session at the end of each request, so a token list in the session would lose the tokens of uploads that run side by side. Binding to the field keeps a token uploaded for a lenient field off a stricter one, and binding to the CSRF token keeps it to its session: a login or logout regenerates the token.
- **Copy, then settle.** The save copies each upload to the field's disk and directory in its transaction rather than moving it, so a failed save leaves the upload for the next try and deletes only its copies. Each save stores its copy under a random name of its own, so two saves that take one token side by side never share a file that replacing one record's file, or rolling back the other save, would delete. Once the transaction commits (`db::after_commit`), it deletes the uploads and the files the record no longer holds; a file that can't be deleted then is reported, not an error.
- **Multipart only for uploads.** Each file uploads as a multipart request of its own, with its progress, as soon as the user picks it; the save stays JSON with the file's token in its place. The form store counts the pending uploads (`uploading`, `trackUpload`) and doesn't save until they end. This keeps the save's typed JSON decoding, and Precognition, as they are.
- **`multiple` follows the column.** A list column such as `Json<Vec<String>>` takes several files and a `String` one, so there is no `multiple()` to forget or to put on the wrong column; `reorderable` needs a list column, or the code doesn't compile.
- **Previews.** The edit and View pages receive `fileUrls`, by field and path. The edit page requires only `update`, so it signs a private file's URL only when the policy also lets the user `view` the record. The list's `ImageColumn::disk(..)` shows its paths by URL, and a private image only on the rows that the policy lets the user `view`. A signed URL that expired is a `404`, as laravel-rust serves it.
- **Limits in v1.** A relation manager's form and an action's modal can't upload: `POST {panel}/uploads` finds the field by the resource's slug. An upload request stays under the server's 16 MB limit unless the host raises it with `LimitUploads`. A record that is deleted keeps its files, as in Filament.

**Acceptance of the v1 audit additions**
- An upload token for an action's field can't be spent on a resource field (feature test).
- A cover under the minimum width is rejected at upload and on save.
