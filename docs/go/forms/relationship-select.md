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

Register the customer resource beside the order resource, since its customers are the choices for `CustomerID`. The order form shows each customer's name and requires one:

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/orders.go#forms/relationship-select/1]{meta='title="admin/orders.go"'}

**Binds to:** a foreign key and its `belongs_to` relationship for `NewSelect(..).Relationship` and `NewTreeSelect`, or a `belongs_to_many` relationship for `NewBelongsToManySelect`.

**Checked at boot:** the relationship's foreign key is the select's column, the title is a column of the related model, and the panel has a resource for that model. `QueryFunc` and the option functions take that model.

<details>
<summary>Boot error</summary>

For an order form that opens with `form.NewSelect(&o.CustomerID).Relationship(&o.User, "name")`, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its form: the form's component 1: the user relationship's foreign key is user_id, not the select's customer_id column
```

</details>

A user whom the related resource doesn't let list its records sees no choices, and the options route answers `403`. A key outside the scope fails validation.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Single related record](#selectrelationship) | `NewSelect(..).Relationship` | Pointers to a foreign key and its relationship, a title column | Writes a foreign key. |
| [Many-to-many records](#selectbelongs_to_many) | `NewBelongsToManySelect` | A pointer to a relationship, a title column | Synchronizes a relationship. |
| [Join-row values](#pivot_data) | `PivotData` | A struct of the join table's columns | Writes columns of each join row. |
| [Hierarchical choices](#selecttree) | `NewTreeSelect` | Pointers to a foreign key and its relationship, the title and parent columns | Shows a hierarchy. |
| [Initial option load](#preload) | `Preload` | Nothing | Loads the first choices early. |
| [Restricted record query](#query_with) | `QueryFunc` | `func(ctx context.Context, query *model.Builder[R], user *U) *model.Builder[R]` | Narrows the records. |
| [Search columns](#searchable_columns) | `SearchableColumns` | Columns of the related model | Searches those columns. |
| [Selected labels](#option_label_with) | `OptionLabelFunc` | `func(ctx context.Context, record *R) string` | Formats the title. |
| [Related-record descriptions](#option_description_with) | `OptionDescriptionFunc` | `func(ctx context.Context, record *R) string` | Shows a second line. |
| [Related-record images](#option_image_with) | `OptionImageFunc` | `func(record *R) string` | Shows an image. |
| [Records per load](#options_limit) | `OptionsLimit` | `int` | Sets how many load at a time. |
| [Excluded current record](#ignore_record) | `IgnoreRecord` | Nothing | Leaves out the edited record. |
| [Expanded branches](#expanded) | `Expanded` | Nothing | Opens every branch. |
| [Creating related records](#create_option_form) | `CreateOptionForm` | Nothing | Creates a related record. |
| [Custom related-record form](#create_option_form_with) | `CreateOptionFormWith` | `func(p *R) *form.Form` | Gives a shorter create form. |
| [Editing the selection](#edit_option_form) | `EditOptionForm` | Nothing | Edits the chosen record. |
| [Selection from a table](#table_select) | `TableSelect` | Nothing | Opens the related resource's table. |

`R` is the related model. [Field basics](field-basics.md) covers the settings that every field shares. [Select](select.md) covers counts and the search's controls.

## Single related record [#selectrelationship]

Pass a pointer to the foreign key first, then a pointer to the relationship and the related title column. The server searches the customers by name, and checks the submitted key against the same scope:

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/3]{meta='title="admin/orders.go"'}

[`Select.Relationship` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Relationship)

## Many-to-many records [#selectbelongs_to_many]

The product form has a tree for its one category, and `NewBelongsToManySelect` for up to ten tags, whose names load with the form:

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/products.go#forms/relationship-select/4]{meta='title="admin/products.go"'}

The save synchronizes the join table in its transaction, so only the chosen tags stay attached. A repeated key counts once.

[`NewBelongsToManySelect` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewBelongsToManySelect)

### Join-row values [#pivot_data]

A join table can hold more than the two keys. Shop's `product_tag` has a `curated` column, and `models.ProductTag` is a struct of it, as a relation manager's `JoinRowForm` lays out. The product form marks each tag that the team picks as curated:

::include[../../../go/examples/shop/admin/products.go#forms/relationship-select/pivot-data]{meta='title="admin/products.go"'}

The save writes each column of the struct into the join row of each tag that it attaches and of each that stays attached, as `model.SyncWith` does.

A row that isn't a struct with a column, or `PivotData` on a select that links no records, stops the boot:

```text
the status select writes join-row columns with PivotData, which only a NewBelongsToManySelect links: remove PivotData
```

The values are the same for every record. To edit each record's join row, use a relation manager's [join-row form](../../resources/relation-managers.md#show-the-join-rows-columns).

[`Select.PivotData` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.PivotData)

## Hierarchical choices [#selecttree]

Name the parent column as the last argument to [show a tree](tree-selects.md). It loads up to 1,000 records of the scope. A record whose parent the tree leaves out leaves it with the branch under it. A tree takes `QueryFunc`, `IgnoreRecord` and `Expanded`.

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/5]{meta='title="admin/products.go"'}

[`NewTreeSelect` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewTreeSelect)

## Narrowing and labelling the options

The query decides which keys a save accepts. The labels, descriptions and images only help users tell the records apart.

### Initial option load [#preload]

`Preload` loads the first choices as the field appears. Without it, they load when the user first opens the select.

[`Select.Preload` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Preload)

### Restricted record query [#query_with]

The shop's phone line serves Canada. `QueryFunc` takes the request's context, the related resource's scoped query and the panel's user, and returns the customers in Canada, for the choices, the chosen customer's name and the validation alike. The options keep their order by title after any order that the function gives.

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/6]{meta='title="admin/orders.go"'}

[`Select.QueryFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.QueryFunc)

### Search columns [#searchable_columns]

`SearchableColumns` replaces the search of the title alone. Name the title column too when users still search by it:

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/7]{meta='title="admin/orders.go"'}

[`Select.SearchableColumns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.SearchableColumns)

### Selected labels [#option_label_with]

`OptionLabelFunc` gives the label of each record, in the menu and in the field. The search keeps its columns:

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/8]{meta='title="admin/orders.go"'}

A [remote search](select.md#search_results_with) labels its values with `OptionLabelsFunc` instead.

[`Select.OptionLabelFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.OptionLabelFunc)

### Related-record descriptions [#option_description_with]

`OptionDescriptionFunc` gives the line under each label, such as the customer's email. An empty string leaves it out:

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/9]{meta='title="admin/orders.go"'}

[`Select.OptionDescriptionFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.OptionDescriptionFunc)

### Related-record images [#option_image_with]

`OptionImageFunc` gives the URL of the image before each label. An empty string leaves the category without one:

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/10]{meta='title="admin/products.go"'}

[`Select.OptionImageFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.OptionImageFunc)

### Records per load [#options_limit]

A select loads 50 records at a time, by title and then by key. `OptionsLimit` changes that number, and a limit below one fails the boot. A message such as **Showing 50 of 312, type to search** says that more match, and scrolling to the last choice loads the next ones. A tree loads its records together.

[`Select.OptionsLimit` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.OptionsLimit)

### Excluded current record [#ignore_record]

`IgnoreRecord` leaves the edited category out of its own parent's choices, and refuses a save that chooses it. A tree leaves out the categories under it too, and the save walks up the chosen parent's ancestors to refuse a cycle. On a relationship to another model than the form's, it fails the boot.

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/11]{meta='title="admin/categories.go"'}

[`Select.IgnoreRecord` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.IgnoreRecord)

### Expanded branches [#expanded]

`Expanded` opens every branch of a tree. Without it, only the path to the chosen record is open.

[`TreeSelect.Expanded` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TreeSelect.Expanded)

## Creating and editing the related record

The related resource authorizes each modal and saves through its validation, hooks and events. A user whom it refuses sees no button, and a direct request gets `403`. The form of a resource opens these modals. The boot refuses them in the form of a page or a relation manager, in a repeater's or a builder's item, among a dashboard's filters and in an action's modal.

### Creating related records [#create_option_form]

`CreateOptionForm` adds a button that opens the tag resource's create form, for users whom its policy lets create. Saving it chooses the tag:

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/12]{meta='title="admin/products.go"'}

[`Select.CreateOptionForm` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.CreateOptionForm)

### Custom related-record form [#create_option_form_with]

`CreateOptionFormWith` takes a function over a probe of the related model, in place of the related resource's form. This order form asks a caller's name, email and country, and leaves the phone for later:

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/13]{meta='title="admin/orders.go"'}

The boot refuses a field that the related resource's form lacks, a form that leaves a required column without a value, and a probe of another model than the select's.

[`Select.CreateOptionFormWith` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.CreateOptionFormWith)

### Editing the selection [#edit_option_form]

`EditOptionForm` opens the chosen record in the related resource's form, for users whom its policy lets update it, with the fields that the form shows them. After the save, the select labels the record again. A select of several records can't tell which one to edit, so `EditOptionForm` on one fails the boot.

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/14]{meta='title="admin/orders.go"'}

[`Select.EditOptionForm` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.EditOptionForm)

## Picking from a table

A table gives users more columns to compare, with its search, filters and sort, before they choose.

### Selection from a table [#table_select]

`TableSelect` adds a button that opens the related resource's table in a dialog:

::include[../../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/15]{meta='title="admin/orders.go"'}

The rows are the select's own choices, under the customer resource's policy and scope and the select's `QueryFunc`. The dialog has the table's columns, search, filters, tabs, sort and pages, without its actions, groups and trash filter. A single select replaces its choice, and a select of several keeps the rows chosen on other pages, up to `MaxItems`. **Choose** writes the selection to the field, and **Cancel** leaves it as it was.

The button shows to users who may list the related records and change the field. The form of a resource or a relation manager opens the table: the boot refuses `TableSelect` wherever else it refuses the option forms above, and on a select without a relationship.

[`Select.TableSelect` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.TableSelect)

## Testing

This [test](../testing/forms.md) serves Shop's panel with a product form that creates tags, and creates **Open box** from it as staff and as an admin. It checks the denial, the admin's redirect and the stored tag. A staff search for `open` then finds the tag by its label:

::include[../../../go/examples/shop/docs/forms/relationship-select/tests/products_test.go#forms/relationship-select/16]{meta='title="tests/products_test.go"'}

## See also

- Reference: [Select](select.md)
- How-to: [Validate input](validation.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test forms](../testing/forms.md)
