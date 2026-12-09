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

Let the team choose categories from an expandable hierarchy and assign each category a parent.

Before you start: declare a nullable parent key and a `#[belongs_to]` relation. Shop's `Category` has `parent_id: Option<i64>` and `parent: BelongsTo<Option<Category>>`.

## Pick the parent from a tree

Use `Select::tree(key, title, parent)`. When choosing a parent for the same model, add `ignore_record()` to exclude the edited record and its descendants:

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

The arguments are typed columns. `key` receives the selection, `title` labels the related record, and `parent` identifies that record's parent. An incompatible parent-key type fails to compile.

A nullable key offers a clear button. Clearing the category's parent makes it a root; the example's table displays **Top level** for that value.

## Pick a related record from a tree

The form can choose from another model's hierarchy. A product selects its category this way:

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

The related resource's [scope](scoping.md) and policy limit the tree to accessible records, up to 1,000. Children sort by title. A record with an unavailable parent and its descendants are omitted.

Branches leading to the selected record start expanded. Use `expanded()` to open every branch:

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

As with a [relationship select](../forms/relationship-select.md), `modify_query` further restricts both the offered records and accepted selections.

## Know what the server refuses

The server checks submitted selections independently of the picker. For a parent change, it walks the proposed parent's ancestors. Reaching the edited record produces a field error instead of creating a cycle.

That walk includes records outside the user's scope and locks the rows it reads until the transaction ends. Updates on a resource with a tree form run in a transaction regardless of its transaction setting.

## Know the tree's limits

The hierarchy belongs to the picker. The resource list remains a flat table. A [`SelectFilter::relationship`](../tables/select-filter.md) on the parent selects direct children, rather than every descendant.

For more than 1,000 records, use a searchable relationship select.

## See also

- Reference: [Relationship selects](../forms/relationship-select.md)
- Reference: [Relationship and aggregate columns](../tables/relationship-columns.md)
- How-to: [Manage records in modals](simple-resources.md)
- Tutorial: [Add categories, customers and orders](../tutorial/relations.md)
