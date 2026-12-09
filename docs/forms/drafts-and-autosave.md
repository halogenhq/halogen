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

Recover unsaved resource-form values, retry failed saves and enable automatic saving on Edit.

Before you start: drafts and the save bar are automatic; autosave is configured on [`#[halogen::resource]`](../resources/resource-attribute.md).

## Recover a draft

Create and Edit remember unsaved values in their browser-history entry. Returning with Back or Forward restores them beneath **Restored unsaved changes**. Reloading does not restore them. **Discard** returns Edit to the record's values and Create to its defaults.

Successful saves clear the draft. A record-version mismatch prevents restoration, so an older draft cannot reapply values from before another save.

Passwords, uploads and repeaters or builders containing them are excluded. Other fields, including custom fields, retain their values. History encryption protects remembered data and makes it unreadable after logout; see [Security](../production/security.md). With `without_history_encryption()`, history data is plain. [Collaborative editors](../realtime-and-collaboration/collaborative-editing.md) keep their shared drafts on the server.

## Save from anywhere in a long form

A sticky bar keeps **Create** or **Save changes** and **Cancel** visible at the bottom of the window. Editing adds **Unsaved changes**. `Cmd+S` / `Ctrl+S` submits from fields, and the `?` shortcut sheet lists the binding. A running submission shows a spinner and prevents duplicate saves.

To place actions below the form, use `without_sticky_form_actions`:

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

[Wizards](wizard.md) place submission in the last step and omit the sticky bar and save shortcut. [Independently saved sections](section-and-fieldset.md) have their own Save button. [Locked forms](field-authorization.md#lock-a-form) offer no save controls. Binding `Cmd+S` to a Create or Edit header action fails boot because the form reserves it.

## Ask before leaving unsaved changes

Enable `Panel::unsaved_changes_alerts()` for a departure confirmation:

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

In-app navigation asks "Leave this page? Your changes aren't saved." Closing or reloading uses the browser's dialog. Draft retention does not depend on this setting.

## Save while offline

While disconnected, the panel displays "You're offline. Nothing can be saved until the connection is back." in an announced status banner.

A network-failed form save retains input and displays "Not saved, you're offline. Your changes are kept, and they save once you're back online." with **Retry**. Reconnecting retries once. The record's [version check](../resources/stale-saves.md) protects against intervening saves.

Failed page visits offer retry in a toast. Other writes report that nothing was saved without offering a repeat, because repeating those operations may be unsafe.

## Autosave the edit page

Set `autosave` to save after an editing pause:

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

Each pause submits the whole form through normal update authorization, validation, hooks and version checks. A changed record dispatches one `RecordUpdated` event; an unchanged record dispatches none. Create always requires an explicit submission.

Autosave preserves scroll and shows no toast. The bar progresses through **Saving…**, **Saved** or **Not saved**; validation errors remain attached to fields. After failure, another edit starts the next attempt. Edits made during a save remain for the following save.

## Handle a conflict

Every submission includes the record version the form opened with. A mismatch prevents the write. The form merges current record values and asks the user to resolve fields changed on both sides. [Handle concurrent edits](../resources/stale-saves.md) explains the conflict flow.

## Test an autosave

Use `autosave` to send an edit-form submission that returns to Edit without a toast:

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

Use [browser tests](../testing/browser-tests.md) for draft restoration, sticky controls and reconnect behavior.

## See also

- How-to: [Handle concurrent edits](../resources/stale-saves.md)
- How-to: [Customize the Create and Edit pages](../resources/create-and-edit-pages.md)
- Reference: [`#[halogen::resource]`](../resources/resource-attribute.md)
- Testing: [Test forms](../testing/forms.md)
