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

A relationship select displays related records by title and accepts keys within the related resource's policy and query scope.

## Usage

Register the customer resource alongside `OrderResource`. Its customers supply the choices for `Order::customer_id`. The order form displays `Customer::name` and requires a selection.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form with a Customer select on Ethan Carter, the customer the order belongs to."'}

**Binds to:** a foreign key for `Select::relationship` or `Select::tree`, or a `#[belongs_to_many]` relation for `Select::belongs_to_many`.

**Compiles only on:** a foreign key compatible with the related model's key and a title column on that model. A string can't hold the customer's integer key.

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

A missing relation or related resource stops boot. A user without listing access sees no choices and receives `403` on the options route. An out-of-scope selection fails validation.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Single related record](#selectrelationship) | `Select::relationship` | a foreign key, a title column | Write a foreign key. |
| [Many-to-many records](#selectbelongs_to_many) | `Select::belongs_to_many` | a relation, a title column | Synchronize a relation. |
| [Hierarchical choices](#selecttree) | `Select::tree` | a foreign key, a title column, a parent column | Display a hierarchy. |
| [Initial option load](#preload) | `preload` | | Fetch the first choices early. |
| [Restricted record query](#query_with) | `query_with` | `Fn(Query, &User) -> Query` | Narrow the records. |
| [Search columns](#searchable_columns) | `searchable_columns` | columns of the related model | Search additional columns. |
| [Selected labels](#option_label_with) | `option_label_with` | `Fn(&Customer) -> impl Into<String>` | Format the title. |
| [Related-record descriptions](#option_description_with) | `option_description_with` | `Fn(&Customer) -> Option<String>` | Show supporting text. |
| [Related-record images](#option_image_with) | `option_image_with` | `Fn(&Category) -> Option<String>` | Show an image. |
| [Records per load](#options_limit) | `options_limit` | `u64` | Choose the page size. |
| [Excluded current record](#ignore_record) | `ignore_record` | | Exclude the edited record. |
| [Expanded branches](#expanded) | `expanded` | | Open every branch. |
| [Creating related records](#create_option_form) | `create_option_form` | | Create a related record. |
| [Custom related-record form](#create_option_form_with) | `create_option_form_with` | `FnOnce(Form<Customer>) -> Form<Customer>` | Supply a shorter create form. |
| [Editing the selection](#edit_option_form) | `edit_option_form` | | Edit the selected record. |
| [Selection from a table](#table_select) | `table_select` | a resource type | Open the related resource's table. |

[Field basics](field-basics.md) covers common settings. [Select](select.md) covers counts and search controls.

## Single related record [#selectrelationship]

In the order form, pass the foreign key first and the related title second. The server searches by customer name and checks the submitted key against the same scope.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/3]{meta='title="src/admin/resources/orders.rs"'}

[`Select::relationship` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.relationship)

## Many-to-many records [#selectbelongs_to_many]

`ProductResource` uses a tree for one category and `Select::belongs_to_many` for up to ten tags. The tag field preloads choices by `Tag::name`.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/4]{meta='title="src/admin/resources/products.rs" preview="A form for the Aria Wireless Headphones with a Category tree select on Headphones and a Tags select holding Wireless, Noise cancelling, Bestseller and Travel."'}

The save synchronizes the join table inside the transaction. Only the selected tags remain attached. A repeated key counts once.

[`Select::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.belongs_to_many)

## Hierarchical choices [#selecttree]

Add `Category::parent_id` as the third argument to [show a tree](tree-selects.md). The picker loads up to 1,000 scoped records. A missing ancestor hides its entire branch.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/5]{meta='preview="A required Category tree select on Headphones, for the Aria Wireless Headphones."'}

[`Select::tree` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.tree)

## Narrowing and labelling the options

Narrow the query to control which keys a save accepts. Format each result separately to help users distinguish similar records.

### Initial option load [#preload]

`preload` fetches the first choices when the field appears. Otherwise the first opening starts the request.

[`preload` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.preload)

### Restricted record query [#query_with]

The order phone line serves Canada. `query_with` takes the scoped query and `&User`. This callback restricts the results, the name shown for the chosen customer and the valid selections to customers in Canada.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/6]{meta='title="src/admin/resources/orders.rs"'}

[`query_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.query_with)

### Search columns [#searchable_columns]

`searchable_columns` replaces the title-only search. Include both name and email to keep name matching while adding email lookup.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/7]{meta='title="src/admin/resources/orders.rs"'}

[`searchable_columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searchable_columns)

### Selected labels [#option_label_with]

`option_label_with` takes `&Customer` and combines name and email for the menu and selection. Formatting doesn't change the search columns.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/8]{meta='title="src/admin/resources/orders.rs"'}

A [remote search](select.md#search_results_with) uses an async callback over a value instead.

[`option_label_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_with)

### Related-record descriptions [#option_description_with]

Keep the name as the title and return `Some` with the customer's email for a second line. Return `None` to omit it.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/9]{meta='title="src/admin/resources/orders.rs"'}

[`option_description_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_description_with)

### Related-record images [#option_image_with]

On a product form, build a storage URL from the category image path. `None` leaves the option without an image.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/10]{meta='title="src/admin/resources/products.rs"'}

[`option_image_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_image_with)

### Records per load [#options_limit]

`options_limit` defaults to 50 records ordered by title, then key. A message such as **Showing 50 of 312, type to search** indicates more matches. Scrolling or highlighting the last choice loads another page. Trees load their records together.

[`options_limit` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_limit)

### Excluded current record [#ignore_record]

`ignore_record` excludes the current category from its own parent choices. A tree also omits its descendants. The save walks the proposed parent's ancestors to reject cycles.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/11]{meta='title="src/admin/resources/categories.rs"'}

[`ignore_record` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.ignore_record)

### Expanded branches [#expanded]

Use `expanded` to open every branch. The default opens only the path to the selected record.

[`expanded` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TreeSelect.html#method.expanded)

## Creating and editing the related record

The related resource authorizes each modal and saves through its rules, hooks and write events. A denied operation has no button and a direct request returns `403`. A resource's form opens these modals. The boot check refuses them in the form of a page or a relation manager, in an item of a repeater or a builder, among a dashboard's filters and in an action's modal.

### Creating related records [#create_option_form]

Add `create_option_form` to the tag select. Users with create access can add a tag in a modal. A successful save selects the tag.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/12]{meta='title="src/admin/resources/products.rs"'}

[`create_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.create_option_form)

### Custom related-record form [#create_option_form_with]

`create_option_form_with` takes a closure over `Form<Customer>`. This order form asks callers for name, email and country and leaves the phone number for later.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/13]{meta='title="src/admin/resources/orders.rs"'}

Boot rejects fields outside the related resource's form and omissions that leave a required column without a value.

[`create_option_form_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.create_option_form_with)

### Editing the selection [#edit_option_form]

Pair creation with `edit_option_form`. The related policy checks `update` on the selected customer. The modal excludes private fields and the select refreshes its label after save.

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/14]{meta='title="src/admin/resources/orders.rs"'}

[`edit_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.edit_option_form)

## Picking from a table

A table gives users more columns to compare, with its search, filters and sort, before they choose.

### Selection from a table [#table_select]

`table_select` takes the customer resource and adds a button that opens its table in a dialog:

::include[../../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/15]{meta='title="src/admin/resources/orders.rs"'}

The rows are the select's own choices, under the customer resource's policy and scope and the select's `query_with`. The dialog has the table's columns, search, filters, tabs, sort and pages, without its actions, groups and trash filter. A single select replaces its choice, and a select of several keeps the rows chosen on other pages, up to `max_items`. **Choose** writes the selection to the field, and **Cancel** leaves it as it was.

The button shows to users who may list the related records and change the field. A select opens its table in the form of a resource or a relation manager: the boot check refuses it wherever else it refuses the option forms above.

[`table_select` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.table_select)

## Testing

Enable tag creation on the registered product resource. This [test](../testing/forms.md) submits **Wireless** through `create_option` as staff and as an admin. It checks the denial, the admin's redirect and the stored tag. A staff search for `wire` then checks the first option's label.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/relationship_select.rs#forms/relationship-select/16]{meta='title="tests/products.rs"'}

## See also

- Reference: [Select](select.md)
- How-to: [Validate input](validation.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test forms](../testing/forms.md)
