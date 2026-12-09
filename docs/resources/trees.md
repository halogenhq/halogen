---
title: Show records as a tree
description: Pick a record's parent, or a related record, from an expandable tree of records that nest, with loops refused on the server.
type: how-to
related:
  - forms/relationship-select
  - resources/simple-resources
  - tables/relationship-columns
  - tables/select-filter
prerequisites:
  - resources
---

Let the team file records that nest under each other, as Shop's categories do: Audio, with Headphones and Speakers under it.

Before you start: the model has a nullable column that holds its parent's key, and a `#[belongs_to]` relation through it. Shop's `Category` has `parent_id: Option<i64>` and `parent: BelongsTo<Option<Category>>`.

## Pick the parent from a tree

`Select::tree(key, title, parent)` shows the records as a tree that the user expands. On a tree over the form's own model, `ignore_record()` leaves out the record being edited and everything under it, so no category can sit under itself:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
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
        ))
    }
}
# fn main() {}
```

The three columns are typed:

- `key` is the column the field writes, here the category's own `parent_id`;
- `title` is the related model's column that labels each record;
- `parent` is the related model's column that holds the key of the record above each one, which must hold a key of that model, or the field fails to compile.

A nullable `key` gets a clear button, which files the category at the top level. The list names each category's parent, and "Top level" for one without.

## Pick a related record from a tree

A tree works over another model too. A product belongs to one category, picked from the whole tree:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            Select::tree(Product::category_id, Category::name, Category::parent_id)
                .label("Category")
                .required(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            TextColumn::relationship(Product::category, Category::name).label("Category"),
        ))
    }
}
# fn main() {}
```

## Know what the tree shows

The tree loads every record the related model's resource lets the user see, up to 1,000, ordered by title under each parent. A record whose parent the tree leaves out is left out with everything under it. Only the branches that lead to the chosen record start expanded, and `expanded()` opens them all:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Form, Select};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Category, Product, ProductPolicy};
# #[halogen::resource(model = Product, policy = ProductPolicy)]
# impl ProductResource {
#     fn form(form: Form<Product>) -> Form<Product> {
#         form.components((
Select::tree(Product::category_id, Category::name, Category::parent_id)
    .label("Category")
    .expanded()
    .required(),
#         ))
#     }
#     fn table(table: Table<Product>) -> Table<Product> {
#         table.columns((TextColumn::new(Product::name),))
#     }
# }
# fn main() {}
```

`modify_query(|query, user| ..)` narrows the records the tree offers, and that a write may choose, as on a [relationship select](../forms/relationship-select.md). Since the tree comes from the related resource, its [scope](scoping.md) and policy decide what each user sees in it.

## Know what the server refuses

The browser leaves the ignored records out, and the server refuses a write that chooses one however the save was sent. The save walks up from the chosen parent through each record's parent. A walk that reaches the edited record is an error on the field, because the save would put the record beneath itself.

The walk reads each record regardless of the user's scope, so a parent outside the scope can't hide a loop. It locks every row it reads until the save's transaction ends, which is why a resource whose form holds a tree runs every update in a transaction, whatever its settings. Two people who move two categories under each other at the same moment can't close a loop: the save whose walk reaches a row the other holds waits for the other's transaction, then reads its move and finds the loop.

## Know the tree's limits

The tree is a field: the list shows the records flat, one row each, with their parent in a column. A [`SelectFilter::relationship`](../tables/select-filter.md) on the parent narrows the list to one category's direct children, not to the whole branch under it. The tree holds at most 1,000 records; a model with more records than that suits a searchable [relationship select](../forms/relationship-select.md) better.

## See also

- Reference: [Relationship selects](../forms/relationship-select.md)
- Reference: [Relationship and aggregate columns](../tables/relationship-columns.md)
- How-to: [Manage records in modals](simple-resources.md)
- Tutorial: [Add categories, customers and orders](../tutorial/relations.md)
