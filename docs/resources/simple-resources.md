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

Keep the list visible while users create or edit short records in a modal.

Before you start: [Create a resource](create-a-resource.md), or generate one with `make:halogen-resource Category --simple`.

## Make the resource simple

Add `simple` to a resource with a form that fits a modal. This category resource lists names and slugs and lets users choose a parent in its form:

```rust,standalone_crate {title="src/admin/resources/categories.rs" preview="A Categories list showing Headphones and its headphones slug, with a New category button."}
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
            TextColumn::new(Category::slug),
        ))
    }
}
# fn main() {}
```

**New category**, **Edit** and a row click open the form above the list. The resource still has a View page. Standalone create and edit URLs return `404`.

## Link to the modal

Use these query values to open a form directly:

| Form | URL |
|---|---|
| Create | `/admin/categories?create=1` |
| Edit | `/admin/categories?edit=12` |

Search, filters and pagination can remain in the same URL. Closing the modal removes its query value; visiting or reloading a link opens it. Typed `ResourcePage::Create` and `ResourcePage::Edit` links also produce these URLs, including links from notifications and toasts. [Link to a resource’s pages](linking.md) covers typed links.

A direct visit loads the list and modal data together. Opening from the list fetches only the modal data. The renderer loads form code when a modal first needs it.

## Know what the modal guards

Modal forms use the [relation manager](relation-managers.md) form path. They validate as users type, then apply resource rules, hooks and events when saving. An edit carries a version for [concurrent edit checks](stale-saves.md). A [locked form](create-and-edit-pages.md#lock-a-records-form) shows its reason and makes fields read-only.

After a successful save, the modal closes, the resource’s notification appears and list records reload. Search, filters and pagination remain selected. Validation errors keep the modal open. **Create & create another** clears the form for another record.

Users save through the modal’s button; modal forms do not autosave. Resource and panel save redirects do not apply because the list remains the destination.

## Open the modal as a slide-over

Configure `EditAction` in `record_actions` to place its form in a side panel:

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

[Ask for input in a modal](../actions/modals.md) covers width and presentation options.

## Leave out "Create & create another"

Call `without_create_another` in the resource’s `table` when each creation should close the modal:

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

Supply `EditAction::save_with` to replace the action’s write. Validation, authorization, hooks, events and version checks still run. [Replace a write](replacing-writes.md) documents the replacement function.

## Choose between a simple resource and pages

Use modals for short forms users edit repeatedly. Give substantial forms and [relation managers](relation-managers.md) their own pages, as Shop does for products and orders.

## See also

- Reference: [`#[halogen::resource]`](resource-attribute.md)
- How-to: [Show records as a tree](trees.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
- Tutorial: [Add categories, customers and orders](../tutorial/relations.md)
