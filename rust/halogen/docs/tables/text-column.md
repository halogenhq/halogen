# Text Column

Show text, badges, prices, dates and lists, with a description or an action for each row.

## Introduction

A text column shows a value from each record. For example, to show the order number, pass it to `TextColumn::new`:

```rs title="src/admin/resources/orders.rs" preview="A Number column with orders 10263, 10264 and 10265."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

You may change how the value looks without changing what you store. For example, a status can appear as a badge and a total as an amount in dollars.

For headings, visibility and links, see [columns](columns.md). You may also show [related or calculated values](relationship-columns.md) and [summarize a column](summaries.md) below the table.

## Adding a second line

You may show another field below the value using `description`. Here, the shipping country appears below the order number:

```rs preview="A Number column with each order number over its shipping country in muted text, such as 10263 over United States."
TextColumn::new(Order::number).description(Order::shipping_country),
```

If a user can't see that field, Halogen leaves out the description.

Sometimes the second line depends on several fields. In that case, pass a function to `description_with`. It runs on the server for each record, like every function you pass to a column. In this example, the destination appears only after the order has shipped:

```rs preview="Order 10263 with Shipped to United States below it and 10264 without a second line."
TextColumn::new(Order::number).description_with(|order: &Order| {
    order
        .shipped_at
        .map(|_| format!("Shipped to {}", order.shipping_country))
}),
```

## Adding text before or after a value

You may put a number sign before each order number using `prefix`:

```rs preview="A Number column with each order number after a # prefix: #10263, #10264 and #10265."
TextColumn::new(Order::number).prefix("#"),
```

To put the unit after a quantity, use `suffix`:

```rs preview="Aria Wireless Headphones with 25 units and Pulse Sport Earbuds with 64 units in the Stock column."
TextColumn::new(Product::stock).numeric(0).suffix(" units"),
```

## Showing a missing value

By default, an empty cell shows a dash. You may explain why a date is missing using `placeholder`:

```rs preview="A Shipped at column with Nov 15, 2026, 4:05 PM for order 10263 and Not shipped in muted text for the others."
TextColumn::new(Order::shipped_at)
    .date_time()
    .placeholder("Not shipped"),
```

A placeholder appears in muted text. If the column should format a fallback just like any other value, pass it to `default` instead:

```rs preview="A Phone column with +1 415 555 0142 for the first customer and Not given for the second, who has none."
TextColumn::new(Customer::phone).default(String::from("Not given")),
```

For example, a default of zero in a dollar column appears as **$0.00**. Neither method writes to the record.

## Showing badges and labels

You may put a value in a badge using `badge`:

```rs preview="A Status column with active in a gray badge for both products."
TextColumn::new(Product::status).badge(),
```

By default, badges are gray. To choose one color for the whole column, use `color`:

```rs preview="A Country column with United States and United Kingdom in blue badges."
use halogen::Color;
use halogen::table::*;

use crate::models::*;

pub fn table(table: Table<Customer>) -> Table<Customer> {
    table.columns([TextColumn::new(Customer::country)
        .badge()
        .color(Color::Info)])
}
```

If your team knows a value by another name, pass the stored value and its label to `labels`:

```rs preview="A Featured column reading Featured for the headphones and Not featured for the earbuds."
TextColumn::new(Product::featured)
    .labels([(true, "Featured"), (false, "Not featured")]),
```

You may also give each value its own color using `colors`. If the column holds an [enum](../resources/enums.md), each value may bring both its label and its color:

```rs preview="A Status column of badges with the statuses’ labels and colors: Shipped in the primary color, Processing in blue and Pending in amber."
use halogen::table::*;

use crate::models::*;

pub fn table(table: Table<Order>) -> Table<Order> {
    table.columns([TextColumn::new(Order::status)
        .badge()
        .enum_labels()
        .enum_colors()])
}
```

The `enum_labels` and `enum_colors` methods read them from the enum. For a single value, pass a pair such as `(OrderStatus::Pending, Color::Warning)` to `colors`.

A value without a color uses the column's color.

If the color depends on more than the value, return it from `color_with`, which receives the whole record. In this example, zero appears in red and quantities from one to nine appear in amber:

```rs preview="Three products with a stock of 0 in red, 7 in amber and 64 in the usual text color."
use halogen::Color;
use halogen::table::*;

use crate::models::*;

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns((
        TextColumn::new(Product::name),
        TextColumn::new(Product::stock)
            .numeric(0)
            .color_with(|product: &Product| match product.stock {
                0 => Some(Color::Danger),
                1..10 => Some(Color::Warning),
                _ => None,
            }),
    ))
}
```

## Showing a person's avatar

If a column names a person, you may show their initials before the name using `avatar`:

```rs preview="A Name column with the initials EC before Ethan Carter and PT before Poppy Turner."
TextColumn::new(Customer::name).avatar(),
```

Halogen picks the avatar's color from the name, so a person has the same color everywhere in the panel. On a card, the avatar takes the place of the column's label.

## Adding an icon

You may put an icon before each value using `icon`:

```rs preview="A Shipping country column with a map pin before United States, United Kingdom and France."
use halogen::Icon;
use halogen::table::*;

use crate::models::*;

pub fn table(table: Table<Order>) -> Table<Order> {
    table.columns([TextColumn::new(Order::shipping_country).icon(Icon::MapPin)])
}
```

To give each value an icon of its own, use `icons`. The icon goes inside the value's badge, or before the text when there is no badge:

```rs preview="A Status column of gray badges: a truck in Shipped, a package in Processing and a clock in Pending."
use halogen::table::*;

use crate::models::*;

pub fn table(table: Table<Order>) -> Table<Order> {
    table.columns([TextColumn::new(Order::status)
        .badge()
        .enum_labels()
        .enum_icons()])
}
```

The `enum_icons` method reads [the icons of the enum](../resources/enums.md#choosing-the-icons). For a single value, pass a pair such as `(OrderStatus::Shipped, Icon::Truck)` to `icons`.

A value without an icon shows the column's icon if it has one. In a list of badges, each badge has its own icon. A list shown as text has the column's icon only.

If the icon depends on the whole record, return it from `icon_with`. In this example, a speech bubble marks an open order that has a note:

```rs preview="A Number column with a speech bubble before 10263 and none before 10264."
use halogen::Icon;
use halogen::table::*;

use crate::models::*;

pub fn table(table: Table<Order>) -> Table<Order> {
    table.columns([TextColumn::new(Order::number).icon_with(|order: &Order| {
        (order.status.is_open() && order.notes.is_some())
            .then_some(Icon::MessageSquare)
    })])
}
```

To show the icon on its own, use an [icon column](icon-column.md).

## Formatting numbers and prices

You may group the digits of a number and align it at the end of the cell using `numeric`. Pass the number of decimal places to show:

```rs preview="Two products with the whole numbers 25 and 64 aligned at the end of the Stock column."
TextColumn::new(Product::stock).numeric(0),
```

For money, pass a three-letter ISO 4217 currency code to `money`:

```rs preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."
TextColumn::new(Product::price).money("USD"),
```

If your records are in several currencies, pass a function to `money_with` and return the code for each one. If your model keeps the code in a column, return that column. Here, an order is charged in the currency of the country it ships to:

```rs preview="A Total column with each order in its own currency: $378.00, £129.00 and €64.50."
TextColumn::new(Order::total).money_with(|order: &Order| {
    match order.shipping_country.as_str() {
        "United Kingdom" => "GBP".to_owned(),
        "France" => "EUR".to_owned(),
        _ => "USD".to_owned(),
    }
}),
```

If the function returns `None`, the amount uses the currency you passed to `money`. Without one, it shows as a plain number. An [export](../resources/exporting.md) writes the code after the amount, such as `129.00 GBP`.

A [summary](summaries.md#showing-a-sum-or-an-average) can't add up amounts in several currencies, so the column takes no sum, average or range. You may still count the records.

By default, Halogen uses the currency's decimal places. A price in yen or dong has none. To show prices in whole dollars, pass zero to `numeric`:

```rs preview="A Price column showing $249 and $129 without cents."
use halogen::table::{Table, TextColumn};

use crate::models::Product;

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns((
        TextColumn::new(Product::name),
        TextColumn::new(Product::price).money("USD").numeric(0),
    ))
}
```

### Changing the unit

You may divide the number before Halogen formats it using `divide_by`. Here, the shop counts units by the dozen:

```rs preview="A Stock column counted in dozens: 2.1 dozen for the headphones and 5.3 dozen for the earbuds."
TextColumn::new(Product::stock)
    .numeric(1)
    .divide_by(12)
    .suffix(" dozen"),
```

The divisor must be greater than zero.

Payment providers often send amounts in cents, or in the smallest unit of another currency. If your column stores them that way, add `minor_units` after the currency. Each amount is divided by its own currency's unit, so `500` is $5.00 in dollars and ¥500 in yen. Halogen takes the units from ISO 4217. An amount without a currency shows as it is stored. This replaces the divisor, so a column can't have both.

To shorten large numbers, use `compact`:

```rs preview="A Stock column with 12,000 and 25,000 shortened to 12K and 25K."
TextColumn::new(Product::stock).numeric(0).compact(),
```

### Choosing a locale

By default, numbers follow the panel's locale. To use a different format, pass a BCP 47 language tag to `locale`. Here, the totals are in euros and use German punctuation:

```rs preview="Three orders with their totals in euros written the German way: 378,00 €, 129,00 € and 64,50 €."
TextColumn::new(Order::total).money("EUR").locale("de-DE"),
```

A currency or a locale only changes how the number looks. Halogen doesn't convert the amount.

## Formatting dates and times

To show the date a customer joined, use `date`:

```rs preview="A Customer since column with each customer’s join date, Nov 3, 2025 and Nov 18, 2025."
TextColumn::new(Customer::created_at)
    .label("Customer since")
    .date(),
```

If the time matters too, use `date_time`:

```rs preview="A Placed at column with each order’s date and time, from Nov 14, 2026, 9:30 AM to Nov 21, 2026, 8:47 AM."
TextColumn::new(Order::placed_at).date_time(),
```

To show only the time, use `time`:

```rs preview="A Placed at column with the times alone: 9:30 AM, 2:12 PM and 8:47 AM."
TextColumn::new(Order::placed_at).time(),
```

The field must hold the right kind of value. For example, an order number is a string, so you can't format it as a date and time:

```rust,compile_fail title="src/admin/resources/orders.rs"
use halogen::table::{Table, TextColumn};

use crate::models::Order;

fn table(table: Table<Order>) -> Table<Order> {
    table.columns([TextColumn::new(Order::number).date_time()])
}
```

The compiler reports:

```text
error[E0277]: a date component can't show a column of type `String`
```

Keep the number as text and use `Order::placed_at` for the date.

### Choosing how much detail to show

By default, dates use the medium style and times use the short style. To spell out the month, pass the long style to `date_style`:

```rs preview="A Placed at column with the dates written out: November 14, 2026, November 20, 2026 and November 21, 2026."
TextColumn::new(Order::placed_at)
    .date()
    .date_style(DateStyle::Long),
```

To include seconds, pass the medium style to `time_style`:

```rs preview="A Placed at column with dates and times to the second, such as Nov 14, 2026, 9:30:00 AM."
TextColumn::new(Order::placed_at)
    .date_time()
    .time_style(DateStyle::Medium),
```

### Showing how long ago something happened

When your team checks a queue, the age of an order may matter more than the date. To show a relative time such as **3 days ago**, use `since`. If the moment is more than 30 days away, the column shows its day, such as **Nov 11**, and adds the year if it isn't this one:

```rs preview="A Placed at column that tells when each of three orders was placed."
TextColumn::new(Order::placed_at).since(),
```

### Showing another format on hover

You may show a second format when someone hovers over the cell or focuses it. For example, use `date_tooltip` to pair a relative time with the date:

```rs
TextColumn::new(Order::placed_at).since().date_tooltip(),
```

To include the exact time as well, use `date_time_tooltip`:

```rs
TextColumn::new(Order::placed_at)
    .since()
    .date_time_tooltip(),
```

If the cell already shows the date, use `time_tooltip` to show the time on hover:

```rs
TextColumn::new(Order::placed_at).date().time_tooltip(),
```

Or show the exact date and time in the cell, and use `since_tooltip` for the relative time:

```rs
TextColumn::new(Order::placed_at)
    .date_time()
    .since_tooltip(),
```

### Choosing a time zone

By default, timestamps use the panel's [time zone](../panels/languages.md#time-zones), which is UTC unless you change it. If your team ships from one warehouse, you may prefer its local time for one column. Pass an IANA time zone name to `timezone`:

```rs preview="A Shipped at column with 10263’s shipping time in Berlin, Nov 15, 2026, 5:05 PM, and dashes for the orders not shipped."
TextColumn::new(Order::shipped_at)
    .date_time()
    .timezone("Europe/Berlin"),
```

A calendar date or a time of day has no time zone to convert, so Halogen rejects a time zone on either kind of field.

## Showing phone numbers

If your team enters phone numbers with a [phone input](../forms/phone-input.md), use `phone` to group the digits and to call the number with a click:

```rs preview="A Phone column with +1 415 555 0142 and +44 20 7946 0018 as links."
TextColumn::new(Customer::phone).phone(PhoneFormat::International),
```

The `PhoneFormat::National` format leaves out the calling code, as in `(415) 555-0142`. If the cell has a link, an action or a tooltip of its own, it keeps that in place of the call. Text that isn't a phone number stays as it is.

## Showing names in place of codes

If you store a two-letter country code such as `US`, you may show the country's name in the viewer's language using `country_name`:

```rs preview="A Country column with United States and United Kingdom for the stored codes US and GB."
TextColumn::new(Customer::country).country_name(),
```

For a currency code such as `USD`, `currency_name` shows the currency's name and code:

```rs preview="An order currency shown as US Dollar (USD)."
TextColumn::computed("currency", |_: &Order| String::from("USD"))
    .currency_name(),
```

You may also show the name of a language using `language_name` and a time zone with its UTC offset using `time_zone_name`:

```rs preview="Spanish and Vietnamese beside the time zones for Madrid and Ho Chi Minh City with their offsets."
TextColumn::new(User::locale).language_name(),
TextColumn::new(User::timezone).time_zone_name(),
```

If the browser doesn't recognize a code, the cell shows the stored value.

## Fitting long text

By default, text stays on one line. You may limit a note to its first 60 characters using `limit`:

```rs preview="A delivery note cut short after 60 characters and a shorter note shown in full."
TextColumn::new(Order::notes).limit(60),
```

To cut it at the end of a word, use `words` instead. In both cases, hovering over the text shows the full value:

```rs preview="The first twelve words of a delivery note followed by an ellipsis."
TextColumn::new(Order::notes).words(12),
```

If your team needs to read the whole note, let it continue onto another line using `wrap`:

```rs preview="A Notes column with 10263’s delivery note wrapped over several lines, and dashes for the orders without notes."
TextColumn::new(Order::notes).wrap(),
```

To allow only a certain number of lines, use `line_clamp`:

```rs preview="A Notes column with 10263’s delivery note cut after two lines with an ellipsis, and dashes for the orders without notes."
TextColumn::new(Order::notes).line_clamp(2),
```

All three limits must be greater than zero, and a cell may show up to 255 lines.

### Changing the size, weight and font

By default, the table uses small text. To fit a product code into less space, you may change its `size`:

```rs preview="A Sku column with AUD-1001 and AUD-1002 in extra-small text."
TextColumn::new(Product::sku).size(TextSize::ExtraSmall),
```

To draw attention to the product name, use `weight`:

```rs preview="A Name column with Aria Wireless Headphones and Pulse Sport Earbuds in semibold type."
TextColumn::new(Product::name).weight(FontWeight::SemiBold),
```

If your team compares codes, a monospace font can help them spot a single different character. You may choose one using `font_family`:

```rs preview="A Sku column with AUD-1001 and AUD-1002 in a monospace font."
TextColumn::new(Product::sku).font_family(FontFamily::Mono),
```

## Showing a list

By default, the column separates items with commas. Use `list` to put each item on its own line:

```rs preview="A Files column listing each product’s photo paths one per line, three for the headphones and one for the earbuds."
TextColumn::new(Product::images).label("Files").list(),
```

To put a bullet before each item, use `bulleted`:

```rs preview="A Files column listing each product’s photo paths as bullet points, three for the headphones and one for the earbuds."
TextColumn::new(Product::images).label("Files").bulleted(),
```

If you store the items in one string, pass the text between them to `separator`. Here, each part of a delivery note gets a badge:

```rs preview="A Notes column with Leave at the front desk and Ring the bell twice in two gray badges, and dashes for the other orders."
TextColumn::new(Order::notes).separator(";").badge(),
```

### Limiting the number of items

You may show the first few items and count the others using `limit_list`. The number must be greater than zero:

```rs preview="A Files column with the headphones’ first two photo paths followed by and 1 more, and the earbuds’ single path."
TextColumn::new(Product::images)
    .label("Files")
    .list()
    .limit_list(2),
```

To let users reveal the remaining items and hide them again, use `expandable_limited_list`:

```rs preview="An Images column with the headphones’ first two photo paths and a Show 1 more link, and the earbuds’ single path."
TextColumn::new(Product::images)
    .list()
    .limit_list(2)
    .expandable_limited_list(),
```

## Showing formatted text

If your notes are written in Markdown, you may show them with their formatting using `markdown`:

```rs preview="Delivery notes with front desk in bold and twice in italics."
TextColumn::new(Order::notes).markdown().line_clamp(2),
```

If the field already holds HTML, use `html`:

```rs preview="A Description column with each product’s formatted text: active noise cancelling in bold and two bullet points for the headphones, one sentence for the earbuds."
TextColumn::new(Product::description).html().line_clamp(3),
```

In both cases, the server removes any HTML that the [rich editor](../forms/rich-editor.md) doesn't allow before it sends the text.

## Searching and sorting text

You may include a name in the table's [search](searching.md) using `searchable`:

```rs preview="A Name column with Ethan Carter and Poppy Turner under a Search by Name box."
TextColumn::new(Customer::name).searchable(),
```

By default, the search [ignores case and accents](searching.md#accents-and-capital-letters). If they distinguish one product code from another, use `without_search_folding`:

```rs
TextColumn::new(Product::sku)
    .searchable()
    .without_search_folding(),
```

To give a column a search box of its own, use `searchable_individually`. The column still takes part in the table's search:

```rs preview="An Email column with both customers’ addresses under the list’s search box and a Search by Email box of its own."
TextColumn::new(Customer::email).searchable_individually(),
```

If you want to search a phone number only from its own box, add `without_global_search`:

```rs preview="A Phone column with +1 415 555 0142 and a dash, under a Search Phone box of its own and no list search."
TextColumn::new(Customer::phone)
    .searchable_individually()
    .without_global_search(),
```

### Sorting codes

By default, text sorts alphabetically, with upper and lower case together. To tell them apart when [sorting](columns.md#sorting-and-searching) a code, pass the binary collation to `sort_collation`:

```rs
TextColumn::new(Product::sku)
    .sortable()
    .sort_collation(Collation::Binary),
```

### Showing translated text

Your team chooses a content language above the table. To show a [translated field](../forms/translatable-fields.md) in that language, use `translatable`:

```rs preview="A Summary column with a Spanish translation and an English fallback marked en."
TextColumn::new(Product::summary).translatable(),
```

The panel needs its content locales and a translation driver that handles the field. Halogen checks both when the panel registers. If the driver falls back to another language, the cell names that language.

If you enable sorting, Halogen sorts by the selected language. A search checks both the selected language and the fallback.

## Adding a tooltip

To explain what a total includes, you may give every cell the same `tooltip`:

```rs
TextColumn::new(Order::total)
    .money("USD")
    .tooltip("Shipping included"),
```

If the explanation depends on the order, use `tooltip_with`. Here, an order without a note has no tooltip:

```rs
TextColumn::new(Order::number)
    .tooltip_with(|order: &Order| order.notes.clone()),
```

## Copying a value

You may put a copy button beside the value using `copyable`. For example, your team may need a product code to look up a shipment:

```rs preview="A Sku column with AUD-1001 and AUD-1002, each followed by a copy button."
TextColumn::new(Product::sku).copyable(),
```

To let someone select the text without opening the record, use `without_click`:

```rs
TextColumn::new(Product::sku).without_click(),
```

## Running an action from a cell

You may run a [record action](../actions/index.md) when someone clicks a cell, using `action`. Here, a member of staff clicks the status to mark an order as shipped:

```rs
use halogen::table::*;

use crate::admin::actions::MarkAsShipped;
use crate::models::*;

fn table(table: Table<Order>) -> Table<Order> {
    table.columns([TextColumn::new(Order::status)
        .badge()
        .action::<MarkAsShipped>()])
}
```

The action must also be one of the resource's `record_actions`:

```rs title="src/admin/resources/orders.rs"
fn record_actions(actions: Actions<Self>) -> Actions<Self> {
    actions.add::<MarkAsShipped>().group(
        ActionGroup::new()
            .add::<ViewAction>()
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
```

If the action isn't available on a row, clicking the cell does what clicking the row usually does.

## Available methods

A text column also has the [methods that columns share](columns.md). See [relationship columns](relationship-columns.md) for the methods that read related records, calculate a value or load values for a page.

| Option | Method | Does |
|---|---|---|
| Value | `TextColumn::new` | Read a field from the record. |
| Second line | `description`, `description_with` | Show another field or a description for this row. |
| Affixes | `prefix`, `suffix` | Put text before or after a value. |
| Missing values | `placeholder`, `default` | Show muted text or format a fallback. |
| Badge | `badge` | Put a badge around the value. |
| Labels | `labels`, `enum_labels` | Name the stored values. |
| Colors | `color`, `colors`, `enum_colors`, `color_with` | Use one color, a color per value or a function. |
| Avatar | `avatar` | Show a person's initials before the name. |
| Icon | `icon`, `icons`, `enum_icons`, `icon_with` | Use one icon, an icon per value or a function. |
| Numbers | `numeric`, `money`, `money_with` | Set decimal places, one currency, or a currency for each record. |
| Scale | `divide_by`, `minor_units`, `compact` | Change units, read amounts stored in cents or shorten large numbers. |
| Locale | `locale` | Choose a number format by language tag. |
| Dates | `date`, `date_time`, `time`, `since` | Show a date, time, both or a relative time. |
| Detail | `date_style`, `time_style` | Set the length of each part. |
| Time on hover | `date_tooltip`, `date_time_tooltip`, `time_tooltip`, `since_tooltip` | Show a second format on hover or focus. |
| Time zone | `timezone` | Use a named zone for timestamps. |
| Phone numbers | `phone` | Group a phone number and link it to a call. |
| Codes | `country_name`, `currency_name`, `language_name`, `time_zone_name` | Show names in place of codes. |
| Length | `limit`, `words` | Cut after a number of characters or words. |
| Lines | `wrap`, `line_clamp` | Wrap freely or up to a line count. |
| Type | `size`, `weight`, `font_family` | Choose the size, weight and font. |
| Items | `list`, `bulleted`, `separator` | Put items on separate lines, add bullets or split text. |
| Long lists | `limit_list`, `expandable_limited_list` | Count the remaining items or let users reveal them. |
| Rich text | `markdown`, `html` | Show sanitized Markdown or HTML. |
| Search | `without_search_folding`, `searchable_individually`, `without_global_search` | Keep case and accents or use a separate search box. |
| Order | `sort_collation` | Choose how the database compares text. |
| Translation | `translatable` | Read a translation in the selected language. |
| Help | `tooltip`, `tooltip_with` | Explain a value on hover or focus. |
| Clipboard | `copyable` | Add a copy button. |
| Click | `action`, `without_click` | Run an action or leave the click to the browser. |
