---
title: Manage records in modals
description: Make a resource simple, so its list creates and edits records in a modal, with every guard of a page's form.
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

Create and edit records of a few fields without leaving the list, as Shop's team renames a category or files a new one under Audio.

Before you start: the resource exists, or you generate one with `make:halogen-resource Category --simple` ([Create a resource](create-a-resource.md)).

## Make the resource simple

`simple` turns the list into the place where records are created and edited. Shop's categories are a name, a slug and a parent:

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

**New category** opens the form in a modal over the list, and so does a click on a row, or its **Edit**. The resource has no create or edit page: `/admin/categories/create` and `/admin/categories/{key}/edit` answer `404`. The View page stays.

## Link to the modal

The modal has a URL of its own, so the browser's history, a reload and a shared link open it again:

| What opens it | URL |
|---|---|
| **New category** | `/admin/categories?create=1` |
| A row's click, or its **Edit** | `/admin/categories?edit=12` |

The list's other query values, such as its search and page, stay in the URL beside the modal's, and closing the modal drops it from the URL. Every link to the create or edit page leads to the modal instead, whether `ResourcePage::Create`, `ResourcePage::Edit(&key)`, a toast's link or a notification's ([Link to a resource's pages](linking.md)).

A visit to such a URL loads the modal's data with the list. A modal that the list opens loads it alone, so the list's own requests never wait for it, and the form's code downloads the first time a modal opens.

## Know what the modal guards

The modal is the same form that a [relation manager](relation-managers.md) creates and edits in, with every guard of a page's form:

- the fields validate as the user types, and the save validates under the form's rules and the resource's `rules`, and runs its hooks and write events;
- an edit sends the record's version, so a save that another one overtook asks which value to keep ([Handle concurrent edits](stale-saves.md));
- a [locked form](create-and-edit-pages.md#lock-a-records-form) shows its fields read-only under its reason, with nothing to save;
- a create offers **Create & create another**, which starts the form over in the same modal.

A save closes the modal, shows its toast and reloads the list's records, which keep their search, filters and page. A save that fails keeps the modal open with the fields' errors. The modal saves only from its button, never by an autosave.

Since a save stays on the list, `create_page_redirect`, `edit_page_redirect` and the panel's redirects play no part. The toasts from `created_notification` and `saved_notification` still show.

## Open the modal as a slide-over

The row's `EditAction` gives its modal the options every action modal takes. A longer form reads better in a slide-over:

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

[Ask for input in a modal](../actions/modals.md) lists the modal's options.

## Leave out "Create & create another"

A record the team never files in a batch needs only **Create**. In the resource's `table`:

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

`EditAction::using(..)` saves the record through a write of your own, for this modal alone, while the policy, the version check, validation, the hooks and the write events still run. [Replace a write](replacing-writes.md) covers it.

## Choose between a simple resource and pages

A simple resource suits a record whose form fits a modal and whose team edits many records in a row: categories, tags, shipping zones. Give a record pages of its own when its form needs sections, tabs or a wizard, when it has [relation managers](relation-managers.md), or when the team stays on it a while, as Shop's orders and products have.

## See also

- Reference: [`#[halogen::resource]`](resource-attribute.md)
- How-to: [Show records as a tree](trees.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
- Tutorial: [Add categories, customers and orders](../tutorial/relations.md)
