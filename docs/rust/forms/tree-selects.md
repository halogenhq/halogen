---
title: Select parents and related records from a tree
description: Choose a category parent or a related category from a scoped hierarchy and reject parent cycles on the server.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
---

Choose a category parent or a related category from a scoped hierarchy and reject parent cycles on the server.

Before you start, register the related resource. A parent tree needs a nullable key and matching belongs-to relation, such as Category’s `parent_id` and `parent`.

## Pick the parent from a tree

Construct the picker with `Select::tree(key, title, parent)`. All three arguments are typed columns. A category parent picker uses its own model’s title and nullable parent column; `ignore_record()` excludes the edited category and descendants. Clearing the selection makes a root. Incompatible key and parent types fail compilation.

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
            TextColumn::new(Category::slug),
        ))
    }
}
# fn main() {}
```

## Pick a related record from a tree

A product can choose from the category hierarchy without itself being hierarchical. Its key is `Product::category_id`, while title and parent come from Category. Add `required()` when every product needs a category. The related resource remains responsible for which records the user can list.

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
            TextColumn::new(Product::sku).label("SKU"),
        ))
    }
}
# fn main() {}
```

## Know what the tree shows

The related resource’s query scope and listing policy constrain choices. The tree loads at most 1,000 records, sorting siblings by title. A record whose parent is unavailable is omitted together with its descendants. Branches leading to the selected node open initially; `expanded()` opens every branch. `query_with` narrows both visible options and accepted selections.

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

## Know what the server refuses

A direct submission must still pass related-record validation. On a parent change, the server walks the proposed ancestry and rejects a cycle as a field error. That walk includes ancestors outside the visible scope and holds row locks until the transaction ends. A resource with a tree form uses transactions for updates regardless of its configured transaction setting.

## Know the tree's limits

The picker is hierarchical; the resource table remains flat. A parent relationship filter selects direct children rather than every descendant. Use a searchable relationship select for more than 1,000 records and a relation manager when related records need independent table operations.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
