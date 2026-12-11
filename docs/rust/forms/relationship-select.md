---
title: Relationship selects
description: Relationship selects choose related records through the related resource’s policy and scoped query.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Select
roadmap: [P28]
---

Relationship selects choose related records through the related resource’s policy and scoped query.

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

**Binds to:** foreign keys compatible with the related model’s key, or a typed many-to-many relation.

**Compiles only on:** compatible key and title columns. Boot requires a matching model relation and a related resource registered on the panel. Missing listing access denies the source; an out-of-scope submitted key fails validation. Lists load 50 records in title order by default.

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

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Single related record](#selectrelationship) | `Select::relationship` | a foreign key column, a title column | Choose a related key through its title column. |
| [Many-to-many records](#selectbelongs_to_many) | `Select::belongs_to_many` | a relation, a title column | Select related keys through a typed relation and synchronize them in the parent’s save transaction. |
| [Hierarchical choices](#selecttree) | `Select::tree` | a foreign key, a title and a parent column | Choose a related key from its title and parent columns. |
| [Initial option load](#preload) | `preload` | — | Load the first relationship choices when the select appears, rather than waiting until it opens. |
| [Restricted record query](#query_with) | `query_with` | `Fn(Query, &User) -> Query` | Narrow the related resource’s already-scoped query with `Fn(Query, &User) -> Query`. |
| [Search columns](#searchable_columns) | `searchable_columns` | columns of the related model | Search the declared typed columns of the related model instead of searching its title alone. |
| [Selected labels](#option_label_with) | `option_label_with` | `Fn(&Customer) -> String` | Resolve a selected value’s label. |
| [Related-record descriptions](#option_description_with) | `option_description_with` | `Fn(&Customer) -> Option<String>` | Compute optional supporting text from each related record using a typed closure. |
| [Related-record images](#option_image_with) | `option_image_with` | `Fn(&Category) -> Option<String>` | Compute an optional image URL from each related record using a typed closure. |
| [Records per load](#options_limit) | `options_limit` | `u64` | Set how many relationship records one request returns. |
| [Excluded current record](#ignore_record) | `ignore_record` | — | Omit the record being edited from a self-related source. |
| [Expanded branches](#expanded) | `expanded` | — | Open every tree branch initially. |
| [Creating related records](#create_option_form) | `create_option_form` |  | Open the related resource’s Create form in a modal, authorize its create operation and save through its write path. |
| [Custom related-record form](#create_option_form_with) | `create_option_form_with` | `Fn(Form<Customer>) -> Form<Customer>` | Supply a typed form-building closure for the related record’s Create modal. |
| [Editing the selection](#edit_option_form) | `edit_option_form` |  | Open an Edit modal for the selected record. |
| [Selection from a table](#table_select) | `table_select` | a resource type | Open the declared resource’s table in a dialog, keeping its search, filters, sort and record scope. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Single related record [#selectrelationship]

Choose a related key through its title column. The related resource’s policy and record scope constrain both options and accepted submissions.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Select related keys through a typed relation and synchronize them in the parent’s save transaction. Duplicate keys count once.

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

Choose a related key from its title and parent columns. The tree loads at most 1,000 scoped records and omits descendants whose ancestors are unavailable.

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

Relationship selects search on the server. Narrow the scoped query before applying labels, descriptions and images. A label callback changes display text, not which keys the save may accept.

### Initial option load [#preload]

Load the first relationship choices when the select appears, rather than waiting until it opens.

[`preload` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.preload)

### Restricted record query [#query_with]

Narrow the related resource’s already-scoped query with `Fn(Query, &User) -> Query`. Saving applies the same restriction.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Search the declared typed columns of the related model instead of searching its title alone.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Resolve a selected value’s label. Static remote selects use an async value resolver; relationship selects use a typed related-record closure.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

[`option_label_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_with)

### Related-record descriptions [#option_description_with]

Compute optional supporting text from each related record using a typed closure.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Compute an optional image URL from each related record using a typed closure.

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

Set how many relationship records one request returns. The default is 50; this does not enlarge the tree’s 1,000-record cap.

[`options_limit` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_limit)

### Excluded current record [#ignore_record]

Omit the record being edited from a self-related source. A tree also excludes its descendants and checks the proposed ancestry during save.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Open every tree branch initially. Without this option, only branches leading to the selected record open.

[`expanded` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TreeSelect.html#method.expanded)

## Creating and editing the related record

The related resource owns authorization and persistence for both modals. A denied operation does not expose an editable form or accept a write.

### Creating related records [#create_option_form]

Open the related resource’s Create form in a modal, authorize its create operation and save through its write path. The resulting key becomes selected.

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

Supply a typed form-building closure for the related record’s Create modal. Related-resource authorization and persistence still apply.

```rust,ignore {title="src/admin/resources/products.rs"}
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

### Editing the selection [#edit_option_form]

Open an Edit modal for the selected record. The related resource checks update access and supplies its writable fields and write path.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Use a table picker when search alone does not give users enough context to identify a related record.

### Selection from a table [#table_select]

Open the declared resource’s table in a dialog, keeping its search, filters, sort and record scope.

```rust,ignore {title="src/admin/resources/products.rs"}
Select::relationship(Order::customer_id, Customer::name)
    .table_select::<CustomerResource>()
```

[`table_select` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.table_select)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
