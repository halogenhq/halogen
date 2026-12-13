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

Let admins type a product description together while its saved value still follows the resource's update path. Configure [broadcasting](set-up.md) before registering a shared draft store.

## Keep the drafts

`laravel halogen:install --collaboration` writes the draft store and the migration of its table, `halogen_collaboration_drafts`, and prints the line that adds the migration to `migrations.All`:

::include[../../../go/examples/shop/docs/realtime/collaborative-editing/admin/collaboration_drafts.go#realtime/collaborative-editing/1]{meta='title="admin/collaboration_drafts.go"'}

A draft belongs to one panel, resource, record key and field. Its bytes hold the shared document; its version coordinates concurrent draft updates. `collaboration.New` reads and writes them in the table that it names, on the application's engine.

Register it on the panel:

::include[../../../go/examples/shop/docs/realtime/collaborative-editing/admin/panel.go#realtime/collaborative-editing/2]{meta='title="admin/panel.go"'}

A collaborative field without a registered draft store fails the boot check:

```text
halogen: the admin panel's products resource's description editor is collaborative, and the panel keeps no drafts: add CollaborationDrafts to the panel
```

## Make a field collaborative

Add `Collaborative` to the product's rich editor:

::include[../../../go/examples/shop/docs/realtime/collaborative-editing/admin/products.go#realtime/collaborative-editing/3]{meta='title="admin/products.go"'}

The shared document merges typing and selections, and carets identify other participants. Client events carry caret identity; disabling those events removes carets while document synchronization continues.

## Save through the normal update

The draft starts from the saved value when absent. Synchronizing it doesn't update the product. **Save** submits the shared field with the rest of the form through authorization, validation and version checks.

Collaborative typing doesn't initiate autosave. A manual save, or an autosave initiated by another field, still includes its value. Other open forms receive the committed result through their saved-record merge.

## Decide who joins

Joining requires update access to the scoped record, an unlocked form and a field writable on Edit, neither hidden from the user nor read-only for them. The server evaluates the field's conditions against the record's saved values on every sync and attachment upload.

The sample excludes archived products when their saved status makes the field disabled. Changing an unsaved status doesn't change the server's participation check. A field that isn't a collaborative editor is a `404`, and a refused participant gets a `403` and still meets ordinary access checks when saving.

## Attach images in a shared document

Uploads belong to the record, so another participant can save them. An upload of an attachment for the document asks what joining asks. Each browser resolves saved attachments through its own authorized page data.

## Keep or prune old drafts

`halogen:prune`, and the panel's hourly prune, remove drafts idle for 30 days. Configure another positive retention after the store:

::include[../../../go/examples/shop/docs/realtime/collaborative-editing/retention/panel.go#realtime/collaborative-editing/4]{meta='title="admin/panel.go"'}

A retention that isn't positive, or one without `CollaborationDrafts`, fails the boot. Opening after pruning starts from the saved record again.

## Know the limits

The field's collaboration route, `GET` and `POST {record}/fields/{field}/collaboration`, serves the draft beyond the browser's state vector and merges each update into it, relaying updates over the document's private channel. Oversized relays prompt a document fetch. **Undo** and **Redo** affect the participant's own edits.

The resource's concurrent-save check still protects submitted records.

## See also

- How-to: [Set up broadcasting](set-up.md)
- How-to: [Show who else is editing](presence.md)
- Explanation: [The life of a write](../concepts/writes.md)
- How-to: [Customize the Edit page](../resources/edit-page.md)
