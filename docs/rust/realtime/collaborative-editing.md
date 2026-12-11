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

Let admins type a product description together while its saved value still follows the resource update path. Configure [broadcasting](set-up.md) before registering a shared draft store.

## Keep the drafts

`laravel halogen:install --collaboration` generates the draft model and migration:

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

A draft belongs to one panel, resource, primary key and field. Its bytes hold the shared document; its version coordinates concurrent draft updates. The macro implements the model's draft storage queries.

Register it on the panel:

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

A collaborative field without a registered draft store fails the boot check.

## Make a field collaborative

Add `collaborative` to the product's rich editor:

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

The shared document merges typing and selections, and carets identify other participants. Client events carry caret identity; disabling those events removes carets while document synchronization continues. Editors inside repeater and builder items remain plain editors.

## Save through the normal update

The draft starts from the saved value when absent. Synchronizing it doesn't update the product. **Save** submits the shared field with the rest of the form through authorization, validation and version checks.

Collaborative typing doesn't initiate autosave. A manual save, or an autosave initiated by another field, still includes its value. Other open forms receive the committed result through their saved-record merge.

## Decide who joins

Joining requires update access to the scoped record, an unlocked form and a field writable on Edit. The server evaluates field conditions against saved values on every sync, attachment upload and subscription.

The sample excludes archived products when their saved status makes the field disabled. Changing an unsaved status doesn't change the server's participation check. A refused participant receives a plain editor and still meets ordinary access checks when saving.

## Attach images in a shared document

Uploads belong to the record so another participant can save them. After storage, the server replaces upload tokens in the draft with stored paths and display URLs. Subsequent saves send paths rather than consumed tokens. Each browser resolves saved attachments through its own authorized page data.

## Keep or prune old drafts

`halogen:prune` removes drafts idle for 30 days. Configure another positive retention span after the store:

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

A nonpositive span panics while building the panel. Opening after pruning starts from the saved record again.

## Know the limits

The field's collaboration route serves and merges its document, relaying updates over its private channel. Oversized relays prompt a document fetch. **Undo** and **Redo** affect the participant's own edits.

Without broadcasting or a configured Reverb connection the field behaves as a plain rich editor. The resource's concurrent-save check still protects submitted records.

## See also

- Reference: [Rich editor](../forms/rich-editor.md)
- How-to: [Handle concurrent edits](../resources/stale-saves.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
