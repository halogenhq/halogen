---
title: Relationship selects
description: Choose scoped related records through searchable lists, many-to-many selections or trees, and create or edit related records in place.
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
---

Relationship selects let the user choose related records within the related resource's scope, using a list or a tree.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's form with a Customer select on Ethan Carter, the customer the order belongs to."}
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

The form stores the chosen key in `Order::customer_id`; `Customer::name` supplies option labels and search text. Choices come from the customer resource's scoped query and require `view_any`. Submitting a key outside that scope produces an `exists` error and blocks the write.

**Binds to:** foreign-key columns compatible with the related key, including nullable keys. `Select::belongs_to_many` instead takes a relation.

**Compiles only on:** foreign keys whose types match the related model's key.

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

For model foreign-key fields, boot requires a matching `#[belongs_to]` relation and a related-model resource registered in the panel.

## Options

| Method | Takes | Does |
|---|---|---|
| [`Select::relationship`](#selectrelationship) | a foreign key column, a title column | Picks one related record |
| [`Select::belongs_to_many`](#selectbelongs_to_many) | a relation, a title column | Picks several records of a many-to-many relation |
| [`Select::tree`](#selecttree) | a foreign key, a title and a parent column | Picks a record in a tree |
| [`preload`](#preload) | | Loads the first options as the select shows |
| [`query_using`](#query_using) | `Fn(Query, &User) -> Query` | Narrows the records offered |
| [`searchable_columns`](#searchable_columns) | columns of the related model | Searches other columns than the title |
| [`option_label_using`](#option_label_using) | `Fn(&Customer) -> String` | Labels each option from its record |
| [`option_description_using`](#option_description_using) | `Fn(&Customer) -> Option<String>` | A line under each option's label |
| [`option_image_using`](#option_image_using) | `Fn(&Category) -> Option<String>` | An image before each option's label |
| [`options_limit`](#options_limit) | `u64` | How many records one load brings |
| [`ignore_record`](#ignore_record) | | Leaves out the record being edited |
| [`expanded`](#expanded) | | Opens every branch of a tree |
| [`create_option_form`](#create_option_form) | | Creates a related record in a modal |
| [`create_option_form_with`](#create_option_form_with) | `Fn(Form<Customer>) -> Form<Customer>` | Creates it through a form of your own |
| [`edit_option_form`](#edit_option_form) | | Edits the chosen record in a modal |
| [`table_select`](#table_select) | a resource type | Picks the record from the related resource's table |

Server search is automatic for relationship selects. Configure their [search delay](select.md#search_debounce), [messages](select.md#messages), [appearance](select.md#look) and [shared field options](field-basics.md) through `Select`. Multiple relationships also support item-count rules and [processing limits](select.md#max_items_for_processing).

## Select::relationship

`Select::relationship` chooses a single record. A nullable foreign key also permits an empty selection:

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

Opening the list fetches 50 records in title order. Search runs on the server, and scrolling fetches further pages with announcements. A result count such as "Showing 50 of 1,002, type to search" describes the remaining choices. Read-only displays, including View, show the chosen record's title.

An [action input](../actions/modals.md) can reuse these choices when the resource form declares a select with the same column and title. Boot rejects a missing source declaration.

[`Select::relationship` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.relationship)

## Select::belongs_to_many

`Select::belongs_to_many` uses a `#[belongs_to_many]` relation to choose several records. The relation name becomes the field name:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A form for the Aria Wireless Headphones with a Category tree select on Headphones and a Tags select holding Wireless, Noise cancelling, Bestseller and Travel."}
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

Edit loads the stored related keys. Save synchronizes the selection within the parent's transaction, so any failure rolls back the write. One `in (..)` query checks added keys against the offered scope, and duplicate keys count once. The default processing cap rejects submissions exceeding 500 keys with `422`.

For an always-visible set of checkboxes, use [`CheckboxList::belongs_to_many`](checkbox-list.md#checkboxlistbelongs_to_many).

[`Select::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.belongs_to_many)

## Select::tree

`Select::tree` presents records connected by a parent key. Pass the destination key, related title column and related parent column:

```rust,standalone_crate {preview="A required Category tree select on Headphones, for the Aria Wireless Headphones."}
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

The tree fetches at most 1,000 scoped categories and sorts siblings by title. It expands the selected record's ancestors and permits clearing nullable keys. The compiler rejects an incompatible parent-key type.

Use `query_using` to narrow the tree, `ignore_record` to exclude the edited record, or `expanded` to open branches. A resource's tree list is covered by [Show records as a tree](../resources/trees.md).

[`Select::tree` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.tree)

## Narrowing and labelling the options

### `preload`

`Select::preload` fetches the first options when the field appears, before the user opens its list.

[`preload` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.preload)

### `query_using`

`Select::query_using` narrows the query already scoped by the related resource. Its closure receives the query and panel user:

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order, User};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The phone line serves Canada, so its orders go to Canadian customers.
Select::relationship(Order::customer_id, Customer::name)
    .query_using(|query, _user: &User| query.filter(Customer::country.eq("Canada")))
#     ,))
# }
# fn main() {}
```

The same restriction governs submitted keys. If the closure adds ordering, title ordering follows it.

[`query_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.query_using)

### `searchable_columns`

`Select::searchable_columns` searches the supplied columns in place of the title alone. Call it again to add columns with other types.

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

### `option_label_using`

`Select::option_label_using` computes the displayed label from the related record.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name)
    .option_label_using(|customer: &Customer| format!("{} ({})", customer.name, customer.email))
#     ,))
# }
# fn main() {}
```

[`option_label_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_using)

### `option_description_using`

`Select::option_description_using` computes a supporting line beneath the record's label.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name)
    .option_description_using(|customer: &Customer| Some(customer.email.clone()))
#     ,))
# }
# fn main() {}
```

[`option_description_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_description_using)

### `option_image_using`

`Select::option_image_using` displays the URL returned by its closure before the option label.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Category, Product};
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
Select::relationship(Product::category_id, Category::name)
    .option_image_using(|category: &Category| {
        category.image.as_ref().map(|path| format!("/storage/{path}"))
    })
#     ,))
# }
# fn main() {}
```

[`option_image_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_image_using)

### `options_limit`

`Select::options_limit` changes the default page and search size of 50 records. It has no effect on static options.

[`options_limit` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_limit)

### `ignore_record`

`Select::ignore_record` excludes the edited record from self-relations; trees also exclude its descendants. Saving locks and checks the selected parent's ancestor chain. A cycle receives `422`, and tree-resource updates use a transaction.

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

`TreeSelect::expanded` starts with all branches open.

[`expanded` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TreeSelect.html#method.expanded)

## Creating and editing the related record

Option forms keep the parent form open while the user creates or edits a related record. They appear in a bottom sheet below the window's 40 rem `sm` breakpoint.

### `create_option_form`

`Select::create_option_form` adds a create button. Saving selects the created record, adding it to the selection for multiple relationships:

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

The related resource provides its projected form, authorization, validation, uniqueness checks, hooks and [write events](../core-concepts/writes.md). The button needs both `view_any` and `create`. Shop staff cannot create tags, and direct requests from them receive `403`.

[`create_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.create_option_form)

### `create_option_form_with`

`Select::create_option_form_with` supplies a smaller related-model form while preserving the resource's authorization and write pipeline:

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

`Select::edit_option_form` adds a button for editing the selection. Saving refreshes the option label:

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

The related policy must allow `view_any` and `update` for loading and saving within its query scope. Hidden fields stay omitted. The related resource and record supply relationship labels, upload targets and file previews.

Creation uses `GET` and `POST {panel}/{resource}/fields/{field}/option-form`. Editing uses `GET` and `PATCH {panel}/{resource}/fields/{field}/option-form/{key}`. Errors have their own validation bag; success flashes the saved `option`.

[`edit_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.edit_option_form)

## Picking from a table

### `table_select`

`Select::table_select` lets the user search, filter and sort the related resource's table before selecting a row. The select's policy and query restrictions still govern selection:

```rust,ignore
Select::relationship(Order::customer_id, Customer::name)
    .table_select::<CustomerResource>()
```

Additional table columns let users distinguish records with identical names.

[`table_select` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.table_select)

## Testing

Use `options` to fetch choices and `create_option` to submit the related form. The [form testing guide](../testing/forms.md) describes these helpers.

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
