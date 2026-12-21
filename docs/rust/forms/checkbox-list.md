---
title: CheckboxList
description: CheckboxList shows every option as a checkbox and writes the checked values as a list, syncs a belongs-to-many relationship, or keeps a related value.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - extending/custom-components
  - testing/forms
prerequisites:
  - forms/form-state
filament: CheckboxList
---

`CheckboxList` is a field that shows every option as a checkbox and writes the checked options' values as a list.

## Usage

`CustomerResource` offers the newsletters in two columns. `enum_options` lists every `Newsletter`, and `descriptions` puts a line under each, which `HasDescription` supplies. `bulk_toggleable` lets the user check or clear them all at once.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a checkbox list of newsletters in two columns, two of the three checked, each with its description."'}

**Binds to:** a list column that a form writes, such as `Json<Vec<Newsletter>>`, `Option<Json<Vec<String>>>` or a `Vec`, whose items are text, numbers or an enum that serializes to one. [`CheckboxList::belongs_to_many`](#checkboxlistbelongs_to_many) binds to a belongs-to-many relation, and [`CheckboxList::related`](#checkboxlistrelated) to a related value in rows of your own. The Create page starts with no box checked.

**Compiles only on:** a column whose type implements `halogen::form::List`. The server checks each checked value against the options.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a list modifier can't take a column of type `String`
   --> src/admin/resources/customers.rs:6:9
    |
  6 |         CheckboxList::new(Customer::country),
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't a list
    |
    = help: the trait `halogen::form::List` is not implemented for `String`
    = note: `Select::multiple`, `CheckboxList::new`, `FileUpload::reorderable`, `TextColumn::list`, `ImageColumn::stacked` and `count_gt` take a list column, such as `Json<Vec<String>>`; drop them to show one value
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Adds options in the order given. |
| [Enum choices](#enum_options) | `enum_options` | None | Adds each value of the list's enum, labelled by `HasLabel`. |
| [Grouped choices](#option_groups) | `option_groups` | `(heading, options)` pairs | Adds options under headings, after those without one. |
| [Initial value](#default) | `default` | Values of the column's items | Starts the Create page with these boxes checked. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> I` | Works the checked values out for the user. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs, the text as words or a catalog key | Puts a line of text under the labels of those options. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str, &Offer) -> bool` | Shows the options that it holds for disabled, for each request, and refuses them. |
| [Minimum count](#min_items) | `min_items` | `u32` | Requires at least that many checked options when any is checked. |
| [Maximum count](#max_items) | `max_items` | `u32` | Refuses more checked options than the count. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Caps how many values a request may carry, 500 by default. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | None | Removes the cap. |
| [Option columns](#columns) | `columns` | A number or a `Responsive` | Lays the options out in columns. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Fills the columns across or down. |
| [Search input](#searchable) | `searchable` | None | Filters the options by label. |
| [Selecting all choices](#bulk_toggleable) | `bulk_toggleable` | None | Checks or clears every enabled option. |
| [Many-to-many records](#checkboxlistbelongs_to_many) | `CheckboxList::belongs_to_many` | A relation and a title column | Checks related records and syncs their join rows. |
| [Options of a related value](#checkboxlistrelated) | `CheckboxList::related` | A name and a `RelatedValue` | Checks the options that the value gives each record and user, and saves through the value. |

[Field basics](field-basics.md) covers the options that every field shares, such as `label`, `helper_text` and `required`. [Validation rules](validation-rules.md#lists-and-choices) lists the rules of a list and their messages.

## Options and values

A checkbox list's options come from `options`, `enum_options` and `option_groups`, which each add to the list, from its [relationship](#checkboxlistbelongs_to_many), or from its [related value](#checkboxlistrelated). An option's label is what the user reads, and its value is the text that the column's items decode from.

A list that names no source of options has no value that a save could check, so the panel fails to boot. An `options` call over an empty list boots, and a save then checks no value.

```text
CustomerResource: `newsletters` names no source of options: give it one with `options`, `enum_options` or `option_groups`
```

### Declared choices [#options-1]

`options` takes `(value, label)` pairs, shown in the order given, after the options of an earlier call. A value serializes to a string or a number that the column's items take. A label is words or a catalog key, which reads in the request's locale. Two pairs limit the newsletters to `Newsletter::NewArrivals` and `Newsletter::Offers`, in the shop's own words.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/3]{meta='preview="A Newsletters checkbox list with two boxes, What’s new this week and Sales and coupons, both checked."'}

The panel fails to boot on a value that two options share, in one call or two, and on a value that the column's items can't hold, such as ``the option `weekly` of the `newsletters` checkbox list isn't a value of its column``.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.options)

### Enum choices [#enum_options]

`enum_options` adds every `Newsletter` in declaration order, its values from `HasOptions` and their labels from `HasLabel`. The form writes each value's serde name, such as `back_in_stock`.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/4]{meta='preview="A Newsletters checkbox list of the enum’s three options, with New arrivals and Offers checked and Back in stock unchecked."'}

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.enum_options)

### Grouped choices [#option_groups]

`option_groups` takes `(heading, options)` pairs, each group's options as `options` takes them, and shows each group under its heading after the options without one, as a [select's groups](select.md#option_groups) show. A heading is words or a catalog key, which reads in the request's locale. A value is one option across the groups, so two groups can't share one. Here the newsletters that save the customer money sit under **Savings**.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/option-groups]{meta='title="src/admin/resources/customers.rs"'}

The control draws each group as a group of checkboxes named by its heading, which a screen reader announces. A search hides a group that keeps no matching option, and **Select all** checks the options of every group.

[`option_groups` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.option_groups)

### Initial value [#default]

`default` sets the values that the Create page starts checked, and a create that leaves the field out writes them. The Edit page shows the stored values. This form starts with `NewArrivals` and `BackInStock` checked. A value that the column can't hold stops the boot, and so does one that no fixed option holds.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/5]{meta='title="src/admin/resources/customers.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default)

### Initial value from the user [#default_with]

`default_with` takes a closure over the user who opens the Create page, and returns the values to check, as `default` takes them. A create that leaves the field out checks them against the options and writes them too. A value that the column can't hold is a server error when the page opens.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default_with)

## Describing and disabling options

A description explains an option. A disabled option stays in sight, and the server refuses it.

### Option descriptions [#descriptions]

`descriptions` puts a line of text under the label of each option that it names. `Newsletter::descriptions()`, from `#[derive(HasDescription)]`, gives one for each value. The call may come before or after the options. A value that no option holds stops the boot:

```text
CustomerResource: `newsletters` gives a description to `weekly`, which none of its options holds: add the option, or drop the value
```

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/6]{meta='preview="A Newsletters checkbox list with a line of description under each of New arrivals, Offers and Back in stock."'}

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.descriptions)

### Unavailable choices [#disabled_options_with]

`disabled_options_with` receives each option's value as a `&str` and the request's [`Offer`](https://docs.rs/halogen/latest/halogen/form/struct.Offer.html), and disables the options that it holds for. Stock alerts stay in sight, since the store sets them up from a customer's wishlist. The closure checks the serde name `back_in_stock` and reads nothing of the request, so it takes `_` for the offer.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/7]{meta='preview="A Newsletters checkbox list with New arrivals and Offers checked and the Back in stock box greyed out and disabled."'}

The panel asks the closure on each request: for the page's schema, with the user who opens the page, and for the save, with the user who saves. `offer.user::<User>()` gives the user, `None` when the panel's users aren't `User`s, and `offer.locale()` the request's locale, so `|value, offer| value == "offers" && !offer.user::<User>().is_some_and(User::is_admin)` keeps the offers newsletter for the admins. A disabled option shows its state, checked or not, and the user can't change it. The server refuses a save that checks it with **The selected newsletters is invalid.**

A form's schema built without a request, as `Form::to_schema` builds it in a test, holds no disabled option. A [relationship's](#checkboxlistbelongs_to_many) or a [related value's](#checkboxlistrelated) list disables none with `disabled_options_with`, and the panel fails to boot on one that calls it.

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.disabled_options_with)

## Counting

The counts bound what the user checks. The processing limit bounds what the server reads.

The server refuses a value outside the enabled options with **The selected newsletters is invalid.** An empty list passes, so add `required` when the user must check at least one box.

### Minimum count [#min_items]

`min_items` requires at least that many checked options once any is checked.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.min_items)

### Maximum count [#max_items]

`max_items` refuses a longer list. This field takes two newsletters at most. Once two are checked, the control disables the other boxes.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/8]{meta='preview="A Newsletters checkbox list with New arrivals and Offers checked and Back in stock greyed out, since two is the most it takes."'}

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items)

### Processing limit [#max_items_for_processing]

`max_items_for_processing` caps how many values a request may carry, 500 by default. A longer list answers `422` with **The newsletters field has more than 500 items.** before Halogen reads any value.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

`without_max_items_for_processing` removes the cap. Keep one where a request must bound its work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.without_max_items_for_processing)

## Layout

The space and the search fit the number of options.

### Option columns [#columns]

`columns` takes a number or a `Responsive`. A number lays the options out in as many of its columns as the container fits at 14rem each. This `Responsive` starts in one column and switches to three from `ContainerSize::Md`. Each group lays its options out in the same columns.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/9]{meta='preview="A Newsletters checkbox list laid out in three columns, with New arrivals and Offers checked and Back in stock unchecked."'}

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.columns)

### Column filling order [#grid_direction]

The options fill the columns across, row by row. `GridDirection::Column` fills them down, column by column.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.grid_direction)

### Search input [#searchable]

`searchable` adds a search input above the options, which then shows those whose label holds what the user types, whatever the case. A search that matches none shows **No options match.**

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.searchable)

### Selecting all choices [#bulk_toggleable]

`bulk_toggleable` adds **Select all**, which checks every enabled option that the search shows, and **Deselect all** once they are all checked. A disabled option keeps its state through both. A field with `max_items` doesn't offer it.

[`bulk_toggleable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.bulk_toggleable)

## Many-to-many records [#checkboxlistbelongs_to_many]

`CheckboxList::belongs_to_many` checks records of a related model through a `#[belongs_to_many]` relation, such as `Product::tags`, labelled by a text column of that model. It shows the first 50 records by title, within the scope of the related model's resource in the panel. A save syncs the relation's join rows to the checked records in the save's transaction, as a [`Select::belongs_to_many`](relationship-select.md#selectbelongs_to_many) does. A checked record that the user can't see stays in the list.

The product form below shows the tags in three columns under a search input.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/10]{meta='preview="A Tags checkbox list in three columns under a search box, with Wireless, Noise cancelling, Bestseller and Travel checked for the headphones."'}

The search filters the loaded records in the browser, while a relationship select searches the database past those 50. A title column that isn't text doesn't compile. `options` and `disabled_options_with` panic on such a list, so the panel fails to boot.

[`CheckboxList::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.belongs_to_many)

## Options of a related value [#checkboxlistrelated]

`CheckboxList::related` checks the options of a [related value](../../extending/custom-components.md#keep-a-related-value-in-your-own-tables), which keeps the field's value in rows of your own and gives its options for each record and request, such as the abilities that a role may hold, grouped by what they guard and disabled where the editor lacks them. It takes the field's name, which no column of the model and no other field may have, and the value, a `RelatedValue<M>` whose `Value` is a list, such as `Vec<String>`, and whose `OPTIONS` is `true`.

`options` takes the record that the page shows, `None` on create, and the request's `Offer`, and returns [`RelatedOptions`](https://docs.rs/halogen/latest/halogen/form/struct.RelatedOptions.html): options without a heading, then groups under theirs, in the order given. Each option is a `(value, label)` pair or a `RelatedOption`, whose `description` puts a line under its label and whose `disabled` keeps the user from changing it. Labels and headings are words in `offer.locale()`. Here the field `tag_slugs` keeps a product's tags by slug in its `product_tag` rows, the rows of its `tags` relation, and only an admin puts a product on sale.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/related]{meta='title="src/admin/resources/products.rs"'}

The page loads the options from the field's options route, `GET {resource}/fields/{name}/options?record={key}`, with no `record` on the Create page, and draws them as the list's own. The route answers a user who sees the field and whom the resource's policy lets list or create its records, and with a record, view or edit that record. A record outside the user's scope is a `404`, and a record that they may neither view nor edit a `403`. The View page shows the list with its boxes disabled. A value that the record holds and that no option shows stays checked.

`load` reads the value, and `check` and `save` write it in the save's transaction, as for a [`CustomField::related`](../../extending/custom-components.md#give-a-field-a-column-and-an-entry-the-value) field. Before `check`, the save refuses a value that is neither an option nor held by the record, and a disabled option that the record doesn't hold, with **The selected tag slugs is invalid.** A value that leaves out a disabled option that the record holds reaches `check` and `save` as sent, so the value decides whether to keep it. A save that fails after `save` wrote its rows rolls them back with the record.

The options come from the value alone, so `options`, `enum_options`, `option_groups`, `descriptions` and `disabled_options_with` panic on such a list, and so does `related` over a value whose `OPTIONS` is `false`, so the panel fails to boot. `columns`, `searchable`, `bulk_toggleable` and the counts work as on any list.

[`CheckboxList::related` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.related)

## Testing

With the newsletters on `CustomerResource`, this [test](../testing/forms.md) creates a customer as a staff member, with `Newsletter::Offers` checked. The create goes on to the created record's Edit page. The test then finds the customer by email and checks that its JSON list holds that newsletter alone.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/checkbox_list.rs#forms/checkbox-list/11]{meta='title="tests/customers.rs"'}

A related value's options are JSON from the field's options route, which a test reads with `app.get(..).acting_as(&user)`, and its save is an update of the record, as `update_raw` sends it.

## See also

- How-to: [Keep a related value in your own tables](../../extending/custom-components.md#keep-a-related-value-in-your-own-tables)
- Reference: [Field basics](field-basics.md)
- Reference: [Relationship selects](relationship-select.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
