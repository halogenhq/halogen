---
title: Manage records in modals
description: Create and edit short records in list modals, with validation, policy checks and conflict handling.
type: how-to
related:
  - resources/create-a-resource
  - actions/modals
  - resources/stale-saves
  - testing/resources
prerequisites:
  - resources
filament: Simple resource
---

Create and edit short records in a modal while keeping the team's place in the list.

Before you start: [Create a resource](create-a-resource.md), or generate one with `make:halogen-resource Category --simple`.

## Make the resource simple

Set `simple` on a resource whose form fits a modal. Shop uses it for categories:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Derive, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
    navigation_icon = Icon::FolderTree,
    navigation_group = Department::Catalog,
    navigation_sort = 2,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .required()
                .max_length(255)
                .unique(),
            Select::tree(Category::parent_id, Category::name, Category::parent_id)
                .label("Parent")
                .ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::relationship(Category::parent, Category::name)
                .label("Parent")
                .placeholder("Top level"),
            TextColumn::count(Category::products).label("Products").sortable(),
        ))
    }
}
# fn main() {}
```

**New category**, a row click and **Edit** open the form over the list. The View page remains available. Standalone create and edit URLs answer `404`.

## Link to the modal

| Form | URL |
|---|---|
| Create | `/admin/categories?create=1` |
| Edit | `/admin/categories?edit=12` |

These query values coexist with search, filters and pagination. Closing the modal removes its query value; reloads and shared links reopen it. Typed `ResourcePage::Create` and `ResourcePage::Edit` links use these URLs too, including links in notifications and toasts. See [Link to a resource's pages](linking.md).

A direct visit loads modal data with the list. Opening a modal from the list requests that data alone. The renderer loads the form code when it first needs a modal.

## Know what the modal guards

The modal shares the [relation manager](relation-managers.md) form path. It validates fields as the user types and runs resource rules, hooks and events on save. Edits include a version for [concurrent edit checks](stale-saves.md). A [locked form](create-and-edit-pages.md#lock-a-records-form) displays its reason and read-only fields.

A successful save closes the modal, shows the resource's notification and reloads list records without clearing search, filters or pagination. A validation failure leaves the modal open with field errors. **Create & create another** resets it for another record.

Modal forms save from their button and don't autosave. Resource and panel save redirects don't apply because the user stays on the list.

## Open the modal as a slide-over

Configure the row's `EditAction` to open a slide-over:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Category, CategoryPolicy};
use halogen::Width;
use halogen::action::{Actions, DeleteAction, EditAction};

# #[halogen::resource(model = Category, policy = CategoryPolicy, simple)]
# impl CategoryResource {
#     fn form(form: Form<Category>) -> Form<Category> {
#         form.components((TextInput::new(Category::name).required(),))
#     }
#     fn table(table: Table<Category>) -> Table<Category> {
#         table.columns((TextColumn::new(Category::name),))
#     }
fn record_actions(actions: Actions<Self>) -> Actions<Self> {
    actions
        .add_with::<EditAction>(|edit| edit.slide_over().modal_width(Width::Large))
        .add::<DeleteAction>()
}
# }
# fn main() {}
```

[Ask for input in a modal](../actions/modals.md) describes width and other modal options.

## Leave out "Create & create another"

In the resource's `table`, configure the create action for a single record at a time:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Category, CategoryPolicy};
# #[halogen::resource(model = Category, policy = CategoryPolicy, simple)]
# impl CategoryResource {
#     fn form(form: Form<Category>) -> Form<Category> {
#         form.components((TextInput::new(Category::name).required(),))
#     }
fn table(table: Table<Category>) -> Table<Category> {
    table
        .columns((TextColumn::new(Category::name).searchable(),))
        .without_create_another()
}
# }
# fn main() {}
```

## Replace the modal's save

`EditAction::using` replaces this action's write while retaining validation, authorization, hooks, events and version checks. [Replace a write](replacing-writes.md) covers the function's signature.

## Choose between a simple resource and pages

Use modals for short forms that the team edits repeatedly. Use full pages for records with substantial forms or [relation managers](relation-managers.md), such as orders and products.

## See also

- Reference: [`#[halogen::resource]`](resource-attribute.md)
- How-to: [Show records as a tree](trees.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
- Tutorial: [Add categories, customers and orders](../tutorial/relations.md)
