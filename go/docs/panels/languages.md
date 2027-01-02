# Languages & Time Zones

Translate the panel, let users choose their language, and show dates and numbers the way they expect.

## Introduction

By default, a panel speaks English. You may choose another language using the `Locale` method. Vietnamese is included as well, so you only have to name it:

```go title="admin/panel.go"
Locale("vi")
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

Fill in the empty messages, by hand or with a coding agent. Leave words that start with a colon, such as `:count`, as they are, because Halogen replaces them with a value. Then name the language with `Locale`, as you do for Vietnamese.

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

Run the command on the machine that builds your application. The words are in Halogen's source code, which the `go` command finds, and your binary leaves them out.

### Correcting a word

If a word is wrong, change it in your own file first. To correct it for everyone, open the language in [the `lang` directory](https://github.com/halogenhq/halogen/tree/main/lang) of Halogen's repository, edit the line on GitHub and propose the change as a pull request. Say where in the panel you saw it. A check makes sure that every placeholder and every plural form is still there.

If you read the language well and have been through the whole file, add your GitHub name to `reviewers.json` beside it, and to the table above. To bring a language that isn't in the list, send a file in the same form.

### Translating by key

You may also pass messages to the panel itself, using the `Translations` method. It takes the language and the messages as JSON:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// spanish is the team's Spanish messages of Halogen's catalog, in the order
// that they meet them.
var spanish = []byte(`{
	"resources.created": "Creado",
	"auth.throttled.one": "Reinténtalo en :count segundo.",
	"auth.throttled.other": "Reinténtalo en :count segundos."
}`)

// Panel shows the panel in Spanish.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Translations("es", spanish).
		Locale("es")
}

```

Here each message has a key of its own, so two messages with the same English text may have different translations. The [list of messages](../shared/catalog-and-icons.md) shows all keys with their English text. If your file in `lang` has the message too, the one you pass to `Translations` is used.

A message that contains a number has one form for each case of the language. English has `one` and `other`. Other languages may have more, or `other` alone.

A coding agent can fill this file for you. Ask it to translate each key, and to keep the words that start with a colon as they are. Then let someone who speaks the language read the panel.

If a message is missing, the user sees it in English. If a key doesn't exist, the application doesn't start, so you notice a typing mistake.

If a language of the panel has no messages at all, the whole panel is in English. The [`halogen:doctor`](../production/health-checks.md#settings) command tells you. It also names each translation that lost a word such as `:count`.

### Languages written from right to left

For a language such as Arabic, set `layout.direction` to `rtl`. The whole panel then turns around, with the sidebar on the right. A color, a time, a code or a name in English still reads from left to right:

```go title="admin/panel.go"
Translations("ar", []byte(`{"layout.direction": "rtl"}`)).
Locale("ar")
```

### Changing single messages

You may use the same method to change the wording of a language that the panel has already. Only list the messages you want to change:

```go title="admin/panel.go"
Translations("en", []byte(`{"resources.created": "Saved to the shop."}`))
```

### Naming your columns

Halogen names a field after its column, such as **Stock** for `stock`. To translate these names, use the key `validation.attributes` followed by the column:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// columns is what the team calls the products' columns in Spanish, which
// their fields, columns, filters and validation messages read.
var columns = []byte(`{
	"validation.attributes.name": "nombre",
	"validation.attributes.price": "precio",
	"validation.attributes.stock": "existencias"
}`)

// Panel shows the panel in Spanish, the products' columns named in it.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Translations("es", columns).
		Locale("es")
}

```

The name then appears everywhere: on fields, in tables and filters, and in validation messages.

## Letting users choose their language

If your team speaks more than one language, list them using `Locales`. The user menu then offers them in this order:

```go title="admin/panel.go"
Translations("es", []byte(`{"resources.created": "Creado"}`)).
Locales("en", "es").
// The member's saved choice, or else the one this browser keeps.
LocaleFunc(func(r *web.Request, user *models.User) (string, error) {
	if user != nil && user.Locale != nil {
		return *user.Locale, nil
	}
	return i18n.ChosenLocale(r), nil
}).
OnLocaleChanged(func(ctx context.Context, user *models.User, locale string) error {
	return model.Update(ctx, user, db.Values{"locale": locale})
})
```

The choice appears when you list at least two. The panel's own language must be one of them. A user may switch at any time without losing what they typed.

By default, the browser remembers the choice in a cookie. If it should follow the user to another computer, save it in `OnLocaleChanged`, as this example does.

### Deciding the language yourself

You may decide the language of each request using the `LocaleFunc` method. It receives the request and the user, who may be missing on the login page. In this example, a user's saved language comes first, and the language of their browser second:

```go title="admin/panel.go"
Translations("es", []byte(`{"resources.created": "Creado"}`)).
LocaleFunc(func(r *web.Request, user *models.User) (string, error) {
	if user != nil && user.Locale != nil {
		return *user.Locale, nil
	}
	language, _, _ := strings.Cut(r.Header.Get("Accept-Language"), ",")
	language, _, _ = strings.Cut(language, ";")

	return strings.TrimSpace(language), nil
})
```

Halogen looks for the language you return. If the panel doesn't have `vi-VN`, it tries `vi`, and then the panel's own language. In your own code, read the language of the request from `i18n.Locale(ctx)`.

Your function replaces the cookie. If the menu's choice should still count, read it with `i18n.ChosenLocale`, as the first example does.

### Writing to a user in their language

A notification often goes to someone other than the person who caused it. You may write it in the language of the person who reads it using `PreferredLocaleFunc`:

```go title="admin/panel.go"
PreferredLocaleFunc(func(_ context.Context, user *models.User) string {
	if user.Locale == nil {
		return ""
	}

	return *user.Locale
})
```

Halogen's own emails follow it too, such as a sign-in code, a password reset or a mention. If a user has no language, a mention or a reply is in the language of the panel. Everything else is in the language of the request that sent it.

If your user model has a `PreferredLocale` method, as Laravel reads it for a mail, you may leave the option out.

The texts of these emails are in the [list of messages](../shared/catalog-and-icons.md) under `mail`, so you may [change or translate them](#translations) like any other.

The emails for a password reset and for verifying an address are Laravel's own. Write their English text and your translation in your file in the `lang` directory.

## Translating your own texts

Your panel also has texts that you wrote, such as the label of a column. Write them in English, as in the rest of your panel:

```go title="admin/products.go"
return table.New(table.NewTextColumn(&p.Stock).Label("In stock"))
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

A file in `lang` doesn't add a language to the panel by itself. The panel speaks the languages that you name with `Locale`, `Locales` or `Translations`.

Pass the files to your application as `Translations` in `laravel.Options`, as [Laravel's guide](https://laravel.com/go/docs/0.x/localization) shows.

You may translate the name of a model in the same way. Halogen makes "Products" out of "Product", and each of them has a translation of its own in the file.

### Finding what is missing

The [`halogen:doctor`](../reference/commands.md#halogendoctor) command lists every text that a language of your panel leaves in English. Run it before you deploy, and add what it finds to the file.

### Filling in a value

A text may contain a value or a number. You give them together with the text, using `LabelWith` and `LabelCount`. For a number, write the singular and the plural:

```go title="admin/texts.go"
import (
	"halogenhq.dev/halogen/i18n"

	"shop/models"
)

func labels(product *models.Product, units int) []i18n.Label {
	return []i18n.Label{
		i18n.LabelWith("SKU :code", "code", product.SKU),
		i18n.LabelCount(units, ":count unit left", ":count units left"),
	}
}

```

In the file, the plural is the key, and its value has one form for each case of the language.

### Reading a text in your code

The labels above are translated when the page is shown. If you need the text itself, such as for a notification or a file, use Laravel's `lang.Get` and `lang.Choice`:

```go title="admin/widgets/low_stock.go"
import (
	"context"

	"go.laravel.com/lang"

	"shop/models"
)

// lowStock is "1 unit left" or "3 units left" in English, "Queda 1 unidad" or
// "Quedan 3 unidades" in Spanish.
func lowStock(ctx context.Context, units int) string {
	return lang.Choice(ctx, units, ":count unit left", ":count units left")
}

func sku(ctx context.Context, product *models.Product) string {
	return lang.Get(ctx, "SKU :code", "code", product.SKU)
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

Your records may be in other languages than the panel. If you use [translatable fields](../forms/translatable-fields.md), name the languages that your team writes in using `ContentLocale`:

```go title="admin/panel.go"
// The store sells in English and Vietnamese, whatever language the team reads.
ContentLocale("en", "English").
ContentLocale("vi", "Vietnamese").
TranslationDriver(translations{}).
```

The first one is the main language. A `TranslationDriver` decides where the translations are stored, and the page about translatable fields explains how to write one.

## Setting the time zone

Your database should store times in UTC. By default, Halogen shows them in UTC. You may set another zone for the whole panel using `Timezone`. Write its IANA name, such as `Europe/Madrid`:

```go title="admin/panel.go"
Timezone("America/New_York")
```

Tables, forms, filters, exports and the days of your charts then use this zone. What you store doesn't change. A date without a time, such as a birthday, isn't converted.

If your team works from several places, you may use the zone of each user with `TimezoneFunc`:

```go title="admin/panel.go"
Timezone("America/New_York").
TimezoneFunc(func(user *models.User) string {
	if user.Timezone == nil {
		return ""
	}
	return *user.Timezone
})
```

A user without a zone, or with a name that doesn't exist, gets the panel's. If the panel's own zone doesn't exist, the application doesn't start.

### Using one zone for a field

Sometimes everyone should read the same time, wherever they are. For example, an order is placed at the time of the store. You may set the zone on the column:

```go title="admin/orders.go" preview="A table of orders with a Placed at column, whose dates and times are those of New York."
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Placed shows when the order was placed, on New York time.
func Placed(o *models.Order) *table.TextColumn {
	return table.NewTextColumn(&o.PlacedAt).DateTime().Timezone("America/New_York")
}

```

Do the same on the field, so that the form and the table agree:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// PlacedAt is the order's placing time, picked on New York time.
func PlacedAt(o *models.Order) *form.DateTimePicker {
	return form.NewDateTimePicker(&o.PlacedAt).Timezone("America/New_York").Required()
}

```

### Reading the zone in your code

Your own code may need the zone too, such as to say on which day an order was placed. You get the zone of the current request from `i18n.Timezone(ctx)`:

```go title="widgets/orders_by_day.go"
import (
	"context"

	"halogenhq.dev/halogen/i18n"

	"shop/models"
)

// PlacedOn returns the local calendar day the order was placed on, with
// English weekday and month names.
func PlacedOn(ctx context.Context, order *models.Order) string {
	return order.PlacedAt.In(i18n.Timezone(ctx)).Format("Monday 2 January")
}

```

## Setting the number format

By default, numbers, prices and dates follow the language of the panel. English writes `1,234.50`, and Spanish writes `1.234,50`.

If your team reads the panel in English but writes numbers as in Spain, you may choose the format on its own using `FormattingLocale`. It takes a language tag with a hyphen, such as `es-ES`:

```go title="admin/panel.go"
FormattingLocale("es-ES")
```

If your team is spread over several countries, you may choose a format for each request with `FormattingLocaleFunc`. In this example, it follows the user's browser:

```go title="admin/panel.go"
FormattingLocaleFunc(func(r *web.Request, _ *models.User) (string, error) {
	format, _, _ := strings.Cut(r.Header.Get("Accept-Language"), ",")
	format, _, _ = strings.Cut(format, ";")

	return strings.TrimSpace(format), nil
})
```

If your function returns nothing, or something that isn't a language tag, Halogen uses the format of the panel, and then the language of the page. In your own code, read it from `i18n.FormattingLocale(ctx)`.

The format never changes the currency. An order in dollars stays in dollars, because the field names its currency:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// OrderForm is the order's form, whose total reads an amount of dollars as
// the formatting locale writes it.
func OrderForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Total).Money("USD").Required())
}

```

## Available methods

These methods belong to the panel:

| Option | Method | Does |
|---|---|---|
| Language | `Locale`, `LocaleFunc` | Set the panel's language, or decide for each request. |
| Messages | `Translations` | Add a language or change its messages. |
| Choice | `Locales`, `OnLocaleChanged` | Offer languages in the user menu and save the choice. |
| Notifications and emails | `PreferredLocaleFunc` | Choose the language of the person who receives one. |
| Content | `ContentLocale`, `TranslationDriver` | Name the languages of your records and where they are stored. |
| Time zone | `Timezone`, `TimezoneFunc` | Set the zone for everyone or for each user. |
| Number format | `FormattingLocale`, `FormattingLocaleFunc` | Set the format for everyone or for each user. |

These are for your own code:

| Option | Method | Does |
|---|---|---|
| Labels | `LabelWith`, `LabelCount` | Give Halogen a text with a value or a number. |
| Texts | `lang.Get`, `lang.Choice` | Translate a text at once. |
| Current values | `Locale`, `Timezone`, `FormattingLocale`, `ChosenLocale` | Read what applies to the request. |
