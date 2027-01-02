# Checkbox List

Let your team check several options from a list that is always in view.

## Introduction

A checkbox list shows every option at once and lets your team check several. You may pass the options to the `options` method:

```rs title="src/admin/resources/customers.rs" preview="A Newsletters list with What’s new this week and Sales and coupons, both checked."
use halogen::form::{CheckboxList, Form};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy, Newsletter};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([CheckboxList::new(Customer::newsletters).options([
            (Newsletter::NewArrivals, "What's new this week"),
            (Newsletter::Offers, "Sales and coupons"),
        ])])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name)])
    }
}
```

The values of the checked boxes are saved as a list. The column must be able to hold one, such as `Json<Vec<String>>`. When the form is submitted, the server checks that each value is one of the options.

If you have many options, a [select](select.md#selecting-multiple-options) takes less space. If your team should choose only one, use a [radio](radio.md).

Like every field, a checkbox list also has methods such as `label` and `required`. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your options are an enum, you don't need to write the labels again. The `enum_options` method offers every variant with its label:

```rs title="src/admin/resources/customers.rs" preview="A Newsletters list with New arrivals and Offers checked, and Back in stock not."
CheckboxList::new(Customer::newsletters).enum_options(),
```

The options appear in the order of the variants in your enum. The [enums page](../resources/enums.md) shows how to write the labels.

### Grouping options

You may put related options under a heading using the `option_groups` method:

```rs title="src/admin/resources/customers.rs" preview="New arrivals and Back in stock under a Products heading, then Offers under a Savings heading."
CheckboxList::new(Customer::newsletters).option_groups([
    (
        "Products",
        vec![
            (Newsletter::NewArrivals, "New arrivals"),
            (Newsletter::BackInStock, "Back in stock"),
        ],
    ),
    ("Savings", vec![(Newsletter::Offers, "Offers")]),
]),
```

Each group is a pair of its heading and its options.

You may also add options without a heading using `options`. They come before the groups. A value may only appear once, even in different groups.

## Setting the default options

You may check some options in advance on the create page using the `default` method:

```rs title="src/admin/resources/customers.rs" preview="A Newsletters list with New arrivals and Back in stock checked, and Offers not."
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .default([Newsletter::NewArrivals, Newsletter::BackInStock]),
```

If the default depends on who is creating the record, pass a function to `default_with`. In this example, "New arrivals" is checked when staff add a customer, and nothing is checked when an admin adds one:

```rs title="src/admin/resources/customers.rs"
// The staff sign a customer up for the new arrivals at the counter.
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .default_with(async |user: &User| {
        Ok(if user.is_admin() {
            vec![]
        } else {
            vec![Newsletter::NewArrivals]
        })
    }),
```

A default never changes a record that already exists.

## Selecting all options at once

If your team often checks every option, you may add a "Select all" link using the `bulk_toggleable` method:

```rs title="src/admin/resources/customers.rs" preview="A Newsletters list with a Select all link above its three options."
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .bulk_toggleable(),
```

If the options are in [groups](#grouping-options), each heading has a link of its own, which only changes the options under it.

Once every option is checked, a link reads "Deselect all". It never changes a disabled option. While someone searches the list, it only changes the options they see.

The links don't appear when the list has a [maximum](#limiting-the-number-of-options).

## Limiting the number of options

You may set how many options your team may check using the `max_items` method. Once they reach the limit, the other boxes are disabled:

```rs title="src/admin/resources/customers.rs" preview="A Newsletters list with two options checked and the third faded, since two is the limit."
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .max_items(2),
```

To set the lowest number, use the `min_items` method:

```rs title="src/admin/resources/customers.rs"
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .min_items(2),
```

If nothing is checked, the form sends an empty list, and the server refuses it when there is a minimum. The minimum is only skipped when a request leaves the field out or sends `null`.

### Limiting the size of a request

By default, the server refuses a request with more than 500 values for the field. You may change this number using the `max_items_for_processing` method:

```rs title="src/admin/resources/customers.rs"
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .max_items_for_processing(1000),
```

## Disabling options

Sometimes you want to show an option without letting anyone check it. You may do this using the `disabled_options_with` method:

```rs title="src/admin/resources/customers.rs" preview="A Newsletters list with the Back in stock box faded, since it is disabled."
// Back-in-stock emails follow a customer's wishlist, which the store sets up.
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .disabled_options_with(|newsletter, _| newsletter == "back_in_stock"),
```

The server refuses a disabled option too.

Your function runs for each request. Its second argument gives you the user and their language, so you may disable an option for some people only.

## Adding descriptions

If a label isn't enough, you may show a line of text under each option using the `descriptions` method:

```rs title="src/admin/resources/customers.rs" preview="A Newsletters list with a line of text under each newsletter."
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .descriptions(Newsletter::descriptions()),
```

## Drawing the options as cards

You may give each option a card of its own using the `cards` method. The `enum_icons` method adds an icon to each card:

```rs title="src/admin/resources/customers.rs" preview="Three newsletters as cards, each with an icon and a description. New arrivals and Offers are checked."
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .descriptions(Newsletter::descriptions())
    .cards()
    .enum_icons(),
```

A click anywhere on a card checks its option or clears it.

The [enums page](../resources/enums.md#choosing-the-icons) shows how to give each variant an icon. If your options aren't an enum, pass pairs to the `icons` method instead. Only cards show an icon.

## Arranging the options in columns

By default, the options are stacked. You may split them into columns using the `columns` method:

```rs title="src/admin/resources/customers.rs" preview="New arrivals and Offers side by side, with Back in stock on the next row."
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .columns(2),
```

If the form is too narrow, the list shows fewer columns.

### Changing the columns with the width

To choose the number of columns for each width yourself, pass a `Responsive` value. This list has one column, and three once the space around it is at least `Md` wide:

```rs title="src/admin/resources/customers.rs" preview="The three newsletters side by side in one row."
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .columns(Responsive::new(1).from(ContainerSize::Md, 3)),
```

The layout page lists [how wide each size is](layout.md#container-sizes).

### Filling the columns from top to bottom

By default, the options fill each row before the next. You may fill the first column before the second using the `grid_direction` method:

```rs title="src/admin/resources/customers.rs" preview="New arrivals above Offers in the first column, with Back in stock in the second."
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .columns(2)
    .grid_direction(GridDirection::Column),
```

## Choosing related records

If your options are records in a many-to-many relationship, you may show a checkbox for each one. Pass the relationship and the column to show as the label to `CheckboxList::belongs_to_many`. This example also has a search box, which you add using the `searchable` method:

```rs title="src/admin/resources/products.rs" preview="Six tags in columns under a search box, with Wireless, Noise cancelling, Bestseller and Travel checked."
CheckboxList::belongs_to_many(Product::tags, Tag::name)
    .columns(3)
    .searchable(),
```

When the form is saved, Halogen adds and removes rows in the join table to match the checked boxes. The related model needs a resource in the same panel, and the list offers the records of that resource.

The search looks at the labels, the descriptions and the headings, in the browser. It ignores case and accents, and each word may match a different one: "create posts" finds "Create" under the heading "Posts". You may add it to any checkbox list.

:::warning
The list shows the first 50 records, in the order of their labels. You may change this number using the `options_limit` method. For a long list, use a [relationship select](relationship-select.md#many-to-many-relationships), which searches all of them.
:::

You can't add your own options to a list of related records, or disable some of them.

## Loading and saving the options yourself

Sometimes neither a column nor a relationship holds the checked values. For example, another package may keep them in a table of its own. You may then write a [related value](../customization/custom-components.md), which loads the options and saves the choice.

Implement `RelatedValue` for your type, set `OPTIONS` to `true` and return the options from its `options` method. Then pass a name and your type to `CheckboxList::related`:

```rs title="src/admin/resources/products.rs"
use halogen::form::{
    Change, CheckboxList, Form, Offer, Read, RelatedOption, RelatedOptions,
    RelatedValue, Save, TextInput,
};

use crate::models::{Product, Tag, User};

/// A product's tags by slug, which its `product_tag` rows hold. Only an admin adds
/// the On sale tag.
pub struct TagSlugs;

impl RelatedValue<Product> for TagSlugs {
    type Value = Vec<String>;

    const OPTIONS: bool = true;

    async fn load(
        &self,
        products: &[&Product],
        _read: &Read,
    ) -> laravel::Result<Vec<Vec<String>>> {
        let mut slugs = Vec::with_capacity(products.len());
        for product in products {
            let tags = product.tags().query().get().await?;
            slugs.push(tags.into_iter().map(|tag| tag.slug).collect());
        }
        Ok(slugs)
    }

    async fn options(
        &self,
        _product: Option<&Product>,
        offer: &Offer<'_>,
    ) -> laravel::Result<RelatedOptions> {
        let admin = offer.user::<User>().is_some_and(User::is_admin);
        let tags = Tag::query().order_by(Tag::name.asc()).get().await?;
        let options = tags.into_iter().map(|tag| {
            let option = RelatedOption::new(&tag.slug, tag.name);
            if tag.slug == "sale" && !admin {
                option
                    .description("Only an admin adds this tag.")
                    .disabled()
            } else {
                option
            }
        });
        Ok(RelatedOptions::new().options(options))
    }

    async fn save(
        &self,
        product: &Product,
        slugs: Vec<String>,
        _save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        let tags = Tag::query().filter(Tag::slug.is_in(slugs)).get().await?;
        let keys: Vec<i64> = tags.iter().map(|tag| tag.id).collect();
        product.tags().sync(keys).await?;
        Ok(None)
    }
}

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name).required(),
        CheckboxList::related("tag_slugs", TagSlugs)
            .columns(3)
            .searchable(),
    ))
}
```

The `load` method returns the saved values of each record, and `save` receives the values that your team checked. Halogen saves them in the same transaction as the record, so a failure undoes both.

The options may differ for each record and user. In this example, only an admin can add the "On sale" tag.

Build the list with `RelatedOptions::new`. Add options with its `options` method, and options under a heading with `group`. Each one is a `RelatedOption::new` with a value and a label. You may add a line of text with `description`, or stop anyone from checking it with `disabled`.

Nobody can add a value that is disabled or that you don't offer, but a record that already holds it may keep it. The server checks this first, then calls the `check` method of your type, if you wrote one.

These lists take their options from your type alone, so methods such as `options`, `option_groups`, `descriptions`, `icons` and `disabled_options_with` don't apply to them.

## Available methods

A checkbox list also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `options`, `enum_options`, `option_groups` | Supply value and label pairs, enum choices or named groups. |
| Starting options | `default`, `default_with` | Check options in advance on the create page. |
| Bulk selection | `bulk_toggleable` | Add a link that checks or clears every option. |
| Count | `min_items`, `max_items` | Bound the number of checked options. |
| Related records | `options_limit` | Change how many related records the list shows. |
| Request limit | `max_items_for_processing` | Change the 500-value processing limit. |
| Unavailable choices | `disabled_options_with` | Show options that nobody can check or save. |
| Details | `descriptions` | Explain each option under its label. |
| Cards | `cards` | Draw each option as a card. |
| Icons | `icons`, `enum_icons` | Show an icon on each card. |
| Columns | `columns` | Split the options into columns. |
| Fill direction | `grid_direction` | Fill the columns across or down. |
| Search | `searchable` | Filter the options by their label, description and heading. |
| Related records | `CheckboxList::belongs_to_many` | Save the choice through a join table. |
| Custom storage | `CheckboxList::related` | Load the options and save the choice in your own code. |
