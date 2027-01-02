# Languages & Time Zones

Translate the panel, let users choose their language, and show dates and numbers the way they expect.

## Introduction

By default, a panel speaks English. You may choose another language using the `locale` method. Vietnamese is included as well, so you only have to name it:

```rs title="src/admin/mod.rs"
.locale("vi")
```

For any other language, you [add the translations](#translations) with a command. [Some languages](#community-languages) come filled in by the community. Each person on your team may also have a language, a time zone and a number format of their own.

Translating the panel is different from translating your records. If your store describes its products in several languages, read about [translatable fields](../forms/translatable-fields.md).

## Translating the panel

To translate the panel into another language, run the [`halogen:lang`](../reference/commands.md#halogenlang) command with the code of the language, such as `es` or `pt_BR`:

```sh
laravel halogen:lang es
```

It adds all of Halogen's messages to a file in your `lang` directory. The key is the English text, as in every language file of Laravel. Spanish comes filled in, because the community has translated it. In a language that nobody has translated, each message is empty:

```json {title="lang/es.json"}
{
    ":count records": {
        "one": "1 registro",
        "many": ":count de registros",
        "other": ":count registros"
    },
    "Cancel": "Cancelar",
    "Save": "Guardar"
}
```

Fill in the empty messages, by hand or with a coding agent. Leave words that start with a colon, such as `:count`, as they are, because Halogen replaces them with a value. Then name the language with `locale`, as you do for Vietnamese.

The file is yours. The command never changes a translation that it finds there, so you may run it again after an upgrade to add the messages that Halogen gained.

### Languages from the community

Some languages have a translation that the community keeps. The command fills in its words, for the panel and for the official plugins that your application uses:

| Language | Code | Reviewed by |
|---|---|---|
| Brazilian Portuguese | `pt_BR` | Nobody |
| French | `fr` | Nobody |
| German | `de` | Nobody |
| Japanese | `ja` | Nobody |
| Spanish | `es` | Nobody |

Halogen's own languages are English and Vietnamese. Read a language that nobody has reviewed with care before your team uses it: a word may be wrong or sound odd in its place. A message that the translation lacks stays empty, and reads in English until you fill it in. For a language of one country, such as `es_MX`, you get the words of `es`.

Run the command on the machine that builds your application. The words are in Halogen's source code, and your binary leaves them out.

### Correcting a word

If a word is wrong, change it in your own file first. To correct it for everyone, open the language in [the `lang` directory](https://github.com/halogenhq/halogen/tree/main/lang) of Halogen's repository, edit the line on GitHub and propose the change as a pull request. Say where in the panel you saw it. A check makes sure that every placeholder and every plural form is still there.

If you read the language well and have been through the whole file, add your GitHub name to `reviewers.json` beside it, and to the table above. To bring a language that isn't in the list, send a file in the same form.

### Translating by key

You may also pass messages to the panel itself, using the `translations` method. It takes the language and the messages as JSON:

```rs title="src/admin/mod.rs"
.translations(
    "es",
    r#"{
        "resources.created": "Creado",
        "auth.throttled.one": "Reinténtalo en :count segundo.",
        "auth.throttled.other": "Reinténtalo en :count segundos."
    }"#,
)
.locale("es")
```

Here each message has a key of its own, so two messages with the same English text may have different translations. The [list of messages](../shared/catalog-and-icons.md) shows all keys with their English text. If your file in `lang` has the message too, the one you pass to `translations` is used.

A message that contains a number has one form for each case of the language. English has `one` and `other`. Other languages may have more, or `other` alone.

A coding agent can fill this file for you. Ask it to translate each key, and to keep the words that start with a colon as they are. Then let someone who speaks the language read the panel.

If a message is missing, the user sees it in English. If a key doesn't exist, the application doesn't start, so you notice a typing mistake.

If a language of the panel has no messages at all, the whole panel is in English. The [`halogen:doctor`](../production/health-checks.md#settings) command tells you. It also names each translation that lost a word such as `:count`.

### Languages written from right to left

For a language such as Arabic, set `layout.direction` to `rtl`. The whole panel then turns around, with the sidebar on the right. A color, a time, a code or a name in English still reads from left to right:

```rs title="src/admin/mod.rs"
.translations("ar", r#"{ "layout.direction": "rtl" }"#)
.locale("ar")
```

### Changing single messages

You may use the same method to change the wording of a language that the panel has already. Only list the messages you want to change:

```rs title="src/admin/mod.rs"
.translations("en", r#"{ "resources.created": "Saved to the shop." }"#)
```

### Naming your columns

Halogen names a field after its column, such as **Stock** for `stock`. To translate these names, use the key `validation.attributes` followed by the column:

```rs title="src/admin/mod.rs"
.translations(
    "es",
    r#"{
        "validation.attributes.name": "nombre",
        "validation.attributes.price": "precio",
        "validation.attributes.stock": "existencias"
    }"#,
)
.locale("es")
```

The name then appears everywhere: on fields, in tables and filters, and in validation messages.

## Letting users choose their language

If your team speaks more than one language, list them using `locales`. The user menu then offers them in this order:

```rs title="src/admin/mod.rs"
.translations("es", r#"{ "resources.created": "Creado" }"#)
.locales(["en", "es"])
// The user's saved choice, or else the one this browser keeps.
.locale_with(|request: &Request, user: Option<&User>| {
    user.and_then(|user| user.locale.clone())
        .or_else(|| chosen_locale(request))
})
.on_locale_changed(|user: &User, locale| {
    Box::pin(async move {
        User::query()
            .filter(User::id.eq(user.id))
            .update()
            .locale(locale.to_owned())
            .await?;
        Ok(())
    })
})
```

The choice appears when you list at least two. The panel's own language must be one of them. A user may switch at any time without losing what they typed.

By default, the browser remembers the choice in a cookie. If it should follow the user to another computer, save it in `on_locale_changed`, as this example does.

### Deciding the language yourself

You may decide the language of each request using the `locale_with` method. It receives the request and the user, who may be missing on the login page. In this example, a user's saved language comes first, and the language of their browser second:

```rs title="src/admin/mod.rs"
.translations("es", r#"{ "resources.created": "Creado" }"#)
.locale_with(|request: &Request, user: Option<&User>| {
    if let Some(locale) = user.and_then(|user| user.locale.clone()) {
        return Some(locale);
    }
    let language = request
        .header("accept-language")?
        .split([',', ';'])
        .next()?;
    Some(language.trim().to_owned())
})
```

Halogen looks for the language you return. If the panel doesn't have `vi-VN`, it tries `vi`, and then the panel's own language. In your own code, read the language of the request from `halogen::i18n::locale()`.

Your function replaces the cookie. If the menu's choice should still count, read it with `chosen_locale`, as the first example does.

### Writing to a user in their language

A notification often goes to someone other than the person who caused it. You may write it in the language of the person who reads it using `preferred_locale_with`:

```rs title="src/admin/mod.rs"
.preferred_locale_with(|user: &User| user.locale.clone())
```

Halogen's own emails follow it too, such as a sign-in code, a password reset or a mention. If a user has no language, a mention or a reply is in the language of the panel. Everything else is in the language of the request that sent it.

If you implement `Receives<Database>` for your user model yourself, you may give it a `preferred_locale` method instead. For an email, you may also set the language on its `Address` using `with_locale`.

The texts of these emails are in the [list of messages](../shared/catalog-and-icons.md) under `mail`, so you may [change or translate them](#translations) like any other.

The emails for a password reset and for verifying an address are Laravel's own. Write their English text and your translation in your file in the `lang` directory.

## Translating your own texts

Your panel also has texts that you wrote, such as the label of a column. Write them in English, as in the rest of your panel:

```rs title="src/admin/resources/products.rs"
table.columns([TextColumn::new(Product::stock).label("In stock")])
```

Put their translations in Laravel's own language files, one JSON file for each language in the `lang` directory. The key is the English text:

```json {title="lang/es.json"}
{
    "In stock": "En existencias",
    "SKU :code": "Referencia :code",
    ":count units left": {
        "one": "Queda :count unidad",
        "other": "Quedan :count unidades"
    }
}
```

That's all. Halogen looks up every label, heading, description and button that you give it, and shows the translation to a user who reads the panel in Spanish. A text without a translation appears in English.

A file in `lang` doesn't add a language to the panel by itself. The panel speaks the languages that you name with `locale`, `locales` or `translations`.

Laravel finds the `lang` directory at the root of your application.

You may translate the name of a model in the same way. Halogen makes "Products" out of "Product", and each of them has a translation of its own in the file.

### Finding what is missing

The [`halogen:doctor`](../reference/commands.md#halogendoctor) command lists every text that a language of your panel leaves in English. Run it before you deploy, and add what it finds to the file.

### Filling in a value

A text may contain a value or a number. You give them together with the text, using `Label::with` and `Label::count`. For a number, write the singular and the plural:

```rs title="src/admin/texts.rs"
use halogen::i18n::Label;

use crate::models::Product;

pub fn labels(product: &Product, units: u64) -> [Label; 2] {
    [
        Label::with("SKU :code", &[("code", &product.sku)]),
        Label::count(units, ":count unit left", ":count units left", &[]),
    ]
}
```

In the file, the plural is the key, and its value has one form for each case of the language.

### Reading a text in your code

The labels above are translated when the page is shown. If you need the text itself, such as for a notification or a file, use Laravel's `lang::get!` and `lang::choice!`:

```rs title="src/admin/widgets/low_stock.rs"
use laravel::lang;

use crate::models::Product;

/// "1 unit left" or "3 units left" in English, "Queda 1 unidad" or "Quedan 3 unidades" in
/// Spanish.
pub fn low_stock(units: i64) -> String {
    lang::choice!(units, ":count unit left", ":count units left")
}

pub fn sku(product: &Product) -> String {
    lang::get!("SKU :code", code = product.sku)
}
```

Within a panel, Laravel uses the panel's language too. This also applies to a mail that you send from an action, and to a job that you dispatch from one.

### Changing the texts of a plugin

A plugin brings language files of its own, which often cover only a few languages. To add a language or change its wording, write the English text and your translation in your own file. Your file always comes first:

```json {title="lang/vi.json"}
{
    "Reorder at": "Nhập thêm khi còn"
}
```

## Naming the languages of your content

Your records may be in other languages than the panel. If you use [translatable fields](../forms/translatable-fields.md), name the languages that your team writes in using `content_locale`:

```rs title="src/admin/mod.rs"
// The store sells in English and Vietnamese, whatever language the team reads.
.content_locale("en", "English")
.content_locale("vi", "Vietnamese")
.translation_driver(ShopTranslations)
```

The first one is the main language. A `translation_driver` decides where the translations are stored, and the page about translatable fields explains how to write one.

## Setting the time zone

Your database should store times in UTC. By default, Halogen shows them in UTC. You may set another zone for the whole panel using `timezone`. Write its IANA name, such as `Europe/Madrid`:

```rs title="src/admin/mod.rs"
.timezone("America/New_York")
```

Tables, forms, filters, exports and the days of your charts then use this zone. What you store doesn't change. A date without a time, such as a birthday, isn't converted.

If your team works from several places, you may use the zone of each user with `timezone_with`:

```rs title="src/admin/mod.rs"
.timezone("America/New_York")
.timezone_with(|user: &User| user.timezone.clone())
```

A user without a zone, or with a name that doesn't exist, gets the panel's. If the panel's own zone doesn't exist, the application doesn't start.

### Using one zone for a field

Sometimes everyone should read the same time, wherever they are. For example, an order is placed at the time of the store. You may set the zone on the column:

```rs title="src/admin/resources/orders.rs" preview="A table of orders with a Placed at column, whose dates and times are those of New York."
use halogen::table::TextColumn;

use crate::models::Order;

pub fn placed() -> TextColumn<Order, laravel::time::Timestamp> {
    TextColumn::new(Order::placed_at)
        .date_time()
        .timezone("America/New_York")
}
```

Do the same on the field, so that the form and the table agree:

```rs title="src/admin/resources/orders.rs"
use halogen::form::DateTimePicker;

use crate::models::Order;

fn placed_at() -> DateTimePicker<Order, laravel::time::Timestamp> {
    DateTimePicker::new(Order::placed_at)
        .timezone("America/New_York")
        .required()
}
```

### Reading the zone in your code

Your own code may need the zone too, such as to say on which day an order was placed. You get the zone of the current request from `halogen::i18n::timezone()`:

```rs title="src/admin/widgets/orders_by_day.rs"
use halogen::i18n::timezone;

use crate::models::Order;

/// The local calendar day, with English weekday and month names.
pub fn placed_on(order: &Order) -> String {
    order
        .placed_at
        .to_zoned_datetime(timezone())
        .strftime("%A %-d %B")
        .to_string()
}
```

## Setting the number format

By default, numbers, prices and dates follow the language of the panel. English writes `1,234.50`, and Spanish writes `1.234,50`.

If your team reads the panel in English but writes numbers as in Spain, you may choose the format on its own using `formatting_locale`. It takes a language tag with a hyphen, such as `es-ES`:

```rs title="src/admin/mod.rs"
.formatting_locale("es-ES")
```

If your team is spread over several countries, you may choose a format for each request with `formatting_locale_with`. In this example, it follows the user's browser:

```rs title="src/admin/mod.rs"
.formatting_locale_with(|request: &Request, _user: Option<&User>| {
    let format = request
        .header("accept-language")?
        .split([',', ';'])
        .next()?;
    Some(format.trim().to_owned())
})
```

If your function returns nothing, or something that isn't a language tag, Halogen uses the format of the panel, and then the language of the page. In your own code, read it from `halogen::i18n::formatting_locale()`.

The format never changes the currency. An order in dollars stays in dollars, because the field names its currency:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};

use crate::models::Order;

fn form(form: Form<Order>) -> Form<Order> {
    form.components([TextInput::new(Order::total).money("USD").required()])
}
```

## Available methods

These methods belong to the panel:

| Option | Method | Does |
|---|---|---|
| Language | `locale`, `locale_with` | Set the panel's language, or decide for each request. |
| Messages | `translations` | Add a language or change its messages. |
| Choice | `locales`, `on_locale_changed` | Offer languages in the user menu and save the choice. |
| Notifications and emails | `preferred_locale_with` | Choose the language of the person who receives one. |
| Content | `content_locale`, `translation_driver` | Name the languages of your records and where they are stored. |
| Time zone | `timezone`, `timezone_with` | Set the zone for everyone or for each user. |
| Number format | `formatting_locale`, `formatting_locale_with` | Set the format for everyone or for each user. |

These are for your own code:

| Option | Method | Does |
|---|---|---|
| Labels | `Label::with`, `Label::count` | Give Halogen a text with a value or a number. |
| Texts | `lang::get!`, `lang::choice!` | Translate a text at once. |
| Current values | `locale`, `timezone`, `formatting_locale`, `chosen_locale` | Read what applies to the request. |
