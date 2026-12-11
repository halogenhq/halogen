---
title: Write rich text together
description: Share a rich-text draft and live carets across editors while saving the record through its normal validation and version check.
type: how-to
related:
  - forms/rich-editor
  - realtime-and-collaboration/presence
  - realtime-and-collaboration/set-up
  - resources/stale-saves
prerequisites:
  - realtime-and-collaboration
filament: RichEditor
---

Let the shop's admins write a product description together, sharing text, carets and selections before anyone saves the record.

Before you start: [Set up broadcasting](set-up.md); collaborative fields use the panel's Reverb connection.

## Keep the drafts

Run `laravel halogen:install --collaboration` to generate `src/models/collaboration_draft.rs`, its export from `crate::models` and the migration for `halogen_collaboration_drafts`:

```rust,standalone_crate {title="src/models/collaboration_draft.rs"}
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// The draft of a collaborative field of a record, which its open forms write together
/// until one of them saves.
#[model(table = "halogen_collaboration_drafts")]
#[halogen::collaboration_draft]
pub struct CollaborationDraft {
    pub id: Ulid,
    pub panel: String,
    pub resource: String,
    pub record_key: String,
    pub field: String,
    pub state: Vec<u8>,
    pub version: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
# fn main() {}
```

Each row stores one field's shared document, identified by panel, resource, record key and field name. `state` holds the document bytes; `version` coordinates concurrent draft writes. `#[halogen::collaboration_draft]` implements the storage queries on your model.

Register the store on the panel with `Panel::collaboration_drafts::<CollaborationDraft>()`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::{CollaborationDraft, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .broadcasting()
        .collaboration_drafts::<CollaborationDraft>()
}
# fn main() {}
```

The panel fails its boot check if a collaborative field has no draft store.

## Make a field collaborative

Use `RichEditor::collaborative()` in the product resource's form:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, RichEditor, TextInput, ToggleButtons, field};
use halogen::HasOptions;
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy, ProductStatus};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            ToggleButtons::new(Product::status).options(ProductStatus::options()),
            // Admins write a description together, until the product is archived.
            RichEditor::new(Product::description)
                .collaborative()
                .disabled_when(field(Product::status).eq("archived"))
                .column_span_full(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

The editor binds to a shared [Yjs](https://yjs.dev) document for that record and field. Edits merge as users type, and each editor shows the others' carets and selections with their display names.

Caret information contains the user's key, name and avatar URL. It travels through Reverb client events. Refusing client events removes carets while document syncing continues.

## Save through the normal update

A draft starts from the field's saved value when no draft exists. Syncing changes the draft and the value in each open form; it doesn't update the record.

**Save** submits that value with the rest of the form through the resource's policy, validation and [version check](../resources/stale-saves.md). Other forms receive the saved record through the [live record merge](presence.md#take-the-others-saves).

Collaborative edits don't start [autosave](../forms/drafts-and-autosave.md). The draft already stores them, and autosaving from every participating form would race their record versions. A manual save still includes the collaborative field, as does an autosave triggered by a different field.

## Decide who joins

Joining requires access to update the scoped record, an unlocked form and a field the user can write on the edit page. The server evaluates the field against the record's saved values. [`visible_for`](../forms/field-authorization.md), read-only settings, disabled settings and [conditions](../forms/conditions.md) can prevent access.

The same check runs for every sync request, attachment upload and channel subscription. A refused user gets a plain editor instead of the shared draft. Their eventual save still passes the form's access and condition checks.

In the example, an archived product's saved status prevents participation from the next sync. Changing the status in an unsaved form doesn't alter that server check. Shop's `ProductPolicy` also keeps staff, who can only read the catalog, out of product drafts.

## Attach images in a shared document

Attachments upload for the record, so any participant's save can store an image uploaded by another participant. Before storage, the uploading browser shows its local preview.

After a save stores uploads, the server replaces their tokens in the draft with stored paths and display URLs. All open editors receive the replacement, including the browser that saved. Further saves therefore send paths instead of spent upload tokens.

When a document starts from the saved value, it uses image paths rather than the edit page's expiring signed URLs. Each browser resolves stored images through the URLs supplied by its own page.

## Keep or prune old drafts

Schedule `halogen:prune` to delete drafts that have been idle for 30 days. After pruning, opening the form starts a draft from the saved record again. Set a different interval with `collaboration_draft_retention` after registering the store:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;
use laravel::time::ToSpan;

use crate::models::{CollaborationDraft, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .broadcasting()
        .collaboration_drafts::<CollaborationDraft>()
        .collaboration_draft_retention(7.days())
}
# fn main() {}
```

A retention span that isn't positive panics when the panel is built.

## Know the limits

Document updates use `POST {panel}/{resource}/{key}/fields/{field}/collaboration`. The server merges them into the stored draft and relays them on `halogen-collaboration.{panel}.{resource}.{key}.{field}`, a private channel. A browser fetches the draft through `GET` on the same route when joining or receiving notice of an update too large to relay.

**Undo** and **Redo** affect your own edits. Editors inside repeater or builder items remain plain editors. Without broadcasting or a configured Reverb connection, collaborative fields also act as plain editors, with concurrent saves handled by the record's version check.

## Test it

Use `halogen::testing` to start, sync and read drafts through the same routes as browsers. Its broadcast-fake assertions verify draft updates without a record write. [Test events, notifications and realtime](../testing/events-and-notifications.md) shows the helpers and `yrs` updates used in tests.

## See also

- Reference: [`RichEditor`](../forms/rich-editor.md)
- Guide: [Show who else is editing](presence.md)
- Guide: [Handle concurrent edits](../resources/stale-saves.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
