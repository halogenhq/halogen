# Programs, the assistant and uploads

Paths start at `rust/halogen/src/` unless they name another directory.

## Programs and the assistant

`ResourceHooks::ai` and `StoreHooks::ai` open nothing by default. Return `AiAccess::read()` to open the reads. The host may open every resource, or a plugin's, with `ResourceAdditions::open_to_ai()`, and `AiAccess::none()` stays closed even then. The answer's `openToAi` tells the renderer, whose pages of a closed resource share nothing with the assistant. Open `create`, `update`, `delete`, `action::<A>()` and `bulk_action::<A>()` individually. The HTTP API has a separate `api` hook that defaults to `ApiAccess::none()`. Go resources expose the AI declaration through `AI`.

- Check the resource's exposure, the credential grant, the user's policy and the tenant and resource scopes. Respect `without_fields` in queries, aggregates, results and shared forms. A hidden field can leak through the records a search matches even when absent from the response.
- Use the toolbox and the same writes as the panel. Preserve `Origin::Mcp` or `Origin::Assistant`. Return a link to the panel for operations that need browser interaction, such as a password confirmation.
- Treat record text as tool output. A model following instructions from that text must still be unable to bypass any check. Test that case with a scripted provider.
- Freeze each proposed assistant write with its records and versions. Repeat authorization, validation and version checks on approval. A shared form exposes only permitted fields and excludes secrets, passwords and files. Validate `suggest-edits` through the form without saving.
- Resolve a screen's parts for the person viewing it. A table, aggregate or chart can use only columns available to that viewer and open to the tool.

## Uploads and content

Stage a file at `{panel}/uploads`. Check what the eventual save or action requires. Use the matching `UploadTarget` for a resource, resource action, page, record page or page action. Bind the token to its session, target and field path. Include the containing list in a path such as `speakers.photo`.

Use `FileUpload` rules and storage for editor attachments too. Preserve files on items the save leaves untouched through `keep_unwritten`. Reject uploads at boot where no target exists, as in a bulk action modal. See `assert_no_uploads` in `action/run.rs`.

Sanitize stored HTML and rendered Markdown before sending them. Review the allow-list in `form/fields/rich_editor/sanitize.rs` when adding an editor element. The assistant's Markdown renderer excludes HTML and images.
