---
title: Write rich text together
description: Share a rich-text draft and live carets across editors while saving the record through its normal validation and version check.
type: how-to
related:
  - forms/rich-editor
  - realtime/presence
  - realtime/set-up
  - resources/lifecycle-hooks
prerequisites:
  - realtime
filament: RichEditor
---

Two admins edit the same product description and see each other's carets. Their typing goes into a shared draft, and the product changes when one of them saves the form. Start with [broadcasting](set-up.md).

## Keep the drafts

Run `laravel halogen:install --collaboration` and apply the migration. The generated `CollaborationDraft` model derives `halogen::CollaborationDraftStore` after its `#[model(..)]`, which implements `halogen::store::CollaborationDraftStore` over the table: one draft per document, replaced only at the version that its writer read.

::include[../../../rust/examples/shop/docs/realtime/src/collaborative_editing.rs#realtime/collaborative-editing/1]{meta='title="src/models/collaboration_draft.rs"'}

The panel, the resource, the record's key and the field name a document. `state` holds its bytes, and `version` orders the updates to those bytes, apart from the product's own version.

Import `CollaborationDraft` from `crate::models`, and register it with `Panel::collaboration_drafts` on the panel that broadcasts.

::include[../../../rust/examples/shop/docs/realtime/src/collaborative_editing.rs#realtime/collaborative-editing/2]{meta='title="src/admin/mod.rs"'}

A panel with a collaborative field and no draft store fails its boot check.

## Make a field collaborative

In `ProductResource::form`, `RichEditor::collaborative` shares `Product::description`. `ProductStatus` gives the status buttons, and **Archived** disables the full-width editor. The table searches by the product's name.

::include[../../../rust/examples/shop/docs/realtime/src/collaborative_editing.rs#realtime/collaborative-editing/3]{meta='title="src/admin/resources/products.rs"'}

The participants see one document with each other's selections and carets. Without client events, the carets go and the document still syncs. Editors inside repeater and builder items stay apart.

## Save through the normal update

The first editor starts a missing draft from the saved description. **Save** sends the shared value with the other fields, and the resource checks authorization, validation and the record's version before it writes.

Typing in the shared field alone starts no autosave, while an autosave that another field starts carries the shared value. Other open forms [merge the saved record](presence.md#take-the-others-saves).

## Decide who joins

An editor joins with update access to the scoped product, an unlocked form and a field that the Edit operation may write. The server checks the saved record on each subscription, sync and attachment upload.

A saved Archived status keeps everyone out, and changing the status in the form changes nothing until it is saved. A user who can't join gets a plain editor under the usual save checks.

## Attach images in a shared document

An upload belongs to the record, so a colleague may save an image that you added. Once it is stored, the server replaces the draft's upload tokens with stored paths and display URLs, which later saves submit. Each browser reads attachment URLs from its own authorized page data.

## Keep or prune old drafts

`halogen:prune` deletes the drafts left idle for 30 days. To keep them a week, import `laravel::time::ToSpan` and set `collaboration_draft_retention` after registering the store.

::include[../../../rust/examples/shop/docs/realtime/src/collaborative_editing.rs#realtime/collaborative-editing/4]{meta='title="src/admin/mod.rs"'}

A zero or negative span panics while the panel is built. After a prune, the next editor starts again from the saved description.

## Know the limits

The field's collaboration route merges the document and relays updates on a private channel. An update past the relay's limit makes the browsers fetch the state they miss. **Undo** and **Redo** undo only the participant's own changes.

Without broadcasting and a Reverb connection, the field is an ordinary rich editor, and the resource still checks for concurrent saves.

## See also

- Reference: [Rich editor](../forms/rich-editor.md)
- How-to: [Handle concurrent edits](../../resources/lifecycle-hooks.md#stale-saves)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
