# Select

Let your team choose one or more options from a list.

## Introduction

A select lets your team choose from a list of options. You may pass the options to the `options` method:

```rs title="src/admin/resources/orders.rs" preview="An open Status select offering Waiting for payment, Being packed and With the carrier, which is chosen."
use halogen::form::{Form, Select};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([Select::new(Order::status).options([
            (OrderStatus::Pending, "Waiting for payment"),
            (OrderStatus::Processing, "Being packed"),
            (OrderStatus::Shipped, "With the carrier"),
        ])])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

Each option has a value and a label. Your team sees the label, and only the value is saved, so you may change a label later without updating your records.

You don't need to write a validation rule for the options. When the form is submitted, the server checks that the value is one of them.

Like every field, a select also has methods such as `label`, `required` and `helper_text`. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your column is an enum, you don't need to list its cases again. The `enum_options` method reads their labels for you:

```rs preview="An open Status select offering the five order statuses, with Shipped chosen."
Select::new(Order::status).enum_options(),
```

The options appear in the order you declare the variants. The [enums page](../resources/enums.md) shows how to write the labels.

### Grouping options

If the list is long, you may put related options under a heading using the `option_groups` method:

```rs title="src/admin/resources/customers.rs" preview="An open Country select with Canada and United States under North America, and France and Germany under Europe."
Select::new(Customer::country).option_groups([
    (
        "North America",
        vec![("Canada", "Canada"), ("United States", "United States")],
    ),
    ("Europe", vec![("France", "France"), ("Germany", "Germany")]),
]),
```

A value may only appear once, even in different groups.

### Boolean options

For a boolean column, the `boolean` method offers "Yes" and "No":

```rs preview="An open Featured select offering Yes, which is chosen, and No."
Select::new(Product::featured).boolean(),
```

For other words, such as "Open" and "Closed", pass `true` and `false` to the `options` method with your own labels.

### Countries, currencies, languages and time zones

Halogen includes these lists, so you don't have to write them yourself. A country select saves a two-letter code, such as `VN`, and shows the country's name in the user's language:

```rs preview="An open Country select with a search field, listing every country from Afghanistan on."
Select::country(Customer::country).required(),
```

A time zone is saved by its name, such as `Asia/Ho_Chi_Minh`:

```rs
Select::time_zone(User::timezone),
```

For a currency, use `Select::currency`, which saves a code such as `VND`. For a language, use `Select::language`, which saves a tag such as `vi`.

All four lists have a search box. To move the options your team uses most to the top, use the `preferred` method:

```rs preview="An open Country select with United States and United Kingdom above the other countries."
Select::country(Customer::country).preferred(["US", "GB"]),
```

To offer only some of them, use the `only` method. In this example, your team chooses between two languages:

```rs preview="An open Locale select offering English, which is chosen, and Spanish."
Select::language(User::locale).only(["en", "es"]),
```

## Searching options

When there are many options, you may add a search box using the `searchable` method:

```rs title="src/admin/resources/customers.rs" preview="An open Country select whose field takes text to search, offering Canada and United States."
Select::new(Customer::country)
    .options(COUNTRIES.map(|country| (country, country)))
    .searchable(),
```

The search runs in the browser, over the options that are already on the page.

### Searching on the server

If you have too many options to load at once, you may search for them on the server instead. Pass a function to `search_results_with`. It receives what the user typed and returns the options that match, so it may query your database or call another service.

You also need the `option_label_with` method, which returns the label of a value that is already saved. When someone opens a record to edit it, they haven't searched for anything yet, and the saved value has no label:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, Select};

use crate::models::Order;

/// The countries the shop ships to, by name.
const COUNTRIES: [&str; 8] = [
    "Australia",
    "Canada",
    "France",
    "Germany",
    "Japan",
    "Spain",
    "United Kingdom",
    "United States",
];

/// The first 50 countries whose name holds `search`.
async fn countries_matching(
    search: String,
) -> laravel::Result<Vec<(&'static str, &'static str)>> {
    let search = search.to_lowercase();
    Ok(COUNTRIES
        .into_iter()
        .filter(|country| country.to_lowercase().contains(&search))
        .take(50)
        .map(|country| (country, country))
        .collect())
}

/// The label of a country the shop ships to, and `None` for any other.
async fn shipping_country(country: String) -> laravel::Result<Option<String>> {
    Ok(COUNTRIES.contains(&country.as_str()).then_some(country))
}

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Select::new(Order::shipping_country)
        .search_results_with(countries_matching)
        .option_label_with(shipping_country)])
}
```

:::warning
Halogen also uses this label to validate the form. If you return a label for a value, users may save that value. Only return labels for values they are allowed to choose.
:::

If the options depend on who is searching, call `halogen::user::<User>().await?` to get the user of the request.

If your options are records of another model, use a [relationship select](relationship-select.md) instead. It searches them for you.

### Changing the search delay

Halogen waits for the user to stop typing before it searches on the server. If your search is slow or expensive, you may wait longer using the `search_debounce` method:

```rs title="src/admin/resources/orders.rs"
Select::relationship(Order::customer_id, Customer::name)
    .search_debounce(Duration::from_millis(500)),
```

## Options that depend on another field

Sometimes the options depend on another field, as the regions of a country do. You may load them using the `options_with` method:

```rs title="src/admin/resources/customers.rs" preview="A customer in the United States, with an open Region select offering California, New York and Texas."
use halogen::form::{Form, Select};

async fn regions(
    country: String,
) -> laravel::Result<Vec<(&'static str, &'static str)>> {
    Ok(match country.as_str() {
        "Canada" => vec![("ON", "Ontario"), ("QC", "Quebec")],
        "United States" => {
            vec![("CA", "California"), ("NY", "New York"), ("TX", "Texas")]
        }
        _ => vec![],
    })
}

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((
        Select::new(Customer::country)
            .options([("Canada", "Canada"), ("United States", "United States")]),
        Select::new(Customer::region).options_with(Customer::country, regions),
    ))
}
```

Until the user chooses a country, there are no regions to choose. When they change the country, Halogen loads the regions again and clears the chosen one if it isn't among them. When the form is saved, the server checks that the region belongs to the country.

To depend on several fields, pass a tuple of up to four columns. Your function receives their values in the same order:

```rs title="src/admin/resources/orders.rs"
async fn shipping_methods(
    (country, gift_wrap): (String, bool),
) -> laravel::Result<Vec<(&'static str, &'static str)>> {
    let mut methods = vec![("standard", "Standard")];
    if !gift_wrap {
        methods.push(("express", "Express"));
    }
    if country == "United States" {
        methods.push(("pickup", "Pickup"));
    }
    Ok(methods)
}

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Select::new(Order::shipping_method).options_with(
        (Order::shipping_country, Order::gift_wrap),
        shipping_methods,
    )])
}
```

### Depending on the form around an item

A select in an item of a [repeater](repeater.md) or a [builder](builder.md) may depend on a field of the form around it. Pass the column to `outer_field`. Here each address offers the cities of the customer's country:

```rs title="src/admin/resources/customers.rs"
async fn cities(
    country: String,
) -> laravel::Result<Vec<(&'static str, &'static str)>> {
    Ok(match country.as_str() {
        "Canada" => vec![("Montreal", "Montreal"), ("Toronto", "Toronto")],
        "United States" => vec![("Austin", "Austin"), ("New York", "New York")],
        _ => vec![],
    })
}

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((
        Select::new(Customer::country)
            .options([("Canada", "Canada"), ("United States", "United States")]),
        Repeater::new(Customer::addresses).schema(|address: Form<Address>| {
            address.components([Select::new(Address::city)
                .options_with(outer_field(Customer::country), cities)])
        }),
    ))
}
```

When the user changes the country, every address loads its cities again and clears a city that isn't among them. When the form is saved, the server checks each city against the country that is saved with it.

You may put `outer_field` in a tuple beside the item's own columns.

## Selecting multiple options

If your column stores a list, your team may choose several options. Use the `multiple` method:

```rs preview="An open Newsletters select with New arrivals and Offers chosen, and Back in stock not."
use halogen::form::*;

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Select::new(Customer::newsletters).enum_options().multiple()])
}
```

The column must be able to hold a list, such as `Json<Vec<String>>`.

### Limiting the number of options

You may set how many options your team must choose using `min_items`, and how many they may choose using `max_items`:

```rs title="src/admin/resources/customers.rs"
Select::new(Customer::newsletters)
    .enum_options()
    .min_items(1)
    .max_items(2),
```

### Reordering the selected options

If the order matters, use the `reorderable` method. Your team may then drag the chosen options or move them with the arrows, and the list is saved in that order:

```rs preview="A Newsletters select holding the first two choices, each with a drag handle, two arrows and a remove button."
// The customer's welcome email leads with the first newsletter.
Select::new(Customer::newsletters)
    .enum_options()
    .multiple()
    .reorderable(),
```

### Limiting the size of a request

By default, the server refuses a request with more than 500 chosen options. You may change this number using the `max_items_for_processing` method:

```rs title="src/admin/resources/customers.rs"
Select::new(Customer::newsletters)
    .enum_options()
    .multiple()
    .max_items_for_processing(20),
```

## Setting a default option

You may choose an option in advance on the create page using the `default` method:

```rs title="src/admin/resources/customers.rs"
Select::new(Customer::newsletters)
    .enum_options()
    .multiple()
    .default([Newsletter::NewArrivals]),
```

If the default depends on who is creating the record, pass a function to `default_with`. In this example, orders that an admin creates start as already paid:

```rs title="src/admin/resources/orders.rs"
// Admins enter the orders that a customer pays by invoice, already paid.
Select::new(Order::status).enum_options().default_with(
    async |user: &User| {
        Ok(if user.is_admin() {
            OrderStatus::Processing
        } else {
            OrderStatus::Pending
        })
    },
),
```

A default never changes a record that already exists.

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the `disabled_options_with` method. In this example, only the carrier marks an order as delivered:

```rs title="src/admin/resources/orders.rs" preview="An open Status select with Delivered faded, since it is disabled."
// The carrier's tracking marks an order delivered, never the team.
Select::new(Order::status)
    .enum_options()
    .disabled_options_with(|status: &str| status == "delivered"),
```

The server refuses a disabled option too.

### Preventing the same option twice in a repeater

Inside a [repeater](repeater.md), you may want each item to have a different option. The `distinct_sibling_options` method disables the options that other items have already taken:

```rs title="src/admin/resources/customers.rs" preview="Two addresses, the first labelled Home. The open select of the second has Home faded, and offers Work and Warehouse."
Repeater::new(Customer::addresses).schema(|address: Form<Address>| {
    address.components([Select::new(Address::label)
        .options([
            ("home", "Home"),
            ("work", "Work"),
            ("warehouse", "Warehouse"),
        ])
        .distinct_sibling_options()
        .required()])
}),
```

If two items are submitted with the same option anyway, the later one shows an error.

## Customizing the options

### Adding descriptions

If a label isn't enough, you may show a line of text under each option using the `descriptions` method:

```rs title="src/admin/resources/customers.rs" preview="An open Newsletters select with a line of text under each newsletter."
Select::new(Customer::newsletters)
    .enum_options()
    .descriptions(Newsletter::descriptions()),
```

### Adding icons

You may show an icon beside each option. If your [enum has icons](../resources/enums.md#choosing-the-icons), pass them to the `icons` method:

```rs title="src/admin/resources/orders.rs" preview="An open Status select with an icon before each status."
use halogen::HasIcon;
use halogen::form::*;

use crate::models::Order;
use crate::models::OrderStatus;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Select::new(Order::status)
        .enum_options()
        .icons(OrderStatus::icons())])
}
```

### Opening the list above the field

By default, the list opens below the field, or above it when there isn't enough room. To always open it above, use the `position` method:

```rs title="src/admin/resources/customers.rs"
Select::new(Customer::country)
    .options(COUNTRIES.map(|country| (country, country)))
    .position(SelectPosition::Top),
```

## Customizing the empty state

### Preventing the selection from being cleared

If your column is nullable and the field isn't required, your team may clear their choice. You may stop this using the `without_selectable_placeholder` method. They may still leave the field empty, but once they have chosen an option, they can only change it to another one:

```rs title="src/admin/resources/customers.rs" preview="An open Region select reading Choose a state, offering California, New York and Texas."
Select::new(Customer::region)
    .options([("CA", "California"), ("NY", "New York"), ("TX", "Texas")])
    .placeholder("Choose a state")
    .without_selectable_placeholder(),
```

This only changes what the form offers. If the server must refuse an empty value, use `required`.

### Changing the empty message

When a list has no options, or a search finds none, it says "No options found". You may change this text using the `empty_message` method:

```rs title="src/admin/resources/customers.rs" preview="An open Region select saying Addresses in this country have no region."
Select::new(Customer::region)
    .options_with(Customer::country, regions)
    .empty_message("Addresses in this country have no region."),
```

A good message says what to do next. This one sends your team to the page where they can add the missing customer:

```rs title="src/admin/resources/orders.rs"
Select::relationship(Order::customer_id, Customer::name).empty_message(
    "No customer by that name. Add them from Customers first.",
),
```

To change the text of every select in the panel, [change the panel's own text](../panels/languages.md#reword-english-messages) instead.

## Adding text or an icon beside the field

You may show text before the field using `prefix` and after it using `suffix`. The text isn't saved with the value:

```rs preview="A Discount select on 10 with a % off add-on after it."
Select::new(Customer::discount)
    .options([(0, "0"), (5, "5"), (10, "10"), (15, "15")])
    .suffix("% off"),
```

To show an icon instead, use `prefix_icon` or `suffix_icon`:

```rs preview="A Status select showing Shipped with a truck icon before the control."
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Select::new(Order::status)
        .enum_options()
        .prefix_icon(halogen::Icon::Truck)])
}
```

## Available methods

A select also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `options`, `enum_options`, `option_groups` | Supply value and label pairs, enum choices or named groups. |
| Yes and no | `boolean` | Offer both states of a boolean. |
| Dependent choices | `options_with` | Reload from [other fields](conditional-fields.md#dependent-options). |
| Server search | `search_results_with`, `option_label_with` | Find matches and resolve stored values. |
| Standard codes | `Select::time_zone`, `Select::country`, `Select::currency`, `Select::language` | Offer time zones, countries, currencies or languages. |
| Code lists | `only`, `preferred` | Restrict accepted codes or put favourites first. |
| List column | `multiple`, `min_items`, `max_items` | Declare multiple selection explicitly and bound the count. |
| Order | `reorderable` | Save the order the user chooses. |
| Request limit | `max_items_for_processing` | Change the 500-value processing limit. |
| Repeater | `distinct_sibling_options` | Disable choices taken by siblings and reject duplicates. |
| Search | `searchable`, `search_debounce` | Filter labels or set the delay before a search. |
| Details | `descriptions`, `icons` | Explain or illustrate choices. |
| Unavailable choices | `disabled_options_with` | Show options the user can't select or save. |
| Empty message | `empty_message` | Set the text shown when there is nothing to choose. |
| Clearing | `without_selectable_placeholder` | Remove the empty choice and clear button. |
| Menu | `position` | Choose the opening side. |
| Affixes | `prefix`, `suffix`, `prefix_icon`, `suffix_icon` | Put text or icons beside the control. |
