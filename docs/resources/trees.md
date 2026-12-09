---
title: Show records as a tree
description: Select parents and related records from a hierarchy, with scoped options and server checks against cycles.
type: how-to
related:
  - forms/relationship-select
  - resources/simple-resources
  - tables/relationship-columns
  - tables/select-filter
prerequisites:
  - resources
---

Let users assign category parents and select related categories from an expandable hierarchy.

Before you start: declare a nullable parent key and a `#[belongs_to]` relation. Shop’s `Category` uses `parent_id: Option<i64>` and `parent: BelongsTo<Option<Category>>`.

## Pick the parent from a tree

Construct the picker with `Select::tree(key, title, parent)`. A picker for the same model needs `ignore_record()` to exclude the edited record and its descendants:

```rust,standalone_crate {title="src/admin/resources/categories.rs" preview="A Categories list showing Headphones and the slug headphones."}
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
            TextColumn::new(Category::slug),
        ))
    }
}
# fn main() {}
```

The typed `key` column receives the selection. The related record’s `title` column supplies its label, and `parent` identifies its parent. Incompatible parent-key types fail to compile.

A nullable key lets users clear the selection. Clearing a category’s parent makes it a root. The list displays names and slugs.

## Pick a related record from a tree

Use another model’s hierarchy when choosing a relation. This product form chooses its category from the category tree:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Products list showing Aria Wireless Headphones with AUD-1001 and Pulse Sport Earbuds with AUD-1002."}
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
            TextColumn::new(Product::sku).label("SKU"),
        ))
    }
}
# fn main() {}
```

## Know what the tree shows

The related resource’s [scope](scoping.md) and policy restrict the available records. The picker loads up to 1,000 records and sorts children by title. A record whose parent is unavailable is omitted along with its descendants.

The branches leading to the selection start expanded. Call `expanded()` to open every branch:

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

The [relationship select](../forms/relationship-select.md) option `modify_query` restricts both the available records and the selections the server accepts.

## Know what the server refuses

The server validates a submitted selection independently of the picker. On a parent change, it follows the proposed parent’s ancestors. If it reaches the edited record, it returns a field error and rejects the cycle.

This walk includes records outside the user’s scope. Rows read during the walk stay locked until the transaction ends. A resource with a tree form uses a transaction for updates regardless of its transaction setting.

## Know the tree's limits

Only the picker displays a hierarchy; the resource list is a flat table. A parent [`SelectFilter::relationship`](../tables/select-filter.md) selects direct children, without including every descendant.

Use a searchable relationship select for a set larger than 1,000 records.

## See also

- Reference: [Relationship selects](../forms/relationship-select.md)
- Reference: [Relationship and aggregate columns](../tables/relationship-columns.md)
- How-to: [Manage records in modals](simple-resources.md)
- Tutorial: [Add categories, customers and orders](../tutorial/relations.md)
