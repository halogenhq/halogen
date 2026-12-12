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

Keep the list visible while users create and edit short records in modals.

Start with a [resource](index.md), or generate one with `make:halogen-resource Category --simple`. Use full record pages when the form and the work around a record need more space.

## Declare modal editing

Add `simple` to the resource declaration:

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

**New category**, **Edit** and row clicks open the modal. The View page remains available, while the Create and Edit paths return `404`.

## Link directly to a form

| Destination | URL |
|---|---|
| Create | `/admin/categories?create=1` |
| Edit | `/admin/categories?edit=12` |

Search, filters and pagination may remain in the URL. Closing the form removes its modal query value. Typed `ResourcePage` links select these URLs automatically.

A direct visit loads the list and the modal's data together. Opening a form from the list requests only the modal's data and loads the form's code when needed.

## Retain the resource checks

Modals use the manager form path with the resource's rules, typed values, hooks and events. Edit carries a version for conflicts. A `form_locked` reason makes the fields read-only.

A successful save closes the modal, flashes the configured message and reloads the rows without losing the table's state. Invalid input keeps the modal open. Modals save through their buttons and don't autosave. Page redirect preferences don't apply, because the list remains the destination.

## Keep record actions in the rows

The create and edit modals have no header, so a simple resource has no page header for them. Declaring `create_header_actions` or `edit_header_actions` on a simple resource is a compile error that names the function and suggests removing it, or removing `simple` to give the records their own pages. The edit page's default View and Delete actions aren't offered either.

Put a record's actions in `record_actions`, which the rows show, and the list's own actions in `index_header_actions`. The View page keeps its header, which `view_header_actions` declares.

## Use a slide-over

Configure the edit action's presentation:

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

The [modal guide](../actions/modals.md) covers width and presentation. The same policy and write path protect either presentation.

## Control repeated creation

Remove **Create & create another** from the resource table when each successful creation should close the form:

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

Otherwise the control clears the form for another entry. `EditAction::save_with` can replace a modal write while keeping validation, hooks and version checks; [replacement writes](replacing-writes.md) describes its signature.

Test both modal query links and denied submissions. A hidden trigger doesn't prevent a user from constructing a URL.

## See also

- Reference: [Resource definition](definition.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
