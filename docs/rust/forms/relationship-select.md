---
title: Relationship selects
description: A relationship select chooses related records among those that the related resource's policy and scope let the user reach.
type: reference
related:
  - forms/select
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Select
roadmap: [P28]
---

A relationship select chooses related records by their title, among those that the related resource's policy and query scope let the user reach.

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

The select searches the customers on the server as the user types, and loads 50 at a time in the order of their name. Its options are the records of the panel's `CustomerResource` that its policy and its `query` scope give the user, and the save refuses a key outside them with a field error.

**Binds to:** a foreign key column whose type is the related model's key, through `Select::relationship` and `Select::tree`, or a `#[belongs_to_many]` relation, through `Select::belongs_to_many`.

**Compiles only on:** a foreign key of the related model's key type, and a title column of the related model. A foreign key of another type fails to compile:

<details>
<summary>Compiler rejection</summary>

```text
error[E0271]: type mismatch resolving `<Customer as HasKey>::Key == String`
 --> src/admin/resources/orders.rs:6:9
  |
6 |         Select::relationship(Order::number, Customer::name),
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `String`, found `i64`
```

</details>

The panel fails to boot when the model has no relation to the related model, or when no resource of the panel lists it. A user whom the related resource's policy doesn't let list its records gets no options, and the field's options answer `403`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Single related record](#selectrelationship) | `Select::relationship` | a foreign key, a title column | Chooses one related record. |
| [Many-to-many records](#selectbelongs_to_many) | `Select::belongs_to_many` | a relation, a title column | Chooses related records and syncs the join table in the save. |
| [Hierarchical choices](#selecttree) | `Select::tree` | a foreign key, a title column, a parent column | Chooses one related record from a tree. |
| [Initial option load](#preload) | `preload` | | Loads the first options as the select shows. |
| [Restricted record query](#query_with) | `query_with` | `Fn(Query, &User) -> Query` | Narrows the options, and what the save takes. |
| [Search columns](#searchable_columns) | `searchable_columns` | columns of the related model | Searches these columns in place of the title. |
| [Selected labels](#option_label_with) | `option_label_with` | `Fn(&Customer) -> impl Into<String>` | Labels each option from its record. |
| [Related-record descriptions](#option_description_with) | `option_description_with` | `Fn(&Customer) -> Option<String>` | Adds a line under each option's label. |
| [Related-record images](#option_image_with) | `option_image_with` | `Fn(&Category) -> Option<String>` | Shows an image before each option's label. |
| [Records per load](#options_limit) | `options_limit` | `u64` | Loads this many options at a time. |
| [Excluded current record](#ignore_record) | `ignore_record` | | Leaves the edited record out of its own options. |
| [Expanded branches](#expanded) | `expanded` | | Opens every branch of a tree. |
| [Creating related records](#create_option_form) | `create_option_form` | | Creates a related record in a modal of its resource's form. |
| [Custom related-record form](#create_option_form_with) | `create_option_form_with` | `FnOnce(Form<Customer>) -> Form<Customer>` | Creates a related record in a modal of this form. |
| [Editing the selection](#edit_option_form) | `edit_option_form` | | Edits the chosen record in a modal of its resource's form. |
| [Selection from a table](#table_select) | `table_select` | a resource type | Picks the record from the resource's table in a dialog. |

[Field basics](field-basics.md) describes the options that every field shares, and [Select](select.md) the select's own, such as `multiple` and `max_items`. [Validation rules](validation-rules.md) lists the rules a select takes beside its options.

## Single related record [#selectrelationship]

`Select::relationship` chooses one related record for a foreign key, labelled by the related model's title column. The related resource's policy and scope decide both the options and the keys that the save takes:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

[`Select::relationship` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.relationship)

## Many-to-many records [#selectbelongs_to_many]

`Select::belongs_to_many` chooses the related records of a `#[belongs_to_many]` relation, and the save syncs the relation's join table in its transaction, so the record relates to exactly the chosen records. A key chosen twice counts once:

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

[`Select::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.belongs_to_many)

## Hierarchical choices [#selecttree]

`Select::tree` shows the related records as a tree by their parent column, whose value must hold a key of the same model. It loads at most 1,000 records of the related resource's scope, and leaves out a record whose ancestor the user can't reach:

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

[`Select::tree` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.tree)

## Narrowing and labelling the options

The options come from the server, which narrows the related resource's scope first and then labels each record. A label, a description or an image changes what an option shows; only the query decides which keys the save takes.

### Initial option load [#preload]

`preload` loads the first options as the select shows, so they are there the moment it opens, rather than on its first opening.

[`preload` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.preload)

### Restricted record query [#query_with]

`query_with` narrows the related resource's scope further, with the panel's user at hand. The save checks the chosen key against the same query, so a key outside it is a field error:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order, User};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The phone line serves Canada, so its orders go to Canadian customers.
Select::relationship(Order::customer_id, Customer::name)
    .query_with(|query, _user: &User| query.filter(Customer::country.eq("Canada")))
#     ,))
# }
# fn main() {}
```

[`query_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.query_with)

### Search columns [#searchable_columns]

`searchable_columns` searches the related model's columns that it names, in place of the title column alone, so a customer turns up by their email too:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

### Selected labels [#option_label_with]

`option_label_with` labels each option, and the chosen one, from its record, in place of its title:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name)
    .option_label_with(|customer: &Customer| format!("{} ({})", customer.name, customer.email))
#     ,))
# }
# fn main() {}
```

The search still runs over the title column, or the search columns. A select whose options `search_results_with` finds, rather than a relation, labels its chosen values with an async `option_label_with` of its own, which [Select](select.md#search_results_with) describes.

[`option_label_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_with)

### Related-record descriptions [#option_description_with]

`option_description_with` adds a line under each option's label, from its record, or none for `None`:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name)
    .option_description_with(|customer: &Customer| Some(customer.email.clone()))
#     ,))
# }
# fn main() {}
```

[`option_description_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_description_with)

### Related-record images [#option_image_with]

`option_image_with` shows the image at the URL it gives each record before the option's label, or none for `None`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Category, Product};
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
Select::relationship(Product::category_id, Category::name)
    .option_image_with(|category: &Category| {
        category.image.as_ref().map(|path| format!("/storage/{path}"))
    })
#     ,))
# }
# fn main() {}
```

[`option_image_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_image_with)

### Records per load [#options_limit]

`options_limit` sets how many options one request loads, 50 unless it says otherwise. The options come in the order of their title, then their key. When more records match than one load holds, the list ends with "Showing 50 of 312, type to search", and scrolling or moving the highlight to the last option loads the next page. A tree takes no limit: it loads at most 1,000 records, all at once.

[`options_limit` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_limit)

### Excluded current record [#ignore_record]

`ignore_record` leaves the edited record out of the options of a select over its own model, so a category can't be its own parent. A tree leaves out the record's descendants too, and the save checks the chosen parent's ancestors, so no change makes a cycle:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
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

### Expanded branches [#expanded]

`expanded` opens every branch of a tree as it shows. Without it, only the branches that lead to the chosen record open.

[`expanded` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TreeSelect.html#method.expanded)

## Creating and editing the related record

The option modals belong to the related resource: its policy decides who may open them, and its write path saves the record, with its rules, hooks and write events. A user whom the policy refuses sees no button, and a request sent anyway is a `403`.

### Creating related records [#create_option_form]

`create_option_form` adds a button that opens the related resource's create form in a modal, for a user whom its policy lets `create`. The save chooses the created record in the select:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

[`create_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.create_option_form)

### Custom related-record form [#create_option_form_with]

`create_option_form_with` opens the form that its closure builds in place of the resource's own, such as a shorter form for an order taken on the phone. The related resource still saves the record through its write path, under its policy:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, Select, TextInput};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// A caller gives a name, an email and a country, and the phone comes later.
Select::relationship(Order::customer_id, Customer::name).create_option_form_with(
    |form: Form<Customer>| {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    },
)
#     ,))
# }
# fn main() {}
```

The panel fails to boot when the form has a field that the resource's own form hasn't, or leaves out a column that a create needs.

[`create_option_form_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.create_option_form_with)

### Editing the selection [#edit_option_form]

`edit_option_form` adds a button that opens the chosen record in the related resource's edit form, for a user whom its policy lets `update` that record. The modal leaves out the fields that the user may not see, and the select takes the record's label from the save:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

[`edit_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.edit_option_form)

## Picking from a table

A table picks a record by more than its title: the user sees its columns, and narrows the records with the table's search, filters and sort.

### Selection from a table [#table_select]

`table_select::<R>()` opens the table of the resource `R` in a dialog, over the records that its policy and scope give the user, and chooses the record that the user picks:

```rust,ignore {title="src/admin/resources/orders.rs"}
Select::relationship(Order::customer_id, Customer::name)
    .table_select::<CustomerResource>()
```

[`table_select` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.table_select)

## Testing

Test the options that each user gets and the records they may create from the select. `create_option` posts the option form's input under the select's field, and `options` fetches the options as the select loads them, filtered by `search`. [Test forms](../testing/forms.md) covers typed input and the field-error assertions.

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

- Reference: [Select](select.md)
- How-to: [Validate input](validation.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test forms](../testing/forms.md)
