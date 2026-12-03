# P31: RichEditor and MarkdownEditor

- **Status:** review
- **Effort:** 4 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** P30
- **Priority:** must-v1 (RichEditor); should-v1 (MarkdownEditor)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T31.1 | `RichEditor::new(Post::body)` stores HTML, or TipTap JSON on `Json<Value>`. The server sanitizes with an allow-list at dehydrate time, so stored content is safe whatever the client sends; the sanitizer crate is to be chosen and verified (unverified). Attachments go through the P30 pipeline, with attachment-ID tamper protection always on. Toolbar configuration. | `crates/halogen/src/form/fields/rich_editor.rs`, `packages/react/src/components/fields/rich-editor.tsx` | done |
| T31.2 | `MarkdownEditor::new(col)`: a textarea, toolbar and preview; sanitized only when rendered (`F5/packages/forms/docs/11-markdown-editor.md:17`). | `crates/halogen/src/form/fields/markdown_editor.rs`, `packages/react/src/components/fields/markdown-editor.tsx` | done |

**Acceptance:** a `<script>` or `onerror=` payload posted directly is stored stripped (feature test); a foreign attachment ID is rejected.

## Design notes

- **Sanitizer: ammonia.** [ammonia](https://crates.io/crates/ammonia) 4.2 (html5ever 0.40, MSRV 1.85) is the maintained allow-list sanitizer of the Rust ecosystem, and it is built on a spec-compliant HTML parser rather than on patterns. The allow-list is the toolbar's output: `p br h1–h3 strong em u s sub sup code pre blockquote ul ol li a img hr`, `href` on links with the `http`, `https`, `mailto` and `tel` schemes (relative URLs too), `target="_blank"` and a forced `rel="noopener noreferrer nofollow"`, `src alt title data-id` on images, `start` on ordered lists and only `text-align` in a paragraph's or heading's `style`. `<script>` and `<style>` lose their content. TipTap JSON is checked node by node against the same set, with a depth limit. The sanitizer runs in the field's dehydrate hook, so a direct POST, an action or an import is stored clean.
- **The format follows the column.** A `String` or `Option<String>` column holds HTML and a `Json<Value>` or `Option<Json<Value>>` one holds TipTap JSON, through the `RichContent` trait, so there is no `json()` to forget or to put on the wrong column, as with P30's `multiple`. Any other column doesn't compile, with a diagnostic that says why. A blank editor stores `NULL`, or `""` on a column that isn't nullable.
- **Attachments are P30 uploads.** The toolbar's image button uploads through `POST {panel}/uploads` and inserts the image with the upload's token in `data-id` and a local preview in `src`. The save resolves each `data-id` as P30 resolves a token or a stored path, so an ID that is neither an upload of this field and session nor an image the record already holds is a `422`, as P30 rejects a foreign path. A resolved image stores its path in `data-id`, and its public URL in `src` on a public disk; on a private disk it stores no `src`, which would expire, and the editor shows it through the signed URLs in `fileUrls`. A last ammonia pass keeps only the `data-id`s that the save resolved. Images the content drops are deleted after the commit, as P30 deletes a replaced file. The attachment rules default to Filament's: PNG, JPEG, GIF and WebP up to 12 MB.
- **Lazy editors.** TipTap 3 loads in a chunk of its own when a form shows a rich editor, and marked with DOMPurify when it shows a Markdown editor, so the first load stays in its budget.
- **Markdown is stored as written.** As in Filament, a `MarkdownEditor` sanitizes only where it renders: its preview renders with [marked](https://www.npmjs.com/package/marked) 18 (GitHub-flavoured) and sanitizes with [DOMPurify](https://www.npmjs.com/package/dompurify) 3. The toolbar edits the textarea through `insertText`, so the browser's own undo stack holds each change and the undo and redo buttons run it; Ctrl or Cmd with B, I and K run bold, italic and link. Filament's `attachFiles` is left out of v1: the toolbar has its other buttons, with its default groups.
