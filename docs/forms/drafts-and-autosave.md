---
title: Keep drafts and autosave
description: Recover unsaved form values through browser history, retry interrupted saves, and autosave edit pages with conflict checks.
type: how-to
related:
  - resources/stale-saves
  - resources/create-and-edit-pages
  - production/security
  - testing/forms
prerequisites:
  - forms
filament: Unsaved changes alerts
---

Keep unsaved values when a user returns through browser history, retry a save after a lost connection, and save an edit page as they work.

Before you start: drafts and the save bar need nothing from you; autosave is a [`#[halogen::resource]`](../resources/resource-attribute.md) argument.

## Recover a draft

A resource's create and edit forms keep what the user typed and hasn't saved. When the user comes back to that history entry through Back or Forward, it opens with those changes under the bar **Restored unsaved changes**. Reloading the page doesn't restore a draft. Its **Discard** button starts the form over: from the record on the edit page, from the defaults on the create page.

A draft is dropped once the form saves, and when the record's version changes, whoever saved it, so a draft never brings back values from before someone else's save.

A draft never holds a password, a file upload, or a repeater or builder that holds either, so those values stay out of the browser's storage. Other fields, including host-defined fields, keep their values in the draft. The draft lives in the page's entry of the browser's history, which the panel's history encryption keeps encrypted, and a logout makes it unreadable (see [Security](../production/security.md)). A panel with `without_history_encryption()` keeps drafts as plain data in the history. A [collaborative](../realtime-and-collaboration/collaborative-editing.md) rich text field keeps its draft on the server instead, shared by everyone in its document.

## Save from anywhere in a long form

While a create or edit form runs past the bottom of the window, its buttons stay in a bar along that edge: **Create** or **Save changes**, and **Cancel**. As soon as a value changes, the bar says **Unsaved changes**. `Cmd+S` or `Ctrl+S` saves from inside any field, and the shortcut sheet that `?` opens lists it. While a save is on its way, its button shows a spinner and can't send the form twice.

`without_sticky_form_actions` puts the buttons under the form:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name,
    without_sticky_form_actions
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug).required().max_length(255).unique(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name).searchable(),))
    }
}
# fn main() {}
```

A form with a [wizard](wizard.md) shows its buttons in the wizard's last step, and has neither the bar nor the shortcut. A [section that saves alone](section-and-fieldset.md) adds a **Save** button under its own fields. A [locked form](field-authorization.md#lock-a-form) offers no way to save at all. The panel fails to boot when a header action of a create or edit page binds `Cmd+S`, since the form binds it there.

## Ask before leaving unsaved changes

`Panel::unsaved_changes_alerts()` asks the user to confirm before they leave a form with unsaved changes, whether through a link, by closing the tab or by reloading it:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).unsaved_changes_alerts()
}
# fn main() {}
```

For an in-app visit, the question reads "Leave this page? Your changes aren't saved." Closing or reloading the tab uses the browser's own confirmation. The draft remains in its history entry whether or not the panel asks.

## Save while offline

The panel reports the network's own failures:

- As long as the browser is offline, every page shows a banner under its top bar, "You're offline. Nothing can be saved until the connection is back.", in a status region that screen readers announce.
- A form's save that the network fails keeps everything the user typed and says "Not saved, you're offline. Your changes are kept, and they save once you're back online.", with a **Retry** button.
- When the browser is back online, the form saves again by itself, once. The record's [version check](../resources/stale-saves.md) stops that late save from overwriting one made in between.
- A visit whose page fails to load, such as one from the sidebar, shows a toast with a **Retry** button. Any other write the network fails shows a toast that says nothing was saved, with no retry, since a write can't always be repeated safely.

## Autosave the edit page

`autosave` has the edit page save by itself once the user has stopped changing the form for the delay it gives. A product's description runs long, so its edit page saves five seconds after the team stops typing:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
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
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            RichEditor::new(Product::description),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

An autosave saves the whole form under the policy's `update`, the form's validation, the resource's hooks and the version check, so it writes nothing the **Save** button wouldn't. Each pause makes one save of every change since the last, never one per keystroke, and that save dispatches a single `RecordUpdated` event when it changes a column, none when it changes nothing.

An autosave shows no toast and leaves the page where it was scrolled. The bar says **Saving…**, then **Saved**, or **Not saved** when the input is invalid, a hook refuses the save or the network fails, and the form's errors show under their fields as a save's would. After a failed autosave, the next one waits for the user's next change. Whatever the user types while an autosave runs stays in the form for the next one. The create page never autosaves: a record is created only when the user asks.

## Handle a conflict

Two people editing one record never overwrite each other's work. Every save, an autosave included, sends the version of the record the page opened, and a save that finds the record changed meanwhile writes nothing. The page then takes the record's current values into the form and asks, for each field both sides changed, which value to keep. [Handle concurrent edits](../resources/stale-saves.md) explains the version and how to choose it.

## Test an autosave

`autosave` sends the form as the edit page does when it saves by itself, and returns to the edit page with no toast:

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_autosave_keeps_the_description(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let description = "<p>Closed-back, 40 hours a charge.</p>";

    app.halogen()
        .autosave::<ProductResource>(
            &product.slug,
            FormData::new()
                .set(Product::name, product.name.clone())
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

Drafts, the bar and the offline save run in the browser, so a [browser test](../testing/browser-tests.md) covers them.

## See also

- How-to: [Handle concurrent edits](../resources/stale-saves.md)
- How-to: [Customize the Create and Edit pages](../resources/create-and-edit-pages.md)
- Reference: [`#[halogen::resource]`](../resources/resource-attribute.md)
- Testing: [Test forms](../testing/forms.md)
