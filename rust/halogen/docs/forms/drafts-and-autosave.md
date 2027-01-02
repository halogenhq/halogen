# Drafts & Autosave

Keep unsaved changes, warn before leaving a form and save it automatically.

## Introduction

Your team may leave a form before saving it, by accident or to look something up. Halogen keeps what they typed as a draft in the browser. You may also save the edit page for them after a pause in typing:

```rs title="src/admin/resources/products.rs"
use std::time::Duration;

use halogen::form::{Form, RichEditor, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name,
    autosave = Duration::from_secs(5)
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            RichEditor::new(Product::description),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }
}
```

A draft is never written to your database. An automatic save is, in the same way as a click on **Save**.

## Recovering a draft

You don't need to set up anything for drafts. If someone leaves a create or edit page and comes back with the browser's Back button, their changes are still in the form. A message says "Restored unsaved changes" and offers to discard them.

A draft lasts as long as the page stays in the history of that tab. It's lost when someone reloads the page or closes the tab.

If someone else changes the record in the meantime, Halogen drops the draft and shows the saved values. This needs the [version check](../resources/editing-records.md#stale-saves), which is on by default. Without it, the draft comes back over the newer values.

### Values that aren't kept

A draft never holds a password or an uploaded file. If a repeater, a builder or a [related record](sections.md#edit-one-related-record) contains one of these fields, all of it is left out. Your team needs to enter those values again.

The rest is encrypted in the browser's history. If you call `without_history_encryption` on the panel, drafts and visited pages stay there unencrypted. See [security](../production/security.md) before you do.

## Warning before leaving a form

If someone opens another page while their form has changes, the panel asks "Discard your changes?". It asks the same when they close a [modal](../actions/modals.md) with a form. When they reload the page or close the tab, the browser asks in its own words.

Since drafts keep the changes on create and edit pages, you may find that your team doesn't need the question. Turn it off using the panel's `without_unsaved_changes_alerts` method:

```rs title="src/admin/mod.rs"
.without_unsaved_changes_alerts()
```

A modal and a [page of your own](../panels/custom-pages.md) keep no draft. Once the question is off, someone who leaves them loses their changes without a warning.

## Saving automatically

The resource's `autosave` argument takes the time to wait after the last change, as in the first example. Only the edit page saves by itself. On the create page, someone has to submit the form.

An automatic save checks permissions, validates the form and runs your [hooks](../resources/lifecycle-hooks.md), as any other save does. It doesn't show a notification. The [status beside the buttons](#the-status-of-a-save) tells your team whether the changes are saved.

Sometimes a save has to wait:

- If a value is wrong, it shows the error and tries again after the next change.
- If a file is still uploading, it waits until the upload is done.
- If a save is already running, it saves the later changes afterwards.
- If two people changed the same field, it waits until someone [chooses which value to keep](../resources/editing-records.md#stale-saves).
- If the connection drops, it tries again once the browser is back online or after the next change.

If two people changed different fields, nobody needs to choose. Halogen keeps both changes and saves again.

In a text that [several people edit together](rich-editor.md#writing-together), typing doesn't start an automatic save. The editor keeps its own shared draft.

:::warning
Avoid autosave on a form whose hooks do something you can't undo, such as sending an email to a customer. A half-finished change may be saved.
:::

### Saving with the keyboard

Your team may also press Cmd+S or Ctrl+S to save. The shortcut does nothing while the form is saving or uploading a file. It isn't available in a form with a [wizard](sections.md#wizard) or in a [locked](conditional-fields.md#locking-the-whole-form) form.

## The status of a save

The form shows one status beside its buttons, the first of these that applies:

| Status | When |
|---|---|
| Saving… | A save is running. |
| Not saved | The last save failed. A **Try again** button sends it again. |
| The server didn't answer | The connection dropped during the save, so it may have reached the server. **Try again** sends it again. |
| 3 errors | Three fields have a wrong value. A click goes to the next one. |
| Unsaved changes | The form has changes that aren't saved. |
| Saved | The last automatic save succeeded. |

Your team may go on typing while a save runs. If the save returns to the same form, what they changed stays there as an unsaved change. If a new record opens its edit page, they stay there as a draft. If the save opens any other page, those later changes are lost.

If the connection drops, the form keeps its values. Once the browser is back online, it saves again by itself when a repeat can't write twice:

- A save that started offline never reached the server, so it goes again.
- An edit goes again too, because the server [notices a save that came first](../resources/editing-records.md#stale-saves). If you turned that check off, it waits for **Try again**.
- A new record whose answer was lost may exist already. Your team checks the list, and then uses **Try again** if it's missing.

If a [live field](conditional-fields.md#live-fields) couldn't get its answer, a save asks for it again first. It isn't sent until the answer arrives, so the values that your function sets are never out of date.

If a save finds a wrong value, the form goes to the first one. It opens the [tab](sections.md#tabs), the section or the item that holds the field.

## Keeping the buttons at the end of the form

By default, the buttons stay at the bottom of the window. If a form is short, you may keep them at its end using `without_sticky_form_actions`:

```rs title="src/admin/resources/categories.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name,
    without_sticky_form_actions
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .required()
                .max_length(255)
                .unique(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns([TextColumn::new(Category::name).searchable()])
    }
}
```

If the whole form is one card, the buttons are in the footer of that card. The form of a [custom page](../panels/custom-pages.md) does the same without a setting, except on a phone, where its button stays at the bottom of the window.

## Testing an automatic save

The test kit may send an automatic save for you. This test checks that it stores the description of a product:

```rs title="tests/products.rs"
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_autosave_keeps_the_description(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let description = "<p>Closed-back, 40 hours a charge.</p>";

    let edit = app
        .halogen()
        .edit::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource::<ProductResource>();
    app.halogen()
        .autosave::<ProductResource>(
            &product.slug,
            edit.submitted()
                .set(Product::description, Some(description.to_owned())),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let product = Product::find(product.id).await?.expect("the product");
    assert_eq!(product.description.as_deref(), Some(description));
    Ok(())
}
```

For the other requests, see [testing resources](../testing/resources.md).

## Available methods

| Option | Method | Does |
|---|---|---|
| Automatic save | `autosave` on a resource | Save the edit page after a pause. |
| Buttons | `without_sticky_form_actions` on a resource | Keep the buttons at the end of the form. |
| Warning | `without_unsaved_changes_alerts` on a panel | Leave a changed form without a question. |
| Encryption | `without_history_encryption` on a panel | Keep drafts unencrypted in the history. |
