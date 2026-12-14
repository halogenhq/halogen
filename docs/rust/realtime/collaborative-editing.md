---
title: Write rich text together
description: Share a rich-text draft and live carets across editors while saving the record through its normal validation and version check.
type: how-to
related:
  - forms/rich-editor
  - realtime/presence
  - realtime/set-up
  - resources/stale-saves
prerequisites:
  - realtime
filament: RichEditor
---

Let two admins edit the same product description and see each other's carets. Their typing goes into a shared draft. The product changes when someone saves the form. Start with [broadcasting](set-up.md).

## Keep the drafts

Run `laravel halogen:install --collaboration` and apply the migration. The generated `CollaborationDraft` model uses `#[halogen::collaboration_draft]` to implement draft storage.

::include[../../../rust/examples/shop/src/docs/realtime/collaborative_editing.rs#realtime/collaborative-editing/1]{meta='title="src/models/collaboration_draft.rs"'}

The panel, resource, record's primary key and field identify a document. `state` holds its bytes. `version` coordinates concurrent updates to those bytes independently of the product's version.

Import `CollaborationDraft` from `crate::models`. Register it with `Panel::collaboration_drafts` on the broadcasting panel.

::include[../../../rust/examples/shop/src/docs/realtime/collaborative_editing.rs#realtime/collaborative-editing/2]{meta='title="src/admin/mod.rs"'}

The panel fails its boot check if a collaborative field has no draft store.

## Make a field collaborative

In `ProductResource::form`, enable `RichEditor::collaborative` on `Product::description`. `ProductStatus` supplies the status buttons. Selecting **Archived** disables the full-width editor. The table still searches by product name.

::include[../../../rust/examples/shop/src/docs/realtime/collaborative_editing.rs#realtime/collaborative-editing/3]{meta='title="src/admin/resources/products.rs"'}

Participants see one document with shared selections and carets. Disabling client events removes carets but leaves document synchronization running. Editors in repeater and builder items stay independent.

## Save through the normal update

The first editor starts a missing draft with the saved description. **Save** sends the shared value with the other fields. The resource checks authorization, validation and the record version before writing.

Collaborative typing alone won't trigger autosave. An autosave triggered by another field includes the shared value. Other open forms [merge the saved record](presence.md#take-the-others-saves).

## Decide who joins

An editor needs update access to the scoped product, an unlocked form and a field writable on Edit. The server checks the saved record on each subscription, sync and attachment upload.

For example, a saved archived status prevents participation. Changing the status locally doesn't change that check. A user who can't join gets a plain editor subject to the usual save checks.

## Attach images in a shared document

An upload belongs to the record, so a colleague can save an image you added. After storage, the server replaces draft upload tokens with stored paths and display URLs. Later saves submit the paths. Each browser gets attachment URLs through its own authorized page data.

## Keep or prune old drafts

`halogen:prune` removes drafts after 30 days of inactivity by default. To keep them for a week, import `laravel::time::ToSpan` and set `collaboration_draft_retention` after registering the store.

::include[../../../rust/examples/shop/src/docs/realtime/collaborative_editing.rs#realtime/collaborative-editing/4]{meta='title="src/admin/mod.rs"'}

A zero or negative span panics during panel construction. After pruning, the next editor starts with the saved description.

## Know the limits

The field's collaboration route merges the document and relays updates on a private channel. If an update exceeds the relay limit, browsers fetch the missing state. **Undo** and **Redo** affect only the participant's own changes.

Without broadcasting and a configured Reverb connection, the field works as an ordinary rich editor. The resource still checks for concurrent saves.

## See also

- Reference: [Rich editor](../forms/rich-editor.md)
- How-to: [Handle concurrent edits](../resources/stale-saves.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
