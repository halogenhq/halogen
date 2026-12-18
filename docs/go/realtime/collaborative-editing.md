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

Two admins edit the same product description and see each other's carets. Their typing goes into a shared draft, and the product changes when one of them saves the form. Start with [broadcasting](set-up.md).

## Keep the drafts

Run the installer with the `--collaboration` flag, beside the renderer that every run names:

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react --collaboration
```

It writes the draft store in `admin/collaboration_drafts.go` and the migration of its table, `halogen_collaboration_drafts`. Add the `{Name, Run}` line that it prints to `All` in `database/migrations/migrations.go`, then run `migrate`.

::include[../../../go/examples/shop/docs/realtime/collaborative-editing/admin/collaboration_drafts.go#realtime/collaborative-editing/1]{meta='title="admin/collaboration_drafts.go"'}

The panel, the resource, the record's key and the field name a document. A draft's bytes hold the shared document, and its version orders the updates to those bytes, apart from the product's own version. `collaboration.New` reads and writes them in the table that it names, on the application's engine.

Register the store with `CollaborationDrafts` on the panel that broadcasts. When the panel's package exists, the installer prints this setter instead of adding it:

::include[../../../go/examples/shop/docs/realtime/collaborative-editing/admin/panel.go#realtime/collaborative-editing/2]{meta='title="admin/panel.go"'}

A collaborative field without a draft store fails the boot:

```text
halogen: the admin panel's products resource's description editor is collaborative, and the panel keeps no drafts: add CollaborationDrafts to the panel
```

## Make a field collaborative

`Collaborative` on the product's [rich editor](../forms/rich-editor.md) shares its description. **Archived** in the status buttons disables the full-width editor, and the table searches by the product's name.

::include[../../../go/examples/shop/docs/realtime/collaborative-editing/admin/products.go#realtime/collaborative-editing/3]{meta='title="admin/products.go"'}

The participants see one document with each other's selections and carets. The carets travel as client events, so without them the carets go and the document still syncs. An editor inside a repeater's or a builder's item stays apart, and without broadcasting the field is an ordinary rich editor.

## Save through the normal update

The first editor starts a missing draft from the saved description. Syncing the draft never updates the product. **Save** sends the shared value with the other fields, and the resource checks authorization, validation and the record's version before it writes.

Typing in the shared field alone starts no autosave, while an autosave that another field starts carries the shared value. Other open forms [take the saved record](presence.md#take-the-others-saves) into the fields that their users left alone.

## Decide who joins

An editor joins with update access to the scoped product, an unlocked form and a field that the Edit operation may write, neither hidden from the user nor read-only for them. The server checks the field's conditions against the saved record on each subscription to the document's channel, each sync and each attachment upload.

A saved **Archived** status keeps everyone out, and changing the status in the form changes nothing until it is saved. A field that isn't a collaborative editor answers `404`. A user who can't join gets `403`, and edits the field alone in a plain editor, whose save meets the usual checks.

## Attach images in a shared document

An upload belongs to the record, so a colleague may save an image that you added. Uploading an attachment for the document asks what joining asks. When a save stores the attachment, the server replaces its upload token in each open draft with the stored path, which later saves submit. Each browser reads the saved attachments' URLs from its own authorized page data.

## Keep or prune old drafts

`halogen:prune`, and the panel's hourly prune, delete the drafts left idle for 30 days. To keep them a week, set `CollaborationDraftRetention` after the store:

::include[../../../go/examples/shop/docs/realtime/collaborative-editing/retention/panel.go#realtime/collaborative-editing/4]{meta='title="admin/panel.go"'}

A retention that isn't positive fails the boot, and so does one without `CollaborationDrafts`. After a prune, the next editor starts again from the saved description.

## Know the limits

The field's collaboration route, `GET` and `POST {record}/fields/{field}/collaboration`, serves the part of the draft that the browser lacks and merges each update into it. It relays the updates on the document's private channel. An update over 6,000 bytes travels without its content, and the browsers fetch the state they miss. **Undo** and **Redo** undo only the participant's own changes.

The resource's check for [concurrent saves](../resources/stale-saves.md) still protects the submitted record.

## See also

- Reference: [Rich editor](../forms/rich-editor.md)
- How-to: [Handle concurrent edits](../resources/stale-saves.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
