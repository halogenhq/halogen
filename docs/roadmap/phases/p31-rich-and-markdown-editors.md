# P31: RichEditor and MarkdownEditor

- **Status:** todo
- **Effort:** 4 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** P30
- **Priority:** must-v1 (RichEditor); should-v1 (MarkdownEditor)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T31.1 | `RichEditor::new(Post::body)` stores HTML, or TipTap JSON on `Json<Value>` with `json()`. The server sanitizes with an allow-list at dehydrate time, so stored content is safe whatever the client sends; the sanitizer crate is to be chosen and verified (unverified). Attachments go through the P30 pipeline, with attachment-ID tamper protection always on. Toolbar configuration. | `crates/halogen/src/form/fields/rich_editor.rs`, `packages/react/src/components/fields/rich-editor.tsx` | todo |
| T31.2 | `MarkdownEditor::new(col)`: a textarea, toolbar and preview; sanitized only when rendered (`F5/packages/forms/docs/11-markdown-editor.md:17`). | `crates/halogen/src/form/fields/markdown_editor.rs`, `packages/react/src/components/fields/markdown-editor.tsx` | todo |

**Acceptance:** a `<script>` or `onerror=` payload posted directly is stored stripped (feature test); a foreign attachment ID is rejected.
