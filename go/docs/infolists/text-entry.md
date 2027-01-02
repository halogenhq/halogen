# Text Entry

Show a record's text, dates, amounts and lists, or a value from related records and other services.

## Introduction

A text entry shows a value of the record as text. For example, to show a customer's name, pass its field to `entries.NewTextEntry`:

```go title="admin/customers.go" preview="An entry labelled Name showing Ethan Carter."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers shows a customer's name.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required(),
			)
		}).
		Infolist(func(c *models.Customer) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&c.Name),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

```

You may change how a value looks without changing what you store. For example, a status may appear as a badge and a total as an amount in dollars.

For labels, placeholders, links and access, see [entries](entries.md). If you know the [text column](../tables/text-column.md) of a table, most of its methods work the same way here.

## Adding text before or after a value

You may put a number sign before an order number using `Prefix`:

```go title="admin/orders.go" preview="An order number showing as #10263."
entries.NewTextEntry(&o.Number).Prefix("#"),
```

To name the unit of a quantity, use `Suffix`. Halogen adds no space, so start the text with one:

```go title="admin/products.go" preview="A stock of 25 units."
entries.NewTextEntry(&p.Stock).Numeric(0).Suffix(" units"),
```

## Showing a badge

You may put a value in a badge using `Badge`. Give each stored value a name using `Labels` and a color using `Colors`, or let an [enum](../resources/enums.md) bring both:

```go title="admin/orders.go" preview="A Shipped badge in the primary color."

// StatusInfolist shows the status as a badge in its color.
func StatusInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.Status).
			Badge().
			EnumLabels(models.OrderStatuses...).
			EnumColors(models.OrderStatuses...),
	)
}

```

Here, `EnumLabels` and `EnumColors` read the label and the color of each `OrderStatus`. You may also name a single value, such as `table.ValueLabel(models.OrderStatusShipped, "On its way")`.

A badge is gray unless you give its value a color. If you name the same value twice, Halogen uses the last name.

To put an icon in the badge of each value, use `EnumIcons`, or `Icons` with pairs from `table.ValueIcon`:

```go title="admin/orders.go" preview="A Shipped badge with a truck before its name."

// StatusIconInfolist shows the status as a badge with its icon.
func StatusIconInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.Status).
			Badge().
			EnumLabels(models.OrderStatuses...).
			EnumColors(models.OrderStatuses...).
			EnumIcons(models.OrderStatuses...),
	)
}

```

If every value should have the same color, use `Color`. It also works on text without a badge:

```go title="admin/products.go" preview="The name Aria Wireless Headphones in green."

// GreenNameInfolist shows the name in green.
func GreenNameInfolist(p *models.Product) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&p.Name).Color(schema.ColorSuccess))
}

```

A color from `Colors` takes precedence over this one.

## Showing a person's avatar

If an entry names a person, you may show their initials before the name using `Avatar`:

```go title="admin/customers.go" preview="The initials EC before Ethan Carter."

// PersonInfolist shows the customer's initials before the name.
func PersonInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Name).Avatar())
}

```

Halogen picks the avatar's color from the name, so a person has the same color everywhere in the panel.

## Adding an icon

You may show an icon before the value using `Icon`:

```go title="admin/orders.go" preview="A map pin before United States."
entries.NewTextEntry(&o.ShippingCountry).
	Label("Ships to").
	Icon(schema.IconMapPin),
```

The icon is muted by default. To give it a color, use `IconColor`:

```go title="admin/orders.go" preview="A green map pin before United States."

// GreenPinInfolist colors the destination's pin.
func GreenPinInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.ShippingCountry).
		Icon(schema.IconMapPin).
		IconColor(schema.ColorSuccess))
}

```

To put it after the value, use `IconPosition`:

```go title="admin/orders.go" preview="United States followed by a map pin."

// PinAfterInfolist puts the pin after the destination.
func PinAfterInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.ShippingCountry).
		Icon(schema.IconMapPin).
		IconPosition(schema.IconPositionAfter))
}

```

If the icon should replace the text, use an [icon entry](icon-entry.md).

## Formatting numbers and prices

You may group the digits of a number using `Numeric`. Pass the number of decimal places to show:

```go title="admin/products.go" preview="A price of 249.00 without a currency sign."

// PriceInfolist shows the price with two decimal places.
func PriceInfolist(p *models.Product) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&p.Price).Numeric(2))
}

```

For money, pass a three-letter ISO 4217 currency code to `Money`:

```go title="admin/orders.go" preview="A total of $378.00."
entries.NewTextEntry(&o.Total).Money("USD"),
```

If your records are in several currencies, pass a function to `MoneyFunc` and return the code for the record. If your model keeps the code in a column, return that column. Here, an order is charged in the currency of the country it ships to:

```go title="admin/orders.go" preview="A total of £129.00 for an order to the United Kingdom."
entries.NewTextEntry(&o.Total).MoneyFunc(func(o *models.Order) string {
	switch o.ShippingCountry {
	case "United Kingdom":
		return "GBP"
	case "France":
		return "EUR"
	default:
		return "USD"
	}
}),
```

If the function returns an empty string, the amount uses the currency you passed to `Money`. Without one, it shows as a plain number.

If your column stores amounts in cents, or in the smallest unit of another currency, add `MinorUnits`. Then `500` is $5.00 in dollars and ¥500 in yen.

By default, Halogen uses the currency's own decimal places. A price in yen or dong has none. You may change them by adding `Numeric`:

```go title="admin/orders.go" preview="A total of $378 without the cents."
entries.NewTextEntry(&o.Total).Money("USD").Numeric(0),
```

### Choosing a locale

By default, a number follows the [language of the viewer](../panels/languages.md). If its format should stay the same for everyone, pass a BCP 47 language tag to `Locale`. Here, the total is in euros and uses German punctuation:

```go title="admin/orders.go" preview="A total of 378,00 € in the German format."

// EuroTotalInfolist writes the total as German does, whatever the viewer's
// language.
func EuroTotalInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.Total).Money("EUR").Locale("de-DE"))
}

```

A currency or a locale only changes how the number looks. Halogen doesn't convert the amount.

## Formatting dates and times

By default, a timestamp shows its date and time. To show the date alone, use `Date`:

```go title="admin/orders.go" preview="Placed at showing Nov 14, 2026."

// PlacedDayInfolist shows the day the order was placed.
func PlacedDayInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.PlacedAt).Date())
}

```

To ask for both parts explicitly, use `DateTime`:

```go title="admin/orders.go" preview="Shipped at showing Nov 15, 2026, 4:05 PM."
entries.NewTextEntry(&o.ShippedAt).
	DateTime().
	Placeholder("Not shipped yet"),
```

To show the time of a timestamp alone, use `Time`:

```go title="admin/orders.go" preview="Placed at showing 9:30 AM."

// PlacedTimeInfolist shows the time of day the order was placed.
func PlacedTimeInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.PlacedAt).Time())
}

```

The same method shows a time of day that has no date. The field holds it as text, such as `18:30:00`. For example, a customer may ask the courier to come after 6:30 PM:

```go title="admin/orders.go" preview="Deliver after showing 6:30 PM."
entries.NewTextEntry(&o.DeliverAfter).Time(),
```

The field must hold the right kind of value. An order number is text, so you can't show it as a date:

```go title="admin/orders.go"

// InvalidDate shows the boot's problem with a date on a string.
func InvalidDate(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.Number).DateTime())
}

```

When the panel registers, Halogen reports:

```text
laravel: the package *halogen.Panel[shop/models.User]: admin/orders.go:18: halogen: the admin panel's orders resource: its infolist: the number entry, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```

### Choosing how much detail to show

By default, dates use the medium style and times use the short style. To spell out the month, pass the long style to `DateStyle`:

```go title="admin/orders.go" preview="Placed at showing November 14, 2026."

// LongDateInfolist spells out the month of the day placed.
func LongDateInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.PlacedAt).
		Date().
		DateStyle(schema.DateStyleLong))
}

```

To include the seconds, pass the medium style to `TimeStyle`:

```go title="admin/orders.go" preview="Placed at showing 9:30:00 AM."

// SecondsInfolist shows the time placed with its seconds.
func SecondsInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.PlacedAt).
		Time().
		TimeStyle(schema.DateStyleMedium))
}

```

### Showing how long ago something happened

If the age of an order matters more than its date, use `Since`. It shows a relative time such as **3 days ago**. If the moment is more than 30 days away, it shows the day, such as **Nov 11**, and adds the year if it isn't this one:

```go title="admin/orders.go" preview="Placed at showing when the order came in."
entries.NewTextEntry(&o.PlacedAt).Since(),
```

You may keep the exact moment within reach using `DateTimeTooltip`. It appears when someone hovers over the value or focuses it:

```go title="admin/orders.go"
entries.NewTextEntry(&o.PlacedAt).Since().DateTimeTooltip(),
```

You may also show the date alone using `DateTooltip` or the time alone using `TimeTooltip`. If the entry shows the date itself, `SinceTooltip` adds the relative time:

```go title="admin/orders.go"

// DateTooltipsInfolist shows another format of each time on hover.
func DateTooltipsInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.PlacedAt).Since().DateTooltip(),
		entries.NewTextEntry(&o.ShippedAt).Date().TimeTooltip(),
		entries.NewTextEntry(&o.CreatedAt).DateTime().SinceTooltip(),
	)
}

```

### Choosing a time zone

By default, a timestamp uses the [panel's time zone](../panels/languages.md#time-zones), which is UTC until you set another. You may also let each user have their own.

If the time at the warehouse matters, pass an IANA time zone name to `Timezone`:

```go title="admin/orders.go" preview="Shipped, warehouse time showing Nov 15, 2026, 10:05 AM."
entries.NewTextEntry(&o.ShippedAt).
	Label("Shipped, warehouse time").
	DateTime().
	Timezone("America/Chicago"),
```

A calendar date or a time of day has no time zone to convert, so Halogen rejects a time zone on either kind of field.

## Showing phone numbers

If your team enters phone numbers with a [phone input](../forms/phone-input.md), use `Phone` to group the digits and to call the number with a click:

```go title="admin/customers.go" preview="A customer’s Phone showing +1 415 555 0142 as a link."

// PhoneInfolist shows a customer's number with a link that calls it.
func PhoneInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Phone).Phone(schema.PhoneFormatInternational))
}

```

The `PhoneFormatNational` format leaves out the calling code, as in `(415) 555-0142`. If the entry has a link or a tooltip of its own, it keeps that in place of the call. Text that isn't a phone number stays as it is.

## Showing names in place of codes

If you store a two-letter country code such as `US`, you may show the country's name in the viewer's language using `CountryName`:

```go title="admin/customers.go" preview="A customer’s country showing United States for the code US."

// CountryNameInfolist shows the name of the customer's country.
func CountryNameInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Country).CountryName())
}

```

For a currency code, `CurrencyName` shows the currency's name and its code:

```go title="admin/orders.go" preview="US Dollar (USD) for the code USD."
entries.NewComputedTextEntry("currency", func(_ context.Context, _ *models.Order) string { return "USD" }).
	CurrencyName(),
```

You may also name a language using `LanguageName` and a time zone using `TimeZoneName`. A time zone also shows its offset from UTC:

```go title="admin/team.go" preview="Spanish as the locale and Europe/Madrid with its offset as the time zone."
entries.NewTextEntry(&u.Locale).LanguageName(),
entries.NewTextEntry(&u.Timezone).TimeZoneName(),
```

If the browser doesn't know a code, the entry shows the stored value.

## Fitting long text

By default, long text continues on another line and keeps its own line breaks. You may cut it after a number of characters using `Limit`:

```go title="admin/products.go" preview="The name cut to Aria Wirel and an ellipsis."

// ShortNameInfolist cuts the name after ten characters.
func ShortNameInfolist(p *models.Product) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&p.Name).Limit(10))
}

```

To cut it at the end of a word, use `Words`. In both cases, hovering over the text shows the full value:

```go title="admin/products.go" preview="The name cut to Aria Wireless and an ellipsis."

// TwoWordsInfolist cuts the name after two words.
func TwoWordsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&p.Name).Words(2))
}

```

If you'd rather limit the height, pass the number of lines to `LineClamp`:

```go title="admin/orders.go" preview="The first line of a delivery note, ending in an ellipsis."

// NotesLineInfolist shows the first line of the notes in one column.
func NotesLineInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.Notes).LineClamp(1).ColumnSpan(1))
}

```

To keep a value on one line, use `WithoutWrap`. If the text is too long, it ends in an ellipsis:

```go title="admin/orders.go" preview="A delivery note on one line, ending in an ellipsis."
entries.NewTextEntry(&o.Notes).WithoutWrap().ColumnSpan(1),
```

Each limit must be at least one.

### Changing the size, weight and font

By default, an entry uses small text at a normal weight. You may make a value stand out like a heading using `Size` and `Weight`:

```go title="admin/products.go" preview="The name Aria Wireless Headphones in large, semibold text."
entries.NewTextEntry(&p.Name).
	Size(schema.TextSizeLG).
	Weight(schema.FontWeightSemibold),
```

A monospace font helps your team tell similar codes apart. Choose one using `FontFamily`, and add a copy button using `Copyable`:

```go title="admin/products.go" preview="The SKU AUD-1001 in a monospace font beside a copy button."
entries.NewTextEntry(&p.SKU).
	Label("SKU").
	FontFamily(schema.FontFamilyMono).
	Copyable(),
```

## Showing a list

If the field holds a list, the entry separates its items with commas. To give each item its own line, use `List`:

```go title="admin/customers.go" preview="Tags showing wholesale and vip on two lines."

// TagLinesInfolist puts each of the customer's tags on a line.
func TagLinesInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Tags).List())
}

```

To put a bullet before each item, use `Bulleted`:

```go title="admin/customers.go" preview="Tags showing wholesale and vip as two bullet points."

// TagBulletsInfolist shows the customer's tags as bullet points.
func TagBulletsInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Tags).Bulleted())
}

```

If you store the items in one string, pass the text between them to `Separator`. Here, each keyword gets a badge:

```go title="admin/products.go" preview="Four gray badges for over-ear, noise cancelling, bluetooth and travel."
entries.NewTextEntry(&p.Keywords).
	Separator(",").
	Badge().
	Placeholder("No keywords"),
```

### Limiting the number of items

To show the first few items and count the others, pass a number to `LimitList`:

```go title="admin/customers.go" preview="Two tags, wholesale and vip, followed by a count of two more."
entries.NewTextEntry(&c.Tags).LimitList(2),
```

You may let your team reveal the other items and hide them again using `ExpandableLimitedList`:

```go title="admin/customers.go" preview="Five order numbers in badges above a button that shows two more."
entries.NewRelationshipTextEntry(&c.Orders, func(o *models.Order) *string { return &o.Number }).
	Label("Orders").
	Badge().
	Prefix("#").
	LimitList(5).
	ExpandableLimitedList(),
```

`Bulleted` and `ExpandableLimitedList` need a list field, a list that you calculate or a relationship to many records. The panel fails to start if you use them on a single value. On text with a separator, use `List` and `LimitList`.

## Showing formatted text

If your notes are written in Markdown, you may show them with their formatting using `Markdown`:

```go title="admin/orders.go" preview="A delivery note with front desk in bold above two bullet points."

// MarkdownNotesInfolist renders the notes' Markdown across the grid.
func MarkdownNotesInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.Notes).Markdown().ColumnSpanFull())
}

```

If the field already holds HTML, use `HTML`:

```go title="admin/products.go" preview="A description with active noise cancelling in bold above two bullet points."
entries.NewTextEntry(&p.Description).
	HTML().
	Placeholder("Not written yet").
	ColumnSpanFull(),
```

In both cases, the server removes any HTML that the [rich editor](../forms/rich-editor.md) doesn't allow before it sends the text.

You may also place the entry [in a form](entries.md#using-an-entry-in-a-form), beside the field that edits the same text. It shows the text that is saved, so it follows your changes after you save them. If the field is [translatable](../forms/translatable-fields.md), the entry doesn't format the text.

### Showing images from a disk

A rich editor saves its images on a disk and keeps their paths in the HTML. To show them, pass the editor's disk to `FileAttachmentsDisk`:

```go title="admin/products.go" preview="A description with a drawing of the headphones between two paragraphs."
entries.NewTextEntry(&p.Description).
	HTML().
	FileAttachmentsDisk("s3").
	FileAttachmentsVisibility(schema.FileVisibilityPublic),
```

By default, images on the `public` disk have public URLs. On other disks, Halogen signs URLs that last 30 minutes. A private disk doesn't work with a column of a related record.

In this example, anyone may read the bucket, so `FileAttachmentsVisibility` asks for public URLs. If you set the visibility without naming a disk, Halogen uses the default disk. Both methods need `HTML`, and the panel fails to start without it.

### Showing custom blocks

If the rich editor has [custom blocks](../forms/rich-editor.md#showing-blocks-on-the-view-page), name each one on the entry using `CustomBlock`. The entry leaves out any block that you don't name. This method needs `HTML` too.

## Showing translated text

Your team chooses a content language on the page. To show a [translated field](../forms/translatable-fields.md) in that language, use `Translatable`:

```go title="admin/products.go" preview="A product summary in Spanish."
entries.NewTextEntry(&p.Summary).Translatable(),
```

The panel needs its content languages and a translation driver that handles the field. Halogen checks both when the panel registers. If a translation is missing and the driver falls back to another language, the entry names that language.

## Reading related records

You may show a field of a related record using `entries.NewTextEntry`. Point at the field through the relationship. For a relationship to several records, `entries.NewRelationshipTextEntry` takes the relationship and a function that returns the field. Here, the product shows its category's name:

```go title="admin/products.go" preview="A category of Headphones."
entries.NewTextEntry(&p.Category.Name).
	Label("Category"),
```

If the relationship holds many records, the entry shows a list. The [methods for lists](#showing-a-list) work on it too.

This entry only works in an infolist, because a form doesn't load related records.

Pass a pointer to the relationship and the name of the column. Halogen checks the column when the panel registers.

### Peeking at the related record

While your team looks at an order, they may need the customer's phone number. You may show more of the related record in a small card using `Peek`, so nobody has to leave the page:

```go title="admin/orders.go" preview="A card open below Ethan Carter that shows the name, email, phone and country of the customer, and the date they joined."
entries.NewTextEntry(&o.Customer.Name).
	Label("Customer").
	Peek(),
```

The name has a dotted line below it. The card opens when someone rests the pointer on the name, focuses it or presses it. If the entry also has a link or a tooltip, a button beside the name opens the card.

The card shows the infolist of the customer's own resource, without its actions and the sections that [load later](entries.md#loading-a-section-later). Someone who may not view the customer sees the name alone.

To show only a few values, choose them with the `PeekFunc` method. They appear in the order you name them:

```go title="admin/orders.go" preview="The same card with the email and phone of the customer alone."
entries.NewTextEntry(&o.Customer.Name).
	Label("Customer").
	PeekFunc(func(c *models.Customer) *entries.Peek { return entries.NewPeek(&c.Email, &c.Phone) }),
```

Each value must be an entry of the customer's infolist, and it keeps the label and the format it has there. You may also choose a related, calculated or counted value, as with the [peek of a column](../tables/relationship-columns.md#peeking-at-the-related-record).

A peek needs a relationship to one record, whose model has a resource with an infolist. Halogen checks this when the panel starts.

### Counting and adding up records

You may also show a summary of the related records. Each method takes the relationship. All but the count and the check also take a function that returns the field to use:

- `entries.NewCountTextEntry` shows how many records there are.
- `entries.NewSumTextEntry` adds up a field.
- `entries.NewAvgTextEntry` shows the average of a field.
- `entries.NewMaxTextEntry` shows the largest value of a field, such as the last date.
- `entries.NewMinTextEntry` shows the smallest.
- `entries.NewExistsTextEntry` shows whether there are any records.

Here, an order shows a summary of its lines:

```go title="admin/orders.go" preview="Two order lines, two units, an average line price of $189.00 and Yes for Has items."

// LinesInfolist counts an order's lines and units, averages their prices and
// says whether it has any.
func LinesInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewCountTextEntry(&o.Items).Label("Order lines"),
		entries.NewSumTextEntry(&o.Items, func(o *models.OrderItem) *int32 { return &o.Quantity }).Label("Units"),
		entries.NewAvgTextEntry(&o.Items, func(o *models.OrderItem) *numeric.Decimal { return &o.UnitPrice }).
			Label("Average line price").
			Money("USD"),
		entries.NewExistsTextEntry(&o.Items).Label("Has items"),
	)
}

```

If there are no records, the sum is zero, and the average, the largest and the smallest value show their placeholder.

The model needs a field for each result. Name it after the relationship, the calculation and the field, then add the tag that Halogen fills it from:

| Field | Type | Tag |
|---|---|---|
| `ItemsCount` | `*int64` | `model:"count"` |
| `ItemsSumQuantity` | `*int64` | `model:"sum=items.quantity"` |
| `ItemsAvgUnitPrice` | `*float64` | `model:"avg=items.unit_price"` |
| `ItemsMaxUnitPrice` | A pointer to the field's type | `model:"max=items.unit_price"` |
| `ItemsMinUnitPrice` | A pointer to the field's type | `model:"min=items.unit_price"` |
| `ItemsExists` | `*bool` | `model:"exists=items"` |

If the panel has a resource for the related records, Halogen only counts those the user may list. Someone who can't list them receives no number at all.

## Calculating a value

You may work out a value from the record using `entries.NewComputedTextEntry`. Give the entry a name, then a function that returns the value. Here, the margin is the price without the cost:

```go title="admin/products.go" preview="A margin of $130.50."
entries.NewComputedTextEntry("margin", func(_ context.Context, product *models.Product) *numeric.Decimal {
	if product.Cost == nil {
		return nil
	}
	return new(product.Price.Sub(*product.Cost))
}).
	Money("USD").
	Placeholder("No cost set").
	VisibleFor(policies.ViewProductCost),
```

The function runs on the server. To show the placeholder, return nil. A margin gives away the cost, so it uses [the same ability](entries.md#deciding-who-sees-a-value).

## Loading a value from another service

If the value comes from another service, use `entries.NewLoadedTextEntry`. The first function returns the key to look up, and the second one loads the values. Here, the carrier knows where the parcel is:

```go title="admin/orders.go" preview="Order 10263 beside a delivery that reads Out for delivery."
import (
	"context"

	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// DeliveryInfolist shows an order's number with where the carrier has it.
func DeliveryInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.Number),
		entries.NewLoadedTextEntry("delivery", func(o *models.Order) string { return o.Number }, deliveries).
			Placeholder("Not with the carrier"),
	)
}

// deliveries asks the carrier where the orders are, by their numbers.
func deliveries(ctx context.Context, numbers []string) (map[string]string, error) {
	return httpclient.JSON(numbers).PostJSON[map[string]string](ctx, "https://api.carrier.example/tracking")
}

```

The second function, `deliveries`, receives a list of keys and returns a value for each. You may share it with a [column that loads a page of values](../tables/relationship-columns.md) at once. On the View page, the list holds one key. If the answer leaves the key out, the entry shows its placeholder.

If a [plugin](../plugins/index.md) stores a value in its own table, you may show it using `entries.NewRelatedTextEntry`. Pass a pointer to the model's field that the plugin fills. Here, the products show the reorder point of a stock plugin in both a column and an entry:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"

	"shop/admin/plugins"
	"shop/models"
	"shop/policies"
)

// ReorderTable lists each product with its reorder point.
func ReorderTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewRelatedTextColumn[models.Product, *int]("reorder_below", plugins.ReorderPoints{}).
			Label("Reorder below").
			Placeholder("Default").
			VisibleFor(policies.CreateProduct),
	)
}

// ReorderInfolist shows the reorder point that the form's field holds.
func ReorderInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		entries.NewRelatedTextEntry(&p.ReorderBelow).
			Label("Reorder below").
			Placeholder("Default").
			VisibleFor(policies.CreateProduct),
	)
}

```

The entry gets its value through the plugin's form field, so the resource's form needs that field. A user who can't see the field doesn't see the value here either.

## Available methods

A text entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Value | `NewTextEntry` | Read a field from the record. |
| Affixes | `Prefix`, `Suffix` | Put text before or after the value. |
| Badge | `Badge` | Put each value in a badge. |
| Names and colors | `Labels`, `EnumLabels`, `Colors`, `EnumColors`, `Color` | Name and color each value, or color them all. |
| Icon of each value | `Icons`, `EnumIcons` | Show an icon in each value's badge. |
| Avatar | `Avatar` | Show a person's initials before the name. |
| Icon | `Icon`, `IconColor`, `IconPosition` | Show an icon on either side. |
| Numbers | `Numeric`, `Money`, `MoneyFunc`, `Locale` | Set decimal places, one currency, a currency for each record or a language tag. |
| Minor units | `MinorUnits` | Read an amount stored in cents. |
| Dates | `Date`, `DateTime`, `Time`, `Since` | Show a date, a time, both or the age. |
| Detail | `DateStyle`, `TimeStyle` | Set the length of the date and the time. |
| Hover | `DateTooltip`, `DateTimeTooltip`, `TimeTooltip`, `SinceTooltip` | Show another format on hover and focus. |
| Time zone | `Timezone` | Show a timestamp in one place's time. |
| Phone numbers | `Phone` | Group a phone number and link it to a call. |
| Codes | `CountryName`, `CurrencyName`, `LanguageName`, `TimeZoneName` | Show the name of a code. |
| Length | `Limit`, `Words`, `LineClamp`, `WithoutWrap` | Limit characters, words or lines. |
| Text style | `Size`, `Weight`, `FontFamily` | Change the size, weight or font. |
| Copy | `Copyable` | Add a copy button. |
| Lists | `List`, `Bulleted`, `Separator` | Give each item a line, add bullets or split a string. |
| Long lists | `LimitList`, `ExpandableLimitedList` | Count the other items or let users reveal them. |
| Formatted text | `Markdown`, `HTML` | Show Markdown or HTML. |
| Images in HTML | `FileAttachmentsDisk`, `FileAttachmentsVisibility` | Choose the disk and public or signed URLs. |
| Blocks in HTML | `CustomBlock` | Show a rich editor's custom blocks. |
| Translation | `Translatable` | Follow the content language. |
| Related field | `NewTextEntry`, `NewRelationshipTextEntry` | Read a field from related records. |
| Related card | `Peek`, `PeekFunc` | Show more of the related record in a card. |
| Summary | `NewCountTextEntry`, `NewSumTextEntry`, `NewAvgTextEntry`, `NewMaxTextEntry`, `NewMinTextEntry`, `NewExistsTextEntry` | Count, add up, average or check related records, or show their largest or smallest value. |
| Calculation | `NewComputedTextEntry` | Work out a value from the record. |
| Loading | `NewLoadedTextEntry`, `NewRelatedTextEntry` | Load a value by key or from a plugin's table. |
