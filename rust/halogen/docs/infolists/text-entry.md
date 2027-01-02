# Text Entry

Show a record's text, dates, amounts and lists, or a value from related records and other services.

## Introduction

A text entry shows a value of the record as text. For example, to show a customer's name, pass its field to `TextEntry::new`:

```rs title="src/admin/resources/customers.rs" preview="An entry labelled Name showing Ethan Carter."
use halogen::entries::{Infolist, TextEntry};

use crate::models::Customer;

pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components([TextEntry::new(Customer::name)])
}
```

You may change how a value looks without changing what you store. For example, a status may appear as a badge and a total as an amount in dollars.

For labels, placeholders, links and access, see [entries](entries.md). If you know the [text column](../tables/text-column.md) of a table, most of its methods work the same way here.

## Adding text before or after a value

You may put a number sign before an order number using `prefix`:

```rs title="src/admin/resources/orders.rs" preview="An order number showing as #10263."
TextEntry::new(Order::number).prefix("#"),
```

To name the unit of a quantity, use `suffix`. Halogen adds no space, so start the text with one:

```rs title="src/admin/resources/products.rs" preview="A stock of 25 units."
TextEntry::new(Product::stock).numeric(0).suffix(" units"),
```

## Showing a badge

You may put a value in a badge using `badge`. Give each stored value a name using `labels` and a color using `colors`, or let an [enum](../resources/enums.md) bring both:

```rs title="src/admin/resources/orders.rs" preview="A Shipped badge in the primary color."
TextEntry::new(Order::status)
    .badge()
    .enum_labels()
    .enum_colors(),
```

Here, `enum_labels` and `enum_colors` read the label and the color of each `OrderStatus`. You may also name a single value, such as `(OrderStatus::Shipped, "On its way")`, with `labels`.

A badge is gray unless you give its value a color. If you name the same value twice, Halogen uses the last name.

To put an icon in the badge of each value, use `enum_icons`, or `icons` with pairs of a value and its icon:

```rs title="src/admin/resources/orders.rs" preview="A Shipped badge with a truck before its name."
TextEntry::new(Order::status)
    .badge()
    .enum_labels()
    .enum_colors()
    .enum_icons(),
```

If every value should have the same color, use `color`. It also works on text without a badge:

```rs title="src/admin/resources/products.rs" preview="The name Aria Wireless Headphones in green."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([TextEntry::new(Product::name).color(Color::Success)])
}
```

A color from `colors` takes precedence over this one.

## Showing a person's avatar

If an entry names a person, you may show their initials before the name using `avatar`:

```rs title="src/admin/resources/customers.rs" preview="The initials EC before Ethan Carter."
pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components([TextEntry::new(Customer::name).avatar()])
}
```

Halogen picks the avatar's color from the name, so a person has the same color everywhere in the panel.

## Adding an icon

You may show an icon before the value using `icon`:

```rs title="src/admin/resources/orders.rs" preview="A map pin before United States."
TextEntry::new(Order::shipping_country)
    .label("Ships to")
    .icon(Icon::MapPin),
```

The icon is muted by default. To give it a color, use `icon_color`:

```rs title="src/admin/resources/orders.rs" preview="A green map pin before United States."
pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::shipping_country)
        .icon(Icon::MapPin)
        .icon_color(Color::Success)])
}
```

To put it after the value, use `icon_position`:

```rs title="src/admin/resources/orders.rs" preview="United States followed by a map pin."
pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::shipping_country)
        .icon(Icon::MapPin)
        .icon_position(IconPosition::After)])
}
```

If the icon should replace the text, use an [icon entry](icon-entry.md).

## Formatting numbers and prices

You may group the digits of a number using `numeric`. Pass the number of decimal places to show:

```rs title="src/admin/resources/products.rs" preview="A price of 249.00 without a currency sign."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([TextEntry::new(Product::price).numeric(2)])
}
```

For money, pass a three-letter ISO 4217 currency code to `money`:

```rs title="src/admin/resources/orders.rs" preview="A total of $378.00."
TextEntry::new(Order::total).money("USD"),
```

If your records are in several currencies, pass a function to `money_with` and return the code for the record. If your model keeps the code in a column, return that column. Here, an order is charged in the currency of the country it ships to:

```rs title="src/admin/resources/orders.rs" preview="A total of £129.00 for an order to the United Kingdom."
TextEntry::new(Order::total).money_with(|order: &Order| {
    match order.shipping_country.as_str() {
        "United Kingdom" => "GBP".to_owned(),
        "France" => "EUR".to_owned(),
        _ => "USD".to_owned(),
    }
}),
```

If the function returns `None`, the amount uses the currency you passed to `money`. Without one, it shows as a plain number.

If your column stores amounts in cents, or in the smallest unit of another currency, add `minor_units`. Then `500` is $5.00 in dollars and ¥500 in yen.

By default, Halogen uses the currency's own decimal places. A price in yen or dong has none. You may change them by adding `numeric`:

```rs title="src/admin/resources/orders.rs" preview="A total of $378 without the cents."
TextEntry::new(Order::total).money("USD").numeric(0),
```

### Choosing a locale

By default, a number follows the [language of the viewer](../panels/languages.md). If its format should stay the same for everyone, pass a BCP 47 language tag to `locale`. Here, the total is in euros and uses German punctuation:

```rs title="src/admin/resources/orders.rs" preview="A total of 378,00 € in the German format."
use halogen::entries::{Infolist, TextEntry};

use crate::models::Order;

pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::total).money("EUR").locale("de-DE")])
}
```

A currency or a locale only changes how the number looks. Halogen doesn't convert the amount.

## Formatting dates and times

By default, a timestamp shows its date and time. To show the date alone, use `date`:

```rs title="src/admin/resources/orders.rs" preview="Placed at showing Nov 14, 2026."
pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::placed_at).date()])
}
```

To ask for both parts explicitly, use `date_time`:

```rs title="src/admin/resources/orders.rs" preview="Shipped at showing Nov 15, 2026, 4:05 PM."
TextEntry::new(Order::shipped_at)
    .date_time()
    .placeholder("Not shipped yet"),
```

To show the time of a timestamp alone, use `time`:

```rs title="src/admin/resources/orders.rs" preview="Placed at showing 9:30 AM."
pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::placed_at).time()])
}
```

The same method shows a time of day that has no date. The field holds it as a `civil::Time`. For example, a customer may ask the courier to come after 6:30 PM:

```rs title="src/admin/resources/orders.rs" preview="Deliver after showing 6:30 PM."
TextEntry::new(Order::deliver_after).time(),
```

The field must hold the right kind of value. An order number is text, so you can't show it as a date:

```rust,compile_fail title="src/admin/resources/orders.rs"
use halogen::entries::{Infolist, TextEntry};

use crate::models::Order;

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::number).date_time()])
}
```

The compiler reports:

```text
error[E0277]: a date component can't show a column of type `String`
```

### Choosing how much detail to show

By default, dates use the medium style and times use the short style. To spell out the month, pass the long style to `date_style`:

```rs title="src/admin/resources/orders.rs" preview="Placed at showing November 14, 2026."
pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::placed_at)
        .date()
        .date_style(DateStyle::Long)])
}
```

To include the seconds, pass the medium style to `time_style`:

```rs title="src/admin/resources/orders.rs" preview="Placed at showing 9:30:00 AM."
pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::placed_at)
        .time()
        .time_style(DateStyle::Medium)])
}
```

### Showing how long ago something happened

If the age of an order matters more than its date, use `since`. It shows a relative time such as **3 days ago**. If the moment is more than 30 days away, it shows the day, such as **Nov 11**, and adds the year if it isn't this one:

```rs title="src/admin/resources/orders.rs" preview="Placed at showing when the order came in."
TextEntry::new(Order::placed_at).since(),
```

You may keep the exact moment within reach using `date_time_tooltip`. It appears when someone hovers over the value or focuses it:

```rs title="src/admin/resources/orders.rs"
TextEntry::new(Order::placed_at).since().date_time_tooltip(),
```

You may also show the date alone using `date_tooltip` or the time alone using `time_tooltip`. If the entry shows the date itself, `since_tooltip` adds the relative time:

```rs title="src/admin/resources/orders.rs"
pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::placed_at).since().date_tooltip(),
        TextEntry::new(Order::shipped_at).date().time_tooltip(),
        TextEntry::new(Order::created_at)
            .date_time()
            .since_tooltip(),
    ))
}
```

### Choosing a time zone

By default, a timestamp uses the [panel's time zone](../panels/languages.md#time-zones), which is UTC until you set another. You may also let each user have their own.

If the time at the warehouse matters, pass an IANA time zone name to `timezone`:

```rs title="src/admin/resources/orders.rs" preview="Shipped, warehouse time showing Nov 15, 2026, 10:05 AM."
TextEntry::new(Order::shipped_at)
    .label("Shipped, warehouse time")
    .date_time()
    .timezone("America/Chicago"),
```

A calendar date or a time of day has no time zone to convert, so Halogen rejects a time zone on either kind of field.

## Showing phone numbers

If your team enters phone numbers with a [phone input](../forms/phone-input.md), use `phone` to group the digits and to call the number with a click:

```rs title="src/admin/resources/customers.rs" preview="A customer’s Phone showing +1 415 555 0142 as a link."
use halogen::schema::PhoneFormat;

pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components([
        TextEntry::new(Customer::phone).phone(PhoneFormat::International)
    ])
}
```

The `PhoneFormat::National` format leaves out the calling code, as in `(415) 555-0142`. If the entry has a link or a tooltip of its own, it keeps that in place of the call. Text that isn't a phone number stays as it is.

## Showing names in place of codes

If you store a two-letter country code such as `US`, you may show the country's name in the viewer's language using `country_name`:

```rs title="src/admin/resources/customers.rs" preview="A customer’s country showing United States for the code US."
pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components([TextEntry::new(Customer::country).country_name()])
}
```

For a currency code, `currency_name` shows the currency's name and its code:

```rs title="src/admin/resources/orders.rs" preview="US Dollar (USD) for the code USD."
TextEntry::computed("currency", |_: &Order| String::from("USD"))
    .currency_name(),
```

You may also name a language using `language_name` and a time zone using `time_zone_name`. A time zone also shows its offset from UTC:

```rs title="src/admin/resources/team.rs" preview="Spanish as the locale and Europe/Madrid with its offset as the time zone."
TextEntry::new(User::locale).language_name(),
TextEntry::new(User::timezone).time_zone_name(),
```

If the browser doesn't know a code, the entry shows the stored value.

## Fitting long text

By default, long text continues on another line and keeps its own line breaks. You may cut it after a number of characters using `limit`:

```rs title="src/admin/resources/products.rs" preview="The name cut to Aria Wirel and an ellipsis."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([TextEntry::new(Product::name).limit(10)])
}
```

To cut it at the end of a word, use `words`. In both cases, hovering over the text shows the full value:

```rs title="src/admin/resources/products.rs" preview="The name cut to Aria Wireless and an ellipsis."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([TextEntry::new(Product::name).words(2)])
}
```

If you'd rather limit the height, pass the number of lines to `line_clamp`:

```rs title="src/admin/resources/orders.rs" preview="The first line of a delivery note, ending in an ellipsis."
pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::notes).line_clamp(1).column_span(1)])
}
```

To keep a value on one line, use `without_wrap`. If the text is too long, it ends in an ellipsis:

```rs title="src/admin/resources/orders.rs" preview="A delivery note on one line, ending in an ellipsis."
TextEntry::new(Order::notes).without_wrap().column_span(1),
```

Each limit must be at least one.

### Changing the size, weight and font

By default, an entry uses small text at a normal weight. You may make a value stand out like a heading using `size` and `weight`:

```rs title="src/admin/resources/products.rs" preview="The name Aria Wireless Headphones in large, semibold text."
TextEntry::new(Product::name)
    .size(TextSize::Large)
    .weight(FontWeight::SemiBold),
```

A monospace font helps your team tell similar codes apart. Choose one using `font_family`, and add a copy button using `copyable`:

```rs title="src/admin/resources/products.rs" preview="The SKU AUD-1001 in a monospace font beside a copy button."
TextEntry::new(Product::sku)
    .label("SKU")
    .font_family(FontFamily::Mono)
    .copyable(),
```

## Showing a list

If the field holds a list, the entry separates its items with commas. To give each item its own line, use `list`:

```rs title="src/admin/resources/customers.rs" preview="Tags showing wholesale and vip on two lines."
pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components([TextEntry::new(Customer::tags).list()])
}
```

To put a bullet before each item, use `bulleted`:

```rs title="src/admin/resources/customers.rs" preview="Tags showing wholesale and vip as two bullet points."
pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components([TextEntry::new(Customer::tags).bulleted()])
}
```

If you store the items in one string, pass the text between them to `separator`. Here, each keyword gets a badge:

```rs title="src/admin/resources/products.rs" preview="Four gray badges for over-ear, noise cancelling, bluetooth and travel."
TextEntry::new(Product::keywords)
    .separator(",")
    .badge()
    .placeholder("No keywords"),
```

### Limiting the number of items

To show the first few items and count the others, pass a number to `limit_list`:

```rs title="src/admin/resources/customers.rs" preview="Two tags, wholesale and vip, followed by a count of two more."
TextEntry::new(Customer::tags).limit_list(2),
```

You may let your team reveal the other items and hide them again using `expandable_limited_list`:

```rs title="src/admin/resources/customers.rs" preview="Five order numbers in badges above a button that shows two more."
TextEntry::relationship(Customer::orders, Order::number)
    .label("Orders")
    .badge()
    .prefix("#")
    .limit_list(5)
    .expandable_limited_list(),
```

These methods need a list column, a list that you calculate or a relationship. The compiler rejects them on a single value.

## Showing formatted text

If your notes are written in Markdown, you may show them with their formatting using `markdown`:

```rs title="src/admin/resources/orders.rs" preview="A delivery note with front desk in bold above two bullet points."
pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::notes).markdown().column_span_full()])
}
```

If the field already holds HTML, use `html`:

```rs title="src/admin/resources/products.rs" preview="A description with active noise cancelling in bold above two bullet points."
TextEntry::new(Product::description)
    .html()
    .placeholder("Not written yet")
    .column_span_full(),
```

In both cases, the server removes any HTML that the [rich editor](../forms/rich-editor.md) doesn't allow before it sends the text.

You may also place the entry [in a form](entries.md#using-an-entry-in-a-form), beside the field that edits the same text. It shows the text that is saved, so it follows your changes after you save them. If the field is [translatable](../forms/translatable-fields.md), the entry doesn't format the text.

### Showing images from a disk

A rich editor saves its images on a disk and keeps their paths in the HTML. To show them, pass the editor's disk to `file_attachments_disk`:

```rs title="src/admin/resources/products.rs" preview="A description with a drawing of the headphones between two paragraphs."
TextEntry::new(Product::description)
    .html()
    .file_attachments_disk("s3")
    .file_attachments_visibility(FileVisibility::Public),
```

By default, images on the `public` disk have public URLs. On other disks, Halogen signs URLs that last 30 minutes. A private disk doesn't work with a column of a related record.

In this example, anyone may read the bucket, so `file_attachments_visibility` asks for public URLs. If you set the visibility without naming a disk, Halogen uses the default disk. Both methods need `html`, and the panel fails to start without it.

### Showing custom blocks

If the rich editor has [custom blocks](../forms/rich-editor.md#showing-blocks-on-the-view-page), name each one on the entry using `custom_block`. The entry leaves out any block that you don't name. This method needs `html` too.

## Showing translated text

Your team chooses a content language on the page. To show a [translated field](../forms/translatable-fields.md) in that language, use `translatable`:

```rs title="src/admin/resources/products.rs" preview="A product summary in Spanish."
TextEntry::new(Product::summary).translatable(),
```

The panel needs its content languages and a translation driver that handles the field. Halogen checks both when the panel registers. If a translation is missing and the driver falls back to another language, the entry names that language.

## Reading related records

You may show a field of a related record using `TextEntry::relationship`. Pass the relationship and the field to read. Here, the product shows its category's name:

```rs title="src/admin/resources/products.rs" preview="A category of Headphones."
TextEntry::relationship(Product::category, Category::name)
    .label("Category"),
```

If the relationship holds many records, the entry shows a list. The [methods for lists](#showing-a-list) work on it too.

This entry only works in an infolist, because a form doesn't load related records.

Write the relationship as a path, such as `Product::category`, inside the resource's own `infolist` method. The resource reads the relationship's name from there.

### Peeking at the related record

While your team looks at an order, they may need the customer's phone number. You may show more of the related record in a small card using `peek`, so nobody has to leave the page:

```rs title="src/admin/resources/orders.rs" preview="A card open below Ethan Carter that shows the name, email, phone and country of the customer, and the date they joined."
TextEntry::relationship(Order::customer, Customer::name)
    .label("Customer")
    .peek(),
```

The name has a dotted line below it. The card opens when someone rests the pointer on the name, focuses it or presses it. If the entry also has a link or a tooltip, a button beside the name opens the card.

The card shows the infolist of the customer's own resource, without its actions and the sections that [load later](entries.md#loading-a-section-later). Someone who may not view the customer sees the name alone.

To show only a few values, choose them with the `peek_with` method. They appear in the order you name them:

```rs title="src/admin/resources/orders.rs" preview="The same card with the email and phone of the customer alone."
TextEntry::relationship(Order::customer, Customer::name)
    .label("Customer")
    .peek_with(|peek| peek.entry(Customer::email).entry(Customer::phone)),
```

Each value must be an entry of the customer's infolist, and it keeps the label and the format it has there. You may also choose a related, calculated or counted value, as with the [peek of a column](../tables/relationship-columns.md#peeking-at-the-related-record).

A peek needs a relationship to one record, whose model has a resource with an infolist. Halogen checks this when the panel starts.

### Counting and adding up records

You may also show a summary of the related records. Each method takes the relationship. All but the count and the check also take the field to use:

- `TextEntry::count` shows how many records there are.
- `TextEntry::sum` adds up a field.
- `TextEntry::avg` shows the average of a field.
- `TextEntry::max` shows the largest value of a field, such as the last date.
- `TextEntry::min` shows the smallest.
- `TextEntry::exists` shows whether there are any records.

Here, an order shows a summary of its lines:

```rs title="src/admin/resources/orders.rs" preview="Two order lines, two units, an average line price of $189.00 and Yes for Has items."
fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::count(Order::items).label("Order lines"),
        TextEntry::sum(Order::items, OrderItem::quantity).label("Units"),
        TextEntry::avg(Order::items, OrderItem::unit_price)
            .label("Average line price")
            .money("USD"),
        TextEntry::exists(Order::items).label("Has items"),
    ))
}
```

If there are no records, the sum is zero, and the average, the largest and the smallest value show their placeholder.

If the panel has a resource for the related records, Halogen only counts those the user may list. Someone who can't list them receives no number at all.

## Calculating a value

You may work out a value from the record using `TextEntry::computed`. Give the entry a name, then a function that returns the value. Here, the margin is the price without the cost:

```rs title="src/admin/resources/products.rs" preview="A margin of $130.50."
TextEntry::computed("margin", |product: &Product| {
    product
        .cost
        .as_ref()
        .map(|cost| product.price.clone() - cost.clone())
})
.money("USD")
.placeholder("No cost set")
.visible_for(ProductPolicy::view_cost),
```

The function runs on the server. To show the placeholder, return `None`. A margin gives away the cost, so it uses [the same ability](entries.md#deciding-who-sees-a-value).

## Loading a value from another service

If the value comes from another service, use `TextEntry::loaded`. The first function returns the key to look up, and the second one loads the values. Here, the carrier knows where the parcel is:

```rs title="src/admin/resources/orders.rs" preview="Order 10263 beside a delivery that reads Out for delivery."
use std::collections::HashMap;

use halogen::entries::{Infolist, TextEntry};
use laravel::http::client;

use crate::models::Order;

pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::number),
        TextEntry::loaded(
            "delivery",
            |order: &Order| order.number.clone(),
            deliveries,
        )
        .placeholder("Not with the carrier"),
    ))
}

async fn deliveries(
    numbers: Vec<String>,
) -> laravel::Result<HashMap<String, String>> {
    let answers = client::post("https://api.carrier.example/tracking")
        .json(numbers)
        .ensure_successful()
        .await?
        .json()?;
    Ok(answers)
}
```

The second function, `deliveries`, receives a list of keys and returns a value for each. You may share it with a [column that loads a page of values](../tables/relationship-columns.md) at once. On the View page, the list holds one key. If the answer leaves the key out, the entry shows its placeholder.

If a [plugin](../plugins/index.md) stores a value in its own table, you may show it using `TextEntry::related`. Pass the plugin's related value as the type and its name as the argument. Here, the products show the reorder point of a stock plugin in both a column and an entry:

```rs title="src/admin/resources/products.rs"
use halogen::entries::{Infolist, TextEntry};
use halogen::table::{Table, TextColumn};

use crate::admin::plugins::ReorderPoints;
use crate::models::{Product, ProductPolicy};

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns((
        TextColumn::new(Product::name),
        TextColumn::related("reorder_below", ReorderPoints)
            .label("Reorder below")
            .placeholder("Default")
            .visible_for(ProductPolicy::create),
    ))
}

pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::name),
        TextEntry::related::<ReorderPoints>("reorder_below")
            .label("Reorder below")
            .placeholder("Default")
            .visible_for(ProductPolicy::create),
    ))
}
```

The entry gets its value through the plugin's form field, so the resource's form needs that field. A user who can't see the field doesn't see the value here either.

## Available methods

A text entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Value | `TextEntry::new` | Read a field from the record. |
| Affixes | `prefix`, `suffix` | Put text before or after the value. |
| Badge | `badge` | Put each value in a badge. |
| Names and colors | `labels`, `enum_labels`, `colors`, `enum_colors`, `color` | Name and color each value, or color them all. |
| Icon of each value | `icons`, `enum_icons` | Show an icon in each value's badge. |
| Avatar | `avatar` | Show a person's initials before the name. |
| Icon | `icon`, `icon_color`, `icon_position` | Show an icon on either side. |
| Numbers | `numeric`, `money`, `money_with`, `locale` | Set decimal places, one currency, a currency for each record or a language tag. |
| Minor units | `minor_units` | Read an amount stored in cents. |
| Dates | `date`, `date_time`, `time`, `since` | Show a date, a time, both or the age. |
| Detail | `date_style`, `time_style` | Set the length of the date and the time. |
| Hover | `date_tooltip`, `date_time_tooltip`, `time_tooltip`, `since_tooltip` | Show another format on hover and focus. |
| Time zone | `timezone` | Show a timestamp in one place's time. |
| Phone numbers | `phone` | Group a phone number and link it to a call. |
| Codes | `country_name`, `currency_name`, `language_name`, `time_zone_name` | Show the name of a code. |
| Length | `limit`, `words`, `line_clamp`, `without_wrap` | Limit characters, words or lines. |
| Text style | `size`, `weight`, `font_family` | Change the size, weight or font. |
| Copy | `copyable` | Add a copy button. |
| Lists | `list`, `bulleted`, `separator` | Give each item a line, add bullets or split a string. |
| Long lists | `limit_list`, `expandable_limited_list` | Count the other items or let users reveal them. |
| Formatted text | `markdown`, `html` | Show Markdown or HTML. |
| Images in HTML | `file_attachments_disk`, `file_attachments_visibility` | Choose the disk and public or signed URLs. |
| Blocks in HTML | `custom_block` | Show a rich editor's custom blocks. |
| Translation | `translatable` | Follow the content language. |
| Related field | `TextEntry::relationship` | Read a field from related records. |
| Related card | `peek`, `peek_with` | Show more of the related record in a card. |
| Summary | `TextEntry::count`, `sum`, `avg`, `max`, `min`, `exists` | Count, add up, average or check related records, or show their largest or smallest value. |
| Calculation | `TextEntry::computed` | Work out a value from the record. |
| Loading | `TextEntry::loaded`, `TextEntry::related` | Load a value by key or from a plugin's table. |
