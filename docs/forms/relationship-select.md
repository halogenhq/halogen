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

A relationship select picks a related record for a foreign key, several records of a many-to-many relation, or a record of a model whose records nest in a tree. Its options are records of another resource of the panel, and the user sees only those that resource lets them see.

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

`Order::customer_id` is the column the select writes, and `Customer::name` labels each option and is what the search looks in. The options come from the panel's `CustomerResource`: the records of its `query` scope, for a user whom its policy allows `view_any`. A write that chooses any other key is the field's error, with the `exists` rule's message, and nothing is written.

**Binds to:** a foreign key column of the related model's key type, such as `i64`, or an `Option` of it, for `Select::relationship` and `Select::tree`; a `#[belongs_to_many]` relation, with no column of its own, for `Select::belongs_to_many`.

**Compiles only on a column of the related model's key type.** A text column where a key belongs fails:

<details>
<summary><code>Select::relationship</code> on a column that doesn't hold a customer's key</summary>

```text
error[E0271]: type mismatch resolving `<Customer as HasKey>::Key == String`
 --> src/admin/resources/orders.rs:6:9
  |
6 |         Select::relationship(Order::number, Customer::name),
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `String`, found `i64`
```

</details>

**Boot checks.** In a resource's form, the panel fails to boot when no `#[belongs_to]` relation of the form's model keeps its key in the select's column, or when the panel has no resource of the related model to serve the options.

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

A relationship select always searches on the server, so it needs no `searchable`. It takes a `Select`'s [`search_debounce`](select.md#search_debounce), its [messages](select.md#messages) and its [look](select.md#look), and `Select::belongs_to_many` takes `min_items`, `max_items` and [`max_items_for_processing`](select.md#max_items_for_processing). Every [field option](field-basics.md) applies as well.

## Select::relationship

Picks one record of the related model for a foreign key column. The column holds the related model's key, or an `Option` of it for a relation the record may lack.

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

The first options load when the user opens the select, 50 records ordered by title. As the user types, the server searches the title column and answers with the first 50 matches, so a list of 100,000 customers never reaches the page. When there are more records than one load brings, the list ends with a line such as "Showing 50 of 1,002, type to search". Scrolling to it loads the next 50, which screen readers hear announced.

Shown read-only, as on a View page, the select displays the chosen record's title.

In an [action's modal](../actions/modals.md), the input is a struct rather than a model, so its relationship select picks among the records that the resource's form offers in its select of the same column and title. The resource's form must hold that select, or the panel fails to boot.

[`Select::relationship` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.relationship)

## Select::belongs_to_many

Picks several records of a `#[belongs_to_many]` relation, such as a product's tags. The field has no column: it is named after the relation, and the save links the record to exactly the chosen records with the relation's `sync`, inside the save's transaction. A sync that fails rolls the whole save back.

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

The edit page opens with the tags the product holds. Each tag that a save adds must exist and be one the select offers to this user; one `in (..)` query checks them all. Repeated keys count once. A save that sends more than 500 keys is a `422` on the field before the server reads one; [`max_items_for_processing`](select.md#max_items_for_processing) moves that cap.

To show every record as a checkbox instead, write [`CheckboxList::belongs_to_many`](checkbox-list.md#checkboxlistbelongs_to_many).

[`Select::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.belongs_to_many)

## Select::tree

Picks a record of a model whose records nest under each other, such as a category under its parent, from a tree the user expands. It takes three columns: the foreign key it writes, the related model's title column, and the related model's column that holds the key of the record above each one.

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

The tree loads every category that the category resource lets the user see, up to 1,000, ordered by name under each parent. Only the branches that lead to the chosen record start open. A parent column that doesn't hold the related model's key fails to compile. A tree over a nullable column gets a clear button.

A tree takes [`modify_query`](#modify_query), [`ignore_record`](#ignore_record) and [`expanded`](#expanded). [Show records as a tree](../resources/trees.md) covers a resource whose own list nests.

[`Select::tree` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.tree)

## Narrowing and labelling the options

### `preload`

Loads the first options as soon as the select shows, rather than when the user first opens it. Use it for a short list, such as a shop's 20 tags, where the wait on opening would be the only wait.

[`preload` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.preload)

### `modify_query`

Narrows the records that the select offers, and with them what a write may choose. The closure takes the related model's query, already in its resource's scope, and the panel's user.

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

The options keep their order by title after any order the closure sets. A write that chooses a record outside the narrowed query is refused like any other invalid choice.

[`modify_query` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.modify_query)

### `searchable_columns`

Searches these columns of the related model as the user types, in place of the title column. Call it again to add columns of another type.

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

Labels each option from its whole record, in place of the title.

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

Adds a line of text under each option's label, from its record.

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

Shows the image at the URL that the closure gives before each option's label, such as a person's portrait or a category's banner.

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

How many records a load or a search brings, 50 unless set. A static select holds all its options on the page, so the limit applies to relationship selects alone.

[`options_limit` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_limit)

### `ignore_record`

Leaves the record being edited out of the options, for a relation between records of one model, and keeps a write from choosing it. On a tree, it leaves out every record under the edited one too, so that no category can sit under itself. The save also walks up from the chosen parent through its ancestors, locking each, and refuses a parent that is the record or under it with a `422`; a resource with a tree always runs its updates in a transaction, so two saves can't close a loop between them.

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

Starts a tree with every branch open, rather than only those above the chosen record.

[`expanded` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TreeSelect.html#method.expanded)

## Creating and editing the related record

A relationship select can open the related resource's form in a modal, so that the user adds a record that doesn't exist yet, or corrects the chosen one, without leaving the page. Below the window's `sm` breakpoint, 40 rem, the modal opens as a sheet from the bottom of the screen.

### `create_option_form`

Adds a button beside the select that opens the related resource's create form. The saved record comes back as an option, labelled the way the select labels its options, and the select takes it: a multiple select adds it, and a single select chooses it.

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

- **The form is the related resource's.** The modal holds `TagResource`'s form as the user may see it, and its save runs that resource's write path: its policy, rules, `unique` checks, hooks and [write events](../core-concepts/writes.md) all apply.
- **The related policy decides who gets the button.** It shows to a user whom `TagPolicy` allows `view_any` and `create`. In Shop, the staff see no button, and a request they make by hand gets a `403`.

[`create_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.create_option_form)

### `create_option_form_with`

Creates the related record through a form of your own, such as the three fields a phone order needs of a new customer, rather than the resource's whole form. The modal's save is still authorized by the related resource's policy and runs its write path.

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

Adds a button beside the select that opens the chosen record's edit form, and relabels the option after the save.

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

The button shows to a user whom the related policy allows `view_any`; loading or saving the form checks `update` on the chosen record too. The form opens on the record whose key the select holds, inside the related resource's query scope, and leaves out the values of fields hidden from the user. It carries the labels of the record's own relationship choices and its files' previews, and its file fields upload for the related resource and that record, as its edit page does.

The modal uses four routes: `GET` and `POST {panel}/{resource}/fields/{field}/option-form`, and `GET` and `PATCH {panel}/{resource}/fields/{field}/option-form/{key}`. A save answers with its errors, in an error bag of their own so that they never land on the page's fields, or by flashing the saved option as `option`.

[`edit_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.edit_option_form)

## Picking from a table

### `table_select`

Opens the related resource's table in a dialog, with its search, filters and sort, and lets the user pick the record from a row. The table shows what the resource's `query` and policy let the user see, so it offers the same records the select would.

```rust,ignore
Select::relationship(Order::customer_id, Customer::name)
    .table_select::<CustomerResource>()
```

Use it when the user tells records apart by more than a name, such as two customers called Sam Lee in different countries.

[`table_select` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.table_select)

## Testing

`options` fetches what the select offers, as the browser does, and `create_option` saves its create modal. [Test forms](../testing/forms.md) covers the other helpers.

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
