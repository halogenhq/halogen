---
title: Relationship selects
description: Pick a related record, several records of a many-to-many relation, or a record in a tree, among those the related resource lets the user see.
type: reference
related:
  - forms/select
  - forms/checkbox-list
  - resources/scoping
  - resources/trees
  - testing/forms
prerequisites:
  - forms
  - core-concepts/authorization
filament: Select
roadmap: [P28]
preview: An order's form with a Customer select on Ethan Carter, the customer the order belongs to.
---

Relationship selects choose scoped records for foreign keys, many-to-many relations or parent links in a tree.

![An order's form with the customer select open, searching "ada" and showing two customers with their email under each name](/previews/forms/relationship-select.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20).unique(),
            Select::relationship(Order::customer_id, Customer::name)
                .label("Customer")
                .required(),
            TextInput::new(Order::total).prefix("$").required().min_value(0.0),
            TextInput::new(Order::shipping_country).required().max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

`Order::customer_id` receives the key; `Customer::name` labels and searches the options. The panel's customer resource supplies its scoped query and requires `view_any`. A key outside the offered records fails with an `exists` field error and prevents the write.

**Binds to:** a foreign-key column matching the related key type, optionally nullable. `Select::belongs_to_many` binds to the relation itself.

**Compiles only on:** compatible key types.

<details>
<summary>A relationship select bound to text instead of a customer key</summary>

```text
error[E0271]: type mismatch resolving `<Customer as HasKey>::Key == String`
 --> src/admin/resources/orders.rs:6:9
  |
6 |         Select::relationship(Order::number, Customer::name),
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `String`, found `i64`
```

</details>

The boot check requires a matching `#[belongs_to]` relation for model foreign-key fields and a resource for the related model in the panel.

## Options

| Method | Takes | Does |
|---|---|---|
| [`Select::relationship`](#selectrelationship) | a foreign key column, a title column | Picks one related record |
| [`Select::belongs_to_many`](#selectbelongs_to_many) | a relation, a title column | Picks several records of a many-to-many relation |
| [`Select::tree`](#selecttree) | a foreign key, a title and a parent column | Picks a record in a tree |
| [`preload`](#preload) | | Loads the first options as the select shows |
| [`modify_query`](#modify_query) | `Fn(Query, &User) -> Query` | Narrows the records offered |
| [`searchable_columns`](#searchable_columns) | columns of the related model | Searches other columns than the title |
| [`option_label`](#option_label) | `Fn(&Customer) -> String` | Labels each option from its record |
| [`option_description`](#option_description) | `Fn(&Customer) -> Option<String>` | A line under each option's label |
| [`option_image`](#option_image) | `Fn(&Category) -> Option<String>` | An image before each option's label |
| [`options_limit`](#options_limit) | `u64` | How many records one load brings |
| [`ignore_record`](#ignore_record) | | Leaves out the record being edited |
| [`expanded`](#expanded) | | Opens every branch of a tree |
| [`create_option_form`](#create_option_form) | | Creates a related record in a modal |
| [`create_option_form_with`](#create_option_form_with) | `Fn(Form<Customer>) -> Form<Customer>` | Creates it through a form of your own |
| [`edit_option_form`](#edit_option_form) | | Edits the chosen record in a modal |
| [`table_select`](#table_select) | a resource type | Picks the record from the related resource's table |

Relationship selects search on the server automatically. They share `Select`'s [search delay](select.md#search_debounce), [messages](select.md#messages), [appearance](select.md#look) and [field options](field-basics.md). Multiple relationships also accept item-count and [processing limits](select.md#max_items_for_processing).

## Select::relationship

Selects one related record, or none when the key column is nullable:

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name).label("Customer")
#     ,))
# }
# fn main() {}
```

Opening loads 50 records ordered by title. Typing searches the server, so the full dataset does not reach the browser. The list reports remaining results, for example "Showing 50 of 1,002, type to search". Scrolling loads another page and announces the additions. View and other read-only displays use the selected record's title.

An [action input](../actions/modals.md) can use the resource form's relationship choices. Its source form must declare a select with the same column and title; otherwise boot fails.

[`Select::relationship` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.relationship)

## Select::belongs_to_many

Selects related records through a `#[belongs_to_many]` relation. Its field name is the relation name:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Derive, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy, Tag};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug)
                .derive_from(Product::name, Derive::Slug)
                .required()
                .unique(),
            TextInput::new(Product::sku).label("SKU").required().max_length(32).unique(),
            TextInput::new(Product::price).prefix("$").required().min_value(0.0),
            Select::tree(Product::category_id, Category::name, Category::parent_id)
                .label("Category")
                .required(),
            Select::belongs_to_many(Product::tags, Tag::name)
                .preload()
                .max_items(10),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

Edit starts with the existing related keys. Saving synchronizes the exact selection inside the parent write transaction; failure rolls back the entire write. Added keys must exist within the offered scope, checked together in one `in (..)` query. Repeated keys count once. More than 500 submitted keys fail with `422` unless the processing cap is changed.

Use [`CheckboxList::belongs_to_many`](checkbox-list.md#checkboxlistbelongs_to_many) to display the records as checkboxes.

[`Select::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.belongs_to_many)

## Select::tree

Selects from records linked by a parent key. Supply the destination foreign key, title column and related model's parent column:

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Category, Product};
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
Select::tree(Product::category_id, Category::name, Category::parent_id)
    .label("Category")
    .required()
#     ,))
# }
# fn main() {}
```

The tree loads up to 1,000 scoped categories, ordered by title under each parent. Ancestors of the selected record start expanded. A nullable key offers clearing; an incompatible parent-key type fails compilation.

Trees support `modify_query`, `ignore_record` and `expanded`. [Show records as a tree](../resources/trees.md) covers a resource's tree list.

[`Select::tree` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.tree)

## Narrowing and labelling the options

### `preload`

Loads the initial options when the control appears instead of waiting for it to open.

[`preload` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.preload)

### `modify_query`

Further restricts the related resource's scoped query. The closure receives that query and the panel user:

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order, User};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The phone line serves Canada, so its orders go to Canadian customers.
Select::relationship(Order::customer_id, Customer::name)
    .modify_query(|query, _user: &User| query.filter(Customer::country.eq("Canada")))
#     ,))
# }
# fn main() {}
```

Its restrictions also apply to submitted choices. Title ordering follows any order declared by the closure.

[`modify_query` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.modify_query)

### `searchable_columns`

Replaces title-only search with the supplied related columns. Repeated calls add columns of other types.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name)
    .searchable_columns([Customer::name, Customer::email])
#     ,))
# }
# fn main() {}
```

[`searchable_columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searchable_columns)

### `option_label`

Builds each option label from its record rather than the title column alone.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name)
    .option_label(|customer: &Customer| format!("{} ({})", customer.name, customer.email))
#     ,))
# }
# fn main() {}
```

[`option_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label)

### `option_description`

Builds supporting text beneath each label from its record.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name)
    .option_description(|customer: &Customer| Some(customer.email.clone()))
#     ,))
# }
# fn main() {}
```

[`option_description` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_description)

### `option_image`

Adds an image URL returned by the closure before the label.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Category, Product};
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
Select::relationship(Product::category_id, Category::name)
    .option_image(|category: &Category| {
        category.image.as_ref().map(|path| format!("/storage/{path}"))
    })
#     ,))
# }
# fn main() {}
```

[`option_image` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_image)

### `options_limit`

Sets the number of records per load or search, which defaults to 50. Static selects do not use this limit.

[`options_limit` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_limit)

### `ignore_record`

Excludes the edited record in self-relations. Trees also exclude descendants. On save, ancestor checks lock the chosen parent's chain and reject a cycle with `422`; tree-resource updates run in a transaction.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::Category;
# fn form(form: Form<Category>) -> Form<Category> {
#     form.components((
Select::tree(Category::parent_id, Category::name, Category::parent_id)
    .label("Parent")
    .ignore_record()
#     ,))
# }
# fn main() {}
```

[`ignore_record` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.ignore_record)

### `expanded`

Opens every tree branch initially.

[`expanded` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TreeSelect.html#method.expanded)

## Creating and editing the related record

Option forms open related-resource forms without navigating away. Below the window's 40 rem `sm` breakpoint, they use a bottom sheet.

### `create_option_form`

Adds a create button. A successful save selects the result, or appends it to a multiple selection:

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Product, Tag};
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
Select::belongs_to_many(Product::tags, Tag::name).create_option_form()
#     ,))
# }
# fn main() {}
```

The related resource supplies the projected form and its complete write pipeline, including policy, rules, uniqueness checks, hooks and [write events](../core-concepts/writes.md). The button requires both `view_any` and `create`. Shop staff cannot create tags; a direct request returns `403` too.

[`create_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.create_option_form)

### `create_option_form_with`

Supplies a smaller related-model form while retaining the related resource's authorization and write pipeline:

```rust,ignore
Select::relationship(Order::customer_id, Customer::name).create_option_form_with(
    |form: Form<Customer>| {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    },
)
```

[`create_option_form_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.create_option_form_with)

### `edit_option_form`

Adds an edit button for the selected record and refreshes its label after saving:

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name)
    .create_option_form()
    .edit_option_form()
#     ,))
# }
# fn main() {}
```

The related policy must permit `view_any`; loading and saving also require `update` within the related query scope. Hidden fields remain omitted. Relationship labels, file previews and upload targets belong to the related resource and record.

The routes are `GET` and `POST {panel}/{resource}/fields/{field}/option-form`, plus `GET` and `PATCH {panel}/{resource}/fields/{field}/option-form/{key}`. Validation uses a separate error bag. Success flashes the saved `option`.

[`edit_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.edit_option_form)

## Picking from a table

### `table_select`

Opens the related resource's table with search, filters and sort. Row selection uses the same policy and query restrictions as the select:

```rust,ignore
Select::relationship(Order::customer_id, Customer::name)
    .table_select::<CustomerResource>()
```

A table helps distinguish records sharing a name through other visible columns.

[`table_select` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.table_select)

## Testing

Fetch choices with `options` and submit an option form with `create_option`. [Test forms](../testing/forms.md) covers related helpers.

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Tag, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_admins_add_tags_from_a_product(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let wireless = || {
        FormData::new()
            .set(Tag::name, "Wireless")
            .set(Tag::slug, "wireless")
    };

    app.halogen()
        .create_option::<ProductResource, Tag>("tags", wireless())
        .acting_as(&staff)
        .await
        .assert_forbidden();
    app.halogen()
        .create_option::<ProductResource, Tag>("tags", wireless())
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.assert_database_has("tags", json!({ "name": "Wireless" })).await;

    let options = app
        .halogen()
        .search("wire")
        .options::<ProductResource>("tags")
        .acting_as(&staff)
        .await
        .assert_ok()
        .json();
    assert_eq!(options[0]["label"], "Wireless");
    Ok(())
}
```

## See also

- Reference: [`Select`](select.md), for options of your own
- Reference: [`CheckboxList`](checkbox-list.md), whose `belongs_to_many` shows every record at once
- How-to: [Scope the records a user sees](../resources/scoping.md)
- Concept: [Authorization](../core-concepts/authorization.md)
- Testing: [Test forms](../testing/forms.md)
