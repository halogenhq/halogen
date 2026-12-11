---
title: Keep drafts and autosave
description: Recover unsaved resource-form values and save Edit changes automatically with validation and stale-write protection.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Unsaved changes alerts
---

Recover unsaved resource-form values and save Edit changes automatically with validation and stale-write protection.

Before you start, read [concurrent edits](../resources/stale-saves.md). Draft retention and the sticky save bar need no resource option.

## Recover a draft

Create and Edit remember unsaved values in their browser-history entry. Back or Forward restores them with **Restored unsaved changes**; reload does not. **Discard** restores Edit’s loaded values or Create defaults. A successful save clears the draft, and a mismatched record version prevents restoring an outdated draft. Passwords, uploads and lists containing them are excluded. History encryption protects remembered data and makes it unreadable after logout; disabling it leaves plain history data. Collaborative editors store their shared draft separately on the server.

## Save from anywhere in a long form

A sticky bar keeps the submit and Cancel controls at the window’s bottom. Editing marks **Unsaved changes**, and `Cmd+S` / `Ctrl+S` submits. A running save shows progress and blocks duplicate submission. Opt out with `without_sticky_form_actions` to place actions below the form. Wizards instead submit in their last step; independently saved sections have their own control and locked forms have none. Create and Edit header actions cannot claim the reserved save shortcut.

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

## Ask before leaving unsaved changes

Enable `Panel::unsaved_changes_alerts()` to confirm departure. In-app navigation asks “Leave this page? Your changes aren’t saved.” Closing or reloading uses the browser’s own confirmation. Remembering drafts does not require this option.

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

## Save while offline

An offline banner announces that saving must wait for a connection. A failed form save keeps the input and offers Retry; reconnecting retries once. The retry still runs version checks. Failed page visits offer a retry toast, while other writes report failure without automatic repetition because another attempt could repeat an operation.

## Autosave the edit page

Declare `autosave` on the resource to submit the whole Edit form after an editing pause. It uses the normal update policy, rules, hooks and version check. Create still needs an explicit submit. Autosave keeps scroll and omits success toasts; the bar reports **Saving…**, **Saved** or **Not saved**. Errors stay on fields, another edit schedules another attempt, and edits made during a save remain pending for the following save. Changed records dispatch one `RecordUpdated` event; unchanged saves dispatch none.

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

## Handle a conflict

A save includes the version loaded with the form. A mismatch refuses that write and returns current values for conflict resolution. Fields changed on both sides require a user decision. Follow [Handle concurrent edits](../resources/stale-saves.md) for token and merge choices rather than treating autosave as an unconditional overwrite.

## Test an autosave

The `autosave` helper makes an Edit submission that returns to Edit without a toast. Assert persistence and the response, then use browser coverage for history restoration, sticky controls and reconnect timing.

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

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
