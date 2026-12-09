# P61: Collaborative rich text

- **Status:** review; T61.7 todo
- **Effort:** about 9 d (estimate)
- **Source:** `docs/research/filament-spec-2026-12-05.md` (section 3.8, S-CA-08, and section 7); Filament's `specification/collaboration-and-agents.md` at `bc124d5` (§ Collaborative rich-text editing); D55

- **Milestone:** M6
- **Depends on:** P31 (the TipTap rich editor), P38 (T38.1's transport and channel authorization, T38.3's presence, T38.7's live forms), P22 (the version check and the merge, T22.4), P53 (the host-generated store pattern)
- **Priority:** must-v1 (D55)
- **Goal:** several people who may edit a record write one rich-text field together, with each other's carets, and their edits sync as a shared draft that never touches the record: the field's value enters the form, and the record changes only when someone saves through the normal update, its authorization, validation and version check. The specification makes collaborative rich text optional and leaves the editor, the sync and the draft storage to the implementation.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T61.1 | **The transport, measured first.** See the notes below. | `docs/research/collaborative-text-transport-*.md` (new, the measurement), `examples/demo/benches/**` | done |
| T61.2 | **`RichEditor::collaborative()`.** See the notes below. | `crates/halogen/src/form/fields/rich_editor.rs`, `crates/halogen/src/collaboration/{mod,drafts,sync}.rs` (new), `crates/halogen-macros/src/collaboration_draft.rs` (new), `crates/halogen/src/console/{install,prune}.rs`, `crates/halogen/src/{panel,routes}.rs`, `crates/halogen/Cargo.toml` (`yrs`, if T61.1 keeps a server merge), `packages/react/src/components/fields/{rich-editor,editor-toolbar}.tsx`, `packages/react/package.json` (`yjs`, `@tiptap/extension-collaboration`, `@tiptap/extension-collaboration-caret`) | done |
| T61.3 | **Test kit, docs and demo (D35).** `halogen::testing` asserts that a draft update reached the draft store and changed no record, over the broadcast fake; Vitest covers two editors merging over an in-memory provider; the guide page section in `fields.md` on `collaborative()`. Demo: see the notes below. | `crates/halogen/src/testing/collaboration.rs` (new), `crates/halogen/src/testing.rs`, `crates/halogen/docs/fields.md`, `examples/demo/src/admin/resources/posts.rs`, `examples/demo/tests/posts/collaboration.rs` (new), `examples/demo/e2e/collaborative-text.spec.ts` (new), `examples/demo/README.md` | done |
| T61.4 | **A shared document and the form's autosave.** See the notes below. | `packages/react/src/components/resource-form.tsx`, `packages/react/src/components/fields/rich-editor/index.tsx`, `crates/halogen/docs/fields.md`, `examples/demo/e2e/collaborative-text.spec.ts` | done |
| T61.5 | **Attachments in a shared document.** See the notes below. | `crates/halogen/src/form/fields/{rich_editor,file_upload}.rs`, `crates/halogen/src/collaboration/{drafts,sync}.rs`, `packages/react/src/components/fields/rich-editor/{index.tsx,collaboration.ts}`, `crates/halogen/docs/fields.md`, `examples/demo/tests/posts/collaboration.rs` | done |
| T61.6 | **A field's live conditions on joining.** See the notes below. | `crates/halogen/src/collaboration/sync.rs`, `examples/demo/tests/posts/collaboration.rs` | done |
| T61.7 | **A long draft on MySQL and MariaDB (U53, for 0.2).** The draft's `state` is `table.binary("state")`, which the schema builder writes as `blob` on MySQL, MariaDB and SQLite, and a `blob` holds 64 KB on MySQL and MariaDB, while a long article's Yjs state with its history outgrows it. The draft stores its state in a column that holds it on every engine with what the builder offers, `long_text` with the bytes in base64 or a migration that branches on the driver as laravel-rust's migrations guide documents, chosen when the task starts on a measured state size; `halogen:install --collaboration` writes it, and an installed migration gets an upgrade step in `upgrade.md`. If neither holds, the boot refuses `collaborative()` on MySQL and MariaDB with a named error and the guide states the limit. Demo: a test that saves a draft past 64 KB on every engine (the article The Forge edits together, T61.3). | `crates/halogen/src/console/install.rs`, `crates/halogen/src/collaboration/drafts.rs`, `crates/halogen-macros/src/collaboration_draft.rs`, `crates/halogen/docs/{fields,upgrade}.md` | todo |

**T61.1 notes**
- **The candidates,** read on 2026-12-05: Yjs 13.6.33 with TipTap's `@tiptap/extension-collaboration` and `@tiptap/extension-collaboration-caret` 3.35.1 in the browser, on P31's TipTap 3.35.1; on the server, `yrs` 0.28.2, the Rust port of Yjs, if the server merges.
- **The question:** whether updates travel as client events on the record's presence channel, which Reverb relays without the application (`LR/docs/websockets.md`, "Client events"), or through an HTTP sync route that stores each update and broadcasts it. Reverb caps a browser's message at `REVERB_APP_MAX_MESSAGE_SIZE`, 10,000 bytes by default, and a managed Reverb's own limits are unverified, so a paste or a first sync can exceed a client event.
- **The measurement:** update sizes and rates for typing, pasting a long article and a first sync, on the demo's longest post, against both routes, recorded in a research note with the choice and its reason. The maintainer signs the choice off before T61.2 starts (`docs/research/filament-spec-2026-12-05.md`, section 7).

**T61.2 notes**
- **Opt in per field.** `RichEditor::new(Post::content).collaborative()` turns the field into a shared Yjs document per record and field. A user joins it only with `update` on the record and the field's own access (`visible_to`, `disabled`), checked by the channel's or the sync route's authorization.
- **The draft.** `#[halogen::collaboration_draft]` and `halogen:install --collaboration` write the model and the `halogen_collaboration_drafts` migration: the record's type and key, the field, the document's state as bytes, and its times. A document with no draft starts from the field's saved value. `halogen:prune` deletes drafts left idle past `Panel::collaboration_draft_retention(..)`.
- **Never published by syncing.** The draft is the field's value in each open form; the record changes only on a save, which runs the resource's `update` path, its validation and T22.4's version check. A save from one form updates the others through T38.7's live forms, and the document continues from the saved value.
- **Presence.** Carets and selections carry T38.3's member data (`{ id, name, avatarUrl }`) and nothing else.
- **Not in scope:** history, comments on the text and approvals, which the specification doesn't imply.

**T61.3 notes**
- **Demo.** A post's `content` is collaborative. During review, Bao Le (Contributor) and Minh Nguyen (Editor) edit the draft together, each seeing the other's caret; nothing reaches the website until Minh saves, and Bao, who can't publish, saves his changes as any update.

**T61.4 notes**
- **Found by T61.3.** Each open form takes an edit of the shared document, its own or another browser's, as a change of its value, so a resource that autosaves saves the record from every open form once the delay passes: The Forge's posts autosave after 5 seconds, so the article that Bao and Minh write together reaches the record unsaved, and their forms' autosaves race the version check. The draft already keeps the shared edits, so an edit of a collaborative field that came from the document alone shouldn't start the autosave, while the user's explicit save still sends the field's value.
- **Demo.** `e2e/collaborative-text.spec.ts`'s "the post keeps its saved article" scenario, marked `fixme` until this lands.

**T61.5 notes**
- **Found in the phase's review.** An image attached in a collaborative editor enters the shared document with its upload token and the uploader's local preview. The token is bound to the uploader's session (`file_upload.rs`), so another participant's save is a `422`; and once the uploader saves, the document keeps the token rather than the stored path, since a collaborative editor doesn't take the saved value, so the next save sends a spent token. A document seeded from the saved value also keeps the record's display URLs in the images' `src`, so a draft that outlives a signed URL shows the image broken until the next save.
- **Wanted.** An attachment that every participant who may join the document can save, authorized as the sync route authorizes, and a save that settles the document's attachments in the draft too, their stored paths and display URLs in place of the tokens, relayed to the open editors. Demo: the images that Bao and Minh attach to the post's article while they write it together.

**T61.6 notes**
- **Found by T61.2.** Joining a document checks `update` on the record, a locked form, `is_writable_on(Edit)` and the field's access for the user (`visible_to`, read-only, disabled on the edit page), but not a condition on the form's live values, such as `disabled_when`, which the server evaluates only on a save. A user whose form disables the field can still join its document and edit the draft, though their save of it is refused. The join should evaluate the field's conditions on the record's saved values, as the edit page first shows them. Demo: the post's content, once a condition locks it.

**Acceptance**
- Two browsers editing one post's content converge on the same text, and the record keeps its saved value until one of them saves (E2E).
- A user without `update` on the post can't join its document (feature test).
- A save from one browser goes through the version check, and the other form shows the saved value through T38.7 (E2E).
- A draft idle past the retention is pruned (feature test).

**Design notes**
- **Why a draft, not a proposal:** the specification says syncing edits doesn't publish them and implies no approval system, so the draft is the form's value, and the existing save is the only way to the record.
- **Why measured first:** the transport decides whether the server merges Yjs updates or only relays them, and Reverb's message cap makes the answer a matter of numbers, not taste.
- **Shared wiring.** P61 runs in wave Q beside P51, P60 and P62; the files they share are P60's list, each given to one lane by the README's scheduling notes. `rich_editor.rs` and the editor's React files are P61's.
