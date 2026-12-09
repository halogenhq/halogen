---
title: Write rich text together
description: Let several users write one rich editor at once, with live carets, in a shared draft that reaches the record only when someone saves.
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

Let two admins write a product's description at the same moment, each seeing the other's caret and selection, with nothing saved until one of them saves.

Before you start: [Set up broadcasting](set-up.md). The edits travel between the browsers through Reverb, so a collaborative field needs a panel that broadcasts.

## Keep the drafts

`laravel halogen:install --collaboration` writes the drafts' model to `src/models/collaboration_draft.rs`, exports it from `crate::models`, and writes the migration of its table, `halogen_collaboration_drafts`:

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

One row holds one field of one record: its panel, resource and key, the field, the document's state as bytes, and its version. `#[halogen::collaboration_draft]` implements the store's queries for the model, so the `halogen` crate itself needs no database driver.

`Panel::collaboration_drafts::<CollaborationDraft>()` keeps the drafts there:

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

The panel fails to boot with a collaborative field and no drafts.

## Make a field collaborative

`RichEditor::collaborative` turns the field into one shared document per record and field, a [Yjs](https://yjs.dev) document that the editor writes. Each browser's edits merge into it as they're typed, without overwriting anyone's, and each writer's caret and selection show in the others' editors with their name:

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

The carets carry each user's key, name and avatar, and nothing else. They travel as Reverb's client events; where the Reverb app refuses them, the editors still sync, without carets.

## Save through the normal update

The shared document is a draft. Syncing never saves: the draft is the field's value in each open form, and the record changes only when someone saves, through the resource's update with its policy, its validation and its [version check](../resources/stale-saves.md), like any other save. The other open forms then take the saved record, as [live record forms](presence.md#take-the-others-saves) do. A document with no draft starts from the field's saved value.

An edit of the shared document, your own or another browser's, starts no [autosave](../forms/drafts-and-autosave.md), since the draft already keeps it. Otherwise a resource that autosaves would save the record from every open form at once, each racing the others' version. Your own save still sends the field's value with the rest of the form, and so does an autosave that a change of another field starts.

## Decide who joins

A user joins the document only when the resource's policy lets them `update` the record, the form isn't locked, and the field is theirs to write on the edit page as it opens on the record's saved values. A field that [`visible_to`](../forms/field-authorization.md) hides from them, or that is read-only or disabled for them, or that a [condition](../forms/conditions.md) over those values hides or disables, keeps them out.

The check runs on every sync, every upload of an attachment, and every subscription to the document's channel, so a user who may only read the record, or who doesn't reach it at all, never sees the draft. A user whom the server refuses edits the field alone, as a plain editor, and their save writes it under the form's own conditions.

In the sample above, a product that someone archives freezes its description: from the next sync, nobody joins its draft until its status permits editing again. Shop's staff read the catalog without writing it, so `ProductPolicy` keeps them out of every product's draft.

## Attach images in a shared document

An image attached in the document uploads for the record, by any user who may join the document, so whoever saves next takes it, whichever browser attached it. Until then it shows to the user who attached it from their browser's own preview.

Once a save stores it, the server settles the draft: each image of that save's uploads holds its stored path in place of its upload token, with the URL that shows it, a public file's URL or a private file's signed one. Every open editor receives the change, the saver's too, so the next save sends the stored path rather than a token already spent. A document that starts from the saved value takes the images' paths without the edit page's signed URLs, which would expire while the draft lives on, and each browser shows a stored image from the URL that its own page gives the path.

## Keep or prune old drafts

`halogen:prune`, which your application schedules, deletes the drafts that no edit changed for 30 days, and the next user to open the form starts again from the saved value. `collaboration_draft_retention` sets another span:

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

A retention that isn't positive panics when the panel is built, so the panel fails to start.

## Know the limits

- A browser sends each edit to `POST {panel}/{resource}/{key}/fields/{field}/collaboration`, which merges it into the draft and relays it to the other browsers on the document's private channel, `halogen-collaboration.{panel}.{resource}.{key}.{field}`. A browser that opens the form loads the draft from the same route with `GET`, and so does one that hears of an edit too large to relay, such as a long paste.
- **Undo** and **Redo** take back your own edits alone, never what the others wrote.
- An editor inside a repeater's or a builder's items stays a plain editor.
- Without broadcasting, or without a Reverb connection, the field is a plain editor, and two people's saves meet the [version check](../resources/stale-saves.md) as any other field's do.

## Test it

`halogen::testing` starts, syncs and reads a record's draft as browsers do, and asserts over the broadcast fake that an update reached the draft and changed no record. [Test events, notifications and realtime](../testing/events-and-notifications.md) shows the helpers, with `yrs`, the Rust port of Yjs, writing the updates a test sends.

## See also

- Reference: [`RichEditor`](../forms/rich-editor.md)
- Guide: [Show who else is editing](presence.md)
- Guide: [Handle concurrent edits](../resources/stale-saves.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
