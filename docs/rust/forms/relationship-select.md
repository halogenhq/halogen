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
---

A relationship select shows related records by title and accepts the keys that the related resource's policy and query scope let the user reach.

## Usage

Register the customer resource beside `OrderResource`, since its customers are the choices for `Order::customer_id`. The order form shows each customer's `Customer::name` and requires one:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form with a Customer select on Ethan Carter, the customer the order belongs to."'}

**Binds to:** a foreign key for `Select::relationship` and `Select::tree`, or a `#[belongs_to_many]` relation for `Select::belongs_to_many`.

**Compiles only on:** a foreign key that holds the related model's key, and a title column of that model. The order number is a `String`, so it can't hold a customer's `i64` key. `edit_option_form` compiles only on a select of one record.

<details>
<summary>Compiler rejection</summary>

The compiler refuses `Select::relationship(Order::number, Customer::name)`:

```text
error[E0271]: type mismatch resolving `<Customer as HasKey>::Key == String`
```

</details>

**Checked at boot:** a foreign key that no `#[belongs_to]` relation of the form's model holds its key in, and a related model that the panel has no resource for:

```text
the `orders` resource's `customer_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

A user whom the related resource doesn't let `view_any` sees no choices, and the options route answers `403`. A key outside the scope fails validation.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Single related record](#selectrelationship) | `Select::relationship` | A foreign key, a title column | Writes a foreign key. |
| [Many-to-many records](#selectbelongs_to_many) | `Select::belongs_to_many` | A relation, a title column | Synchronizes a relation. |
| [Join-row values](#pivot_data) | `pivot_data` | The join row's `JoinValues` | Writes columns of each join row. |
| [Hierarchical choices](#selecttree) | `Select::tree` | A foreign key, the title and parent columns | Shows a hierarchy. |
| [Initial option load](#preload) | `preload` | Nothing | Loads the first choices early. |
| [Restricted record query](#query_with) | `query_with` | `Fn(R::Query, &U) -> R::Query` | Narrows the records. |
| [Search columns](#searchable_columns) | `searchable_columns` | Columns of the related model | Searches those columns. |
| [Selected labels](#option_label_with) | `option_label_with` | `Fn(&R) -> impl Into<String>` | Formats the title. |
| [Related-record descriptions](#option_description_with) | `option_description_with` | `Fn(&R) -> Option<String>` | Shows a second line. |
| [Related-record images](#option_image_with) | `option_image_with` | `Fn(&R) -> Option<String>` | Shows an image. |
| [Records per load](#options_limit) | `options_limit` | `u64` | Sets how many load at a time. |
| [Excluded current record](#ignore_record) | `ignore_record` | Nothing | Leaves out the edited record. |
| [Expanded branches](#expanded) | `expanded` | Nothing | Opens every branch. |
| [Creating related records](#create_option_form) | `create_option_form` | Nothing | Creates a related record. |
| [Custom related-record form](#create_option_form_with) | `create_option_form_with` | `FnOnce(Form<R>) -> Form<R>` | Gives a shorter create form. |
| [Editing the selection](#edit_option_form) | `edit_option_form` | Nothing | Edits the chosen record. |
| [Selection from a table](#table_select) | `table_select` | The related resource's type | Opens the related resource's table. |

`R` is the related model. [Field basics](field-basics.md) covers the settings that every field shares. [Select](select.md) covers counts and the search's controls.

## Single related record [#selectrelationship]

Pass the foreign key first and the related title column second. The server searches the customers by name, and checks the submitted key against the same scope:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/3]{meta='title="src/admin/resources/orders.rs"'}

[`Select::relationship` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.relationship)

## Many-to-many records [#selectbelongs_to_many]

`ProductResource` has a tree for its one category, and `Select::belongs_to_many` for up to ten tags, whose names load with the form:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/4]{meta='title="src/admin/resources/products.rs" preview="A form for the Aria Wireless Headphones with a Category tree select on Headphones and a Tags select holding Wireless, Noise cancelling, Bestseller and Travel."'}

The field takes the relation's name. The save synchronizes the join table in its transaction, so only the chosen tags stay attached, and a sync that fails rolls the save back. A repeated key counts once.

[`Select::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.belongs_to_many)

### Join-row values [#pivot_data]

A join table can hold more than the two keys. Shop's `product_tag` has a `curated` column, which its [join row](https://laravel.com/rust/docs/0.x/model-relationships#defining-join-row-models) `ProductTag` describes, and `Product::tags` is a `BelongsToMany<Tag, ProductTag>`. The product form marks each tag that the team picks as curated, with the values that `joined!` builds:

::include[../../../rust/examples/shop/src/admin/resources/products.rs#forms/relationship-select/pivot-data]{meta='title="src/admin/resources/products.rs"'}

The save writes the values into the join row of each tag that it attaches and of each that stays attached, as the relation's `sync` does.

Values of another join row, or of a relation without one, stop the boot:

```text
ProductResource's field `tags` writes the join row `Pinned` with `pivot_data`, and the `tags` relation's is `ProductTag`: give it `joined!(ProductTag { .. })`
```

The values are the same for every record. To edit each record's join row, use a relation manager's [join-row form](../../resources/relation-managers.md#show-the-join-rows-columns).

[`Select::pivot_data` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.pivot_data)

## Hierarchical choices [#selecttree]

Name the parent column, `Category::parent_id`, as the third argument to [show a tree](tree-selects.md). It loads up to 1,000 records of the scope, by title under each parent. A record whose parent the tree leaves out leaves it with the branch under it. A tree takes `query_with`, `ignore_record` and `expanded`.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/5]{meta='preview="A required Category tree select on Headphones, for the Aria Wireless Headphones."'}

[`Select::tree` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.tree)

## Narrowing and labelling the options

The query decides which keys a save accepts. The labels, descriptions and images only help users tell the records apart.

### Initial option load [#preload]

`preload` loads the first choices as the field appears. Without it, they load when the user first opens the select.

[`preload` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.preload)

### Restricted record query [#query_with]

The shop's phone line serves Canada. `query_with` takes the related resource's scoped query and the panel's user, and returns the customers in Canada, for the choices, the chosen customer's name and the validation alike. The options keep their order by title after any order that the closure gives.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/6]{meta='title="src/admin/resources/orders.rs"'}

[`query_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.query_with)

### Search columns [#searchable_columns]

`searchable_columns` replaces the search of the title alone. Name the title column too when users still search by it:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/7]{meta='title="src/admin/resources/orders.rs"'}

[`searchable_columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searchable_columns)

### Selected labels [#option_label_with]

`option_label_with` gives the label of each record, in the menu and in the field. The search keeps its columns:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/8]{meta='title="src/admin/resources/orders.rs"'}

A [remote search](select.md#search_results_with) labels its values with an async callback instead.

[`option_label_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_with)

### Related-record descriptions [#option_description_with]

`option_description_with` gives the line under each label, such as the customer's email. `None` leaves it out:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/9]{meta='title="src/admin/resources/orders.rs"'}

[`option_description_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_description_with)

### Related-record images [#option_image_with]

`option_image_with` gives the URL of the image before each label. `None` leaves the category without one:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/10]{meta='title="src/admin/resources/products.rs"'}

[`option_image_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_image_with)

### Records per load [#options_limit]

A select loads 50 records at a time, by title and then by key. `options_limit` changes that number. A message such as **Showing 50 of 312, type to search** says that more match, and scrolling to the last choice loads the next ones. A tree loads its records together.

[`options_limit` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_limit)

### Excluded current record [#ignore_record]

`ignore_record` leaves the edited category out of its own parent's choices, and refuses a save that chooses it. A tree leaves out the categories under it too, and the save walks up the chosen parent's ancestors to refuse a cycle. It compiles only on a relationship to the form's own model.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/11]{meta='title="src/admin/resources/categories.rs"'}

[`ignore_record` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.ignore_record)

### Expanded branches [#expanded]

`expanded` opens every branch of a tree. Without it, only the path to the chosen record is open.

[`expanded` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TreeSelect.html#method.expanded)

## Creating and editing the related record

The related resource authorizes each modal and saves through its validation, hooks and events. A user whom it refuses sees no button, and a direct request gets `403`. The form of a resource opens these modals. The boot refuses them in the form of a page or a relation manager, in a repeater's or a builder's item, among a dashboard's filters and in an action's modal.

### Creating related records [#create_option_form]

`create_option_form` adds a button that opens the tag resource's create form, for users whom its policy lets create. Saving it chooses the tag:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/12]{meta='title="src/admin/resources/products.rs"'}

[`create_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.create_option_form)

### Custom related-record form [#create_option_form_with]

`create_option_form_with` takes a closure over `Form<Customer>`, in place of the related resource's form. This order form asks a caller's name, email and country, and leaves the phone for later:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/13]{meta='title="src/admin/resources/orders.rs"'}

The boot refuses a field that the related resource's form lacks, and a form that leaves a required column without a value.

[`create_option_form_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.create_option_form_with)

### Editing the selection [#edit_option_form]

`edit_option_form` opens the chosen record in the related resource's form, for users whom its policy lets update it, with the fields that the form shows them. After the save, the select labels the record again:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/14]{meta='title="src/admin/resources/orders.rs"'}

A `Select::belongs_to_many` chooses several records and has no one record to edit, so `edit_option_form` doesn't compile on it:

```text
error[E0277]: `edit_option_form` edits the one record that a select chooses, and a `halogen::macro_support::RelatedKeys` select chooses several
```

Keep `create_option_form` there to add a record to the choice.

[`edit_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.edit_option_form)

## Picking from a table

A table gives users more columns to compare, with its search, filters and sort, before they choose.

### Selection from a table [#table_select]

`table_select` takes the customer resource's type and adds a button that opens its table in a dialog:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/15]{meta='title="src/admin/resources/orders.rs"'}

The rows are the select's own choices, under the customer resource's policy and scope and the select's `query_with`. The dialog has the table's columns, search, filters, tabs, sort and pages, without its actions, groups and trash filter. A single select replaces its choice, and a select of several keeps the rows chosen on other pages, up to `max_items`. **Choose** writes the selection to the field, and **Cancel** leaves it as it was.

The button shows to users who may list the related records and change the field. The form of a resource or a relation manager opens the table: the boot refuses `table_select` wherever else it refuses the option forms above.

[`table_select` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.table_select)

## Testing

Shop's product form creates tags. This [test](../testing/forms.md) submits **Wireless** through `create_option` as staff and as an admin. It checks the denial, the admin's redirect and the stored tag. A staff search for `wire` then finds the tag by its label:

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/relationship_select.rs#forms/relationship-select/16]{meta='title="tests/products.rs"'}

## See also

- Reference: [Select](select.md)
- How-to: [Validate input](validation.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test forms](../testing/forms.md)
