# Text Column

Show text, badges, prices, dates and lists, with a description or an action for each row.

## Introduction

A text column shows a value from each record. For example, to show the order number, pass it to `table.NewTextColumn`:

```go title="admin/orders.go" preview="A Number column with orders 10263, 10264 and 10265."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists the order numbers.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required())
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

```

You may change how the value looks without changing what you store. For example, a status can appear as a badge and a total as an amount in dollars.

For headings, visibility and links, see [columns](columns.md). You may also show [related or calculated values](relationship-columns.md) and [summarize a column](summaries.md) below the table.

## Adding a second line

You may show another field below the value using `Description`. Here, the shipping country appears below the order number:

```go title="admin/columns.go" preview="A Number column with each order number over its shipping country in muted text, such as 10263 over United States."

// Destination shows where the order goes.
func Destination(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).Description(&o.ShippingCountry))
}

```

If a user can't see that field, Halogen leaves out the description.

Sometimes the second line depends on several fields. In that case, pass a function to `DescriptionFunc`. It runs on the server for each record, like every function you pass to a column. In this example, the destination appears only after the order has shipped:

```go title="admin/columns.go" preview="Order 10263 with Shipped to United States below it and 10264 without a second line."

// ShippedTo shows the destination once the parcel has shipped.
func ShippedTo(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).DescriptionFunc(func(_ context.Context, order *models.Order) string {
		if order.ShippedAt == nil {
			return ""
		}
		return "Shipped to " + order.ShippingCountry
	}))
}

```

## Adding text before or after a value

You may put a number sign before each order number using `Prefix`:

```go title="admin/columns.go" preview="A Number column with each order number after a # prefix: #10263, #10264 and #10265."

// OrderNumber marks the number with a hash.
func OrderNumber(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).Prefix("#"))
}

```

To put the unit after a quantity, use `Suffix`:

```go title="admin/columns.go" preview="Aria Wireless Headphones with 25 units and Pulse Sport Earbuds with 64 units in the Stock column."

// Units counts the products on hand.
func Units(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock).Numeric(0).Suffix(" units"),
	)
}

```

## Showing a missing value

By default, an empty cell shows a dash. You may explain why a date is missing using `Placeholder`:

```go title="admin/columns.go" preview="A Shipped at column with Nov 15, 2026, 4:05 PM for order 10263 and Not shipped in muted text for the others."

// Shipment explains an absent shipping date.
func Shipment(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.ShippedAt).DateTime().Placeholder("Not shipped"))
}

```

A placeholder appears in muted text. If the column should format a fallback just like any other value, pass it to `Default` instead:

```go title="admin/columns.go" preview="A Phone column with +1 415 555 0142 for the first customer and Not given for the second, who has none."

// Contact supplies a fallback for a missing phone number.
func Contact(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Phone).Default("Not given"))
}

```

For example, a default of zero in a dollar column appears as **$0.00**. Neither method writes to the record.

## Showing badges and labels

You may put a value in a badge using `Badge`:

```go title="admin/columns.go" preview="A Status column with active in a gray badge for both products."

// Status presents the catalog status as a badge.
func Status(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Status).Badge())
}

```

By default, badges are gray. To choose one color for the whole column, use `Color`:

```go title="admin/columns.go" preview="A Country column with United States and United Kingdom in blue badges."

// Market highlights the customer's country.
func Market(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Country).Badge().Color(schema.ColorInfo))
}

```

If your team knows a value by another name, pass the stored value and its label to `Labels`:

```go title="admin/columns.go" preview="A Featured column reading Featured for the headphones and Not featured for the earbuds."

// Featured names both states of the home page flag.
func Featured(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Featured).Labels(
		table.ValueLabel(true, "Featured"),
		table.ValueLabel(false, "Not featured"),
	))
}

```

You may also give each value its own color using `Colors`. If the column holds an [enum](../resources/enums.md), each value may bring both its label and its color:

```go title="admin/columns.go" preview="A Status column of badges with the statuses’ labels and colors: Shipped in the primary color, Processing in blue and Pending in amber."

// Stages uses the status labels and colors.
func Stages(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Status).Badge().EnumLabels(models.OrderStatuses...).EnumColors(models.OrderStatuses...))
}

```

The `EnumLabels` and `EnumColors` methods read them from the enum. For a single value, pass `table.ValueColor(models.OrderStatusPending, schema.ColorWarning)` to `Colors`.

A value without a color uses the column's color.

If the color depends on more than the value, return it from `ColorFunc`, which receives the whole record. In this example, zero appears in red and quantities from one to nine appear in amber:

```go title="admin/columns.go" preview="Three products with a stock of 0 in red, 7 in amber and 64 in the usual text color."

// LowStock distinguishes an empty shelf from a low one.
func LowStock(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock).Numeric(0).ColorFunc(func(product *models.Product) schema.Color {
			switch {
			case product.Stock == 0:
				return schema.ColorDanger
			case product.Stock > 0 && product.Stock < 10:
				return schema.ColorWarning
			default:
				return ""
			}
		}),
	)
}

```

## Showing a person's avatar

If a column names a person, you may show their initials before the name using `Avatar`:

```go title="admin/columns.go" preview="A Name column with the initials EC before Ethan Carter and PT before Poppy Turner."

// People shows each customer's initials before the name.
func People(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Avatar())
}

```

Halogen picks the avatar's color from the name, so a person has the same color everywhere in the panel. On a card, the avatar takes the place of the column's label.

## Adding an icon

You may put an icon before each value using `Icon`:

```go title="admin/columns.go" preview="A Shipping country column with a map pin before United States, United Kingdom and France."

// Country marks the destination with a pin.
func Country(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.ShippingCountry).Icon(schema.IconMapPin))
}

```

To give each value an icon of its own, use `Icons`. The icon goes inside the value's badge, or before the text when there is no badge:

```go title="admin/columns.go" preview="A Status column of gray badges: a truck in Shipped, a package in Processing and a clock in Pending."

// StatusIcon puts the icon of each status in its badge.
func StatusIcon(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Status).
		Badge().
		EnumLabels(models.OrderStatuses...).
		EnumIcons(models.OrderStatuses...))
}

```

The `EnumIcons` method reads [the icons of the enum](../resources/enums.md#choosing-the-icons). For a single value, pass `table.ValueIcon(models.OrderStatusShipped, schema.IconTruck)` to `Icons`.

A value without an icon shows the column's icon if it has one. In a list of badges, each badge has its own icon. A list shown as text has the column's icon only.

If the icon depends on the whole record, return it from `IconFunc`. In this example, a speech bubble marks an open order that has a note:

```go title="admin/columns.go" preview="A Number column with a speech bubble before 10263 and none before 10264."

// NoteIcon marks an open order that has a note.
func NoteIcon(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).IconFunc(func(order *models.Order) schema.Icon {
		if order.Status.IsOpen() && order.Notes != nil {
			return schema.IconMessageSquare
		}

		return ""
	}))
}

```

To show the icon on its own, use an [icon column](icon-column.md).

## Formatting numbers and prices

You may group the digits of a number and align it at the end of the cell using `Numeric`. Pass the number of decimal places to show:

```go title="admin/products.go" preview="Two products with the whole numbers 25 and 64 aligned at the end of the Stock column."
table.NewTextColumn(&p.Stock).Numeric(0),
```

For money, pass a three-letter ISO 4217 currency code to `Money`:

```go title="admin/products.go" preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."
table.NewTextColumn(&p.Price).Money("USD"),
```

If your records are in several currencies, pass a function to `MoneyFunc` and return the code for each one. If your model keeps the code in a column, return that column. Here, an order is charged in the currency of the country it ships to:

```go title="admin/orders.go" preview="A Total column with each order in its own currency: $378.00, £129.00 and €64.50."
table.NewTextColumn(&o.Total).MoneyFunc(func(o *models.Order) string {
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

If the function returns an empty string, the amount uses the currency you passed to `Money`. Without one, it shows as a plain number. An [export](../resources/exporting.md) writes the code after the amount, such as `129.00 GBP`.

A [summary](summaries.md#showing-a-sum-or-an-average) can't add up amounts in several currencies, so the column takes no sum, average or range. You may still count the records.

By default, Halogen uses the currency's decimal places. A price in yen or dong has none. To show prices in whole dollars, pass zero to `Numeric`:

```go title="admin/products.go" preview="A Price column showing $249 and $129 without cents."
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// PriceTable shows each product's price in whole US dollars.
func PriceTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Price).Money("USD").Numeric(0),
	)
}

```

### Changing the unit

You may divide the number before Halogen formats it using `DivideBy`. Here, the shop counts units by the dozen:

```go title="admin/products.go" preview="A Stock column counted in dozens: 2.1 dozen for the headphones and 5.3 dozen for the earbuds."
table.NewTextColumn(&p.Stock).
	Numeric(1).
	DivideBy(12).
	Suffix(" dozen"),
```

The divisor must be greater than zero.

Payment providers often send amounts in cents, or in the smallest unit of another currency. If your column stores them that way, add `MinorUnits` after the currency. Each amount is divided by its own currency's unit, so `500` is $5.00 in dollars and ¥500 in yen. Halogen takes the units from ISO 4217. An amount without a currency shows as it is stored. This replaces the divisor, so a column can't have both.

To shorten large numbers, use `Compact`:

```go title="admin/products.go" preview="A Stock column with 12,000 and 25,000 shortened to 12K and 25K."
table.NewTextColumn(&p.Stock).Numeric(0).Compact(),
```

### Choosing a locale

By default, numbers follow the panel's locale. To use a different format, pass a BCP 47 language tag to `Locale`. Here, the totals are in euros and use German punctuation:

```go title="admin/orders.go" preview="Three orders with their totals in euros written the German way: 378,00 €, 129,00 € and 64,50 €."
table.NewTextColumn(&o.Total).Money("EUR").Locale("de-DE"),
```

A currency or a locale only changes how the number looks. Halogen doesn't convert the amount.

## Formatting dates and times

To show the date a customer joined, use `Date`:

```go title="admin/customers.go" preview="A Customer since column with each customer’s join date, Nov 3, 2025 and Nov 18, 2025."
table.NewTextColumn(&c.CreatedAt).
	Label("Customer since").
	Date(),
```

If the time matters too, use `DateTime`:

```go title="admin/orders.go" preview="A Placed at column with each order’s date and time, from Nov 14, 2026, 9:30 AM to Nov 21, 2026, 8:47 AM."
table.NewTextColumn(&o.PlacedAt).DateTime(),
```

To show only the time, use `Time`:

```go title="admin/orders.go" preview="A Placed at column with the times alone: 9:30 AM, 2:12 PM and 8:47 AM."
table.NewTextColumn(&o.PlacedAt).Time(),
```

The field must hold the right kind of value. For example, an order number is a string, so you can't format it as a date and time:

```go title="admin/columns.go"

// InvalidDate shows the registration error for a date on a string.
func InvalidDate(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).DateTime())
}

```

When the panel registers, Halogen reports:

```text
laravel: the package *halogen.Panel[shop/models.User]: admin/columns.go:26: halogen: the admin panel's orders resource: its table: the number column, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```

Keep the number as text and use `&o.PlacedAt` for the date.

### Choosing how much detail to show

By default, dates use the medium style and times use the short style. To spell out the month, pass the long style to `DateStyle`:

```go title="admin/orders.go" preview="A Placed at column with the dates written out: November 14, 2026, November 20, 2026 and November 21, 2026."
table.NewTextColumn(&o.PlacedAt).
	Date().
	DateStyle(schema.DateStyleLong),
```

To include seconds, pass the medium style to `TimeStyle`:

```go title="admin/orders.go" preview="A Placed at column with dates and times to the second, such as Nov 14, 2026, 9:30:00 AM."
table.NewTextColumn(&o.PlacedAt).
	DateTime().
	TimeStyle(schema.DateStyleMedium),
```

### Showing how long ago something happened

When your team checks a queue, the age of an order may matter more than the date. To show a relative time such as **3 days ago**, use `Since`. If the moment is more than 30 days away, the column shows its day, such as **Nov 11**, and adds the year if it isn't this one:

```go title="admin/orders.go" preview="A Placed at column that tells when each of three orders was placed."
table.NewTextColumn(&o.PlacedAt).Since(),
```

### Showing another format on hover

You may show a second format when someone hovers over the cell or focuses it. For example, use `DateTooltip` to pair a relative time with the date:

```go title="admin/orders.go"
table.NewTextColumn(&o.PlacedAt).Since().DateTooltip(),
```

To include the exact time as well, use `DateTimeTooltip`:

```go title="admin/orders.go"
table.NewTextColumn(&o.PlacedAt).
	Since().
	DateTimeTooltip(),
```

If the cell already shows the date, use `TimeTooltip` to show the time on hover:

```go title="admin/orders.go"
table.NewTextColumn(&o.PlacedAt).Date().TimeTooltip(),
```

Or show the exact date and time in the cell, and use `SinceTooltip` for the relative time:

```go title="admin/orders.go"
table.NewTextColumn(&o.PlacedAt).
	DateTime().
	SinceTooltip(),
```

### Choosing a time zone

By default, timestamps use the panel's [time zone](../panels/languages.md#time-zones), which is UTC unless you change it. If your team ships from one warehouse, you may prefer its local time for one column. Pass an IANA time zone name to `Timezone`:

```go title="admin/orders.go" preview="A Shipped at column with 10263’s shipping time in Berlin, Nov 15, 2026, 5:05 PM, and dashes for the orders not shipped."
table.NewTextColumn(&o.ShippedAt).
	DateTime().
	Timezone("Europe/Berlin"),
```

A calendar date or a time of day has no time zone to convert, so Halogen rejects a time zone on either kind of field.

## Showing phone numbers

If your team enters phone numbers with a [phone input](../forms/phone-input.md), use `Phone` to group the digits and to call the number with a click:

```go title="admin/customers.go" preview="A Phone column with +1 415 555 0142 and +44 20 7946 0018 as links."
table.NewTextColumn(&c.Phone).Phone(schema.PhoneFormatInternational),
```

The `PhoneFormatNational` format leaves out the calling code, as in `(415) 555-0142`. If the cell has a link, an action or a tooltip of its own, it keeps that in place of the call. Text that isn't a phone number stays as it is.

## Showing names in place of codes

If you store a two-letter country code such as `US`, you may show the country's name in the viewer's language using `CountryName`:

```go title="admin/customers.go" preview="A Country column with United States and United Kingdom for the stored codes US and GB."
table.NewTextColumn(&c.Country).CountryName(),
```

For a currency code such as `USD`, `CurrencyName` shows the currency's name and code:

```go title="admin/codes.go" preview="An order currency shown as US Dollar (USD)."
table.NewComputedTextColumn("currency", func(_ context.Context, _ *models.Order) string { return "USD" }).CurrencyName(),
```

You may also show the name of a language using `LanguageName` and a time zone with its UTC offset using `TimeZoneName`:

```go title="admin/codes.go" preview="Spanish and Vietnamese beside the time zones for Madrid and Ho Chi Minh City with their offsets."
table.NewTextColumn(&u.Locale).LanguageName(),
table.NewTextColumn(&u.Timezone).TimeZoneName(),
```

If the browser doesn't recognize a code, the cell shows the stored value.

## Fitting long text

By default, text stays on one line. You may limit a note to its first 60 characters using `Limit`:

```go title="admin/columns.go" preview="A delivery note cut short after 60 characters and a shorter note shown in full."

// ShortNote keeps the first 60 characters.
func ShortNote(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Notes).Limit(60))
}

```

To cut it at the end of a word, use `Words` instead. In both cases, hovering over the text shows the full value:

```go title="admin/columns.go" preview="The first twelve words of a delivery note followed by an ellipsis."

// FirstWords keeps the first twelve words.
func FirstWords(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Notes).Words(12))
}

```

If your team needs to read the whole note, let it continue onto another line using `Wrap`:

```go title="admin/columns.go" preview="A Notes column with 10263’s delivery note wrapped over several lines, and dashes for the orders without notes."

// FullNote lets the note use as many lines as it needs.
func FullNote(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Notes).Wrap())
}

```

To allow only a certain number of lines, use `LineClamp`:

```go title="admin/columns.go" preview="A Notes column with 10263’s delivery note cut after two lines with an ellipsis, and dashes for the orders without notes."

// TwoLines limits notes to two lines.
func TwoLines(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Notes).LineClamp(2))
}

```

All three limits must be greater than zero, and a cell may show up to 255 lines.

### Changing the size, weight and font

By default, the table uses small text. To fit a product code into less space, you may change its `Size`:

```go title="admin/columns.go" preview="A Sku column with AUD-1001 and AUD-1002 in extra-small text."

// SmallCode fits the SKU in extra small type.
func SmallCode(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).Size(schema.TextSizeXS))
}

```

To draw attention to the product name, use `Weight`:

```go title="admin/columns.go" preview="A Name column with Aria Wireless Headphones and Pulse Sport Earbuds in semibold type."

// ProductName emphasizes the name.
func ProductName(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold))
}

```

If your team compares codes, a monospace font can help them spot a single different character. You may choose one using `FontFamily`:

```go title="admin/columns.go" preview="A Sku column with AUD-1001 and AUD-1002 in a monospace font."

// FixedWidth gives each character the same width.
func FixedWidth(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).FontFamily(schema.FontFamilyMono))
}

```

## Showing a list

By default, the column separates items with commas. Use `List` to put each item on its own line:

```go title="admin/products.go" preview="A Files column listing each product’s photo paths one per line, three for the headphones and one for the earbuds."
table.NewTextColumn(&p.Images).Label("Files").List(),
```

To put a bullet before each item, use `Bulleted`:

```go title="admin/products.go" preview="A Files column listing each product’s photo paths as bullet points, three for the headphones and one for the earbuds."
table.NewTextColumn(&p.Images).Label("Files").Bulleted(),
```

If you store the items in one string, pass the text between them to `Separator`. Here, each part of a delivery note gets a badge:

```go title="admin/orders.go" preview="A Notes column with Leave at the front desk and Ring the bell twice in two gray badges, and dashes for the other orders."
table.NewTextColumn(&o.Notes).Separator(";").Badge(),
```

### Limiting the number of items

You may show the first few items and count the others using `LimitList`. The number must be greater than zero:

```go title="admin/products.go" preview="A Files column with the headphones’ first two photo paths followed by and 1 more, and the earbuds’ single path."
table.NewTextColumn(&p.Images).
	Label("Files").
	List().
	LimitList(2),
```

To let users reveal the remaining items and hide them again, use `ExpandableLimitedList`:

```go title="admin/products.go" preview="An Images column with the headphones’ first two photo paths and a Show 1 more link, and the earbuds’ single path."
table.NewTextColumn(&p.Images).
	List().
	LimitList(2).
	ExpandableLimitedList(),
```

## Showing formatted text

If your notes are written in Markdown, you may show them with their formatting using `Markdown`:

```go title="admin/orders.go" preview="Delivery notes with front desk in bold and twice in italics."
table.NewTextColumn(&o.Notes).Markdown().LineClamp(2),
```

If the field already holds HTML, use `HTML`:

```go title="admin/products.go" preview="A Description column with each product’s formatted text: active noise cancelling in bold and two bullet points for the headphones, one sentence for the earbuds."
table.NewTextColumn(&p.Description).HTML().LineClamp(3),
```

In both cases, the server removes any HTML that the [rich editor](../forms/rich-editor.md) doesn't allow before it sends the text.

## Searching and sorting text

You may include a name in the table's [search](searching.md) using `Searchable`:

```go title="admin/columns.go" preview="A Name column with Ethan Carter and Poppy Turner under a Search by Name box."

// FindNames searches the customer list by name.
func FindNames(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Searchable())
}

```

By default, the search [ignores case and accents](searching.md#accents-and-capital-letters). If they distinguish one product code from another, use `WithoutSearchFolding`:

```go title="admin/columns.go"

// MatchCodes distinguishes case in SKUs.
func MatchCodes(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).Searchable().WithoutSearchFolding())
}

```

To give a column a search box of its own, use `SearchableIndividually`. The column still takes part in the table's search:

```go title="admin/columns.go" preview="An Email column with both customers’ addresses under the list’s search box and a Search by Email box of its own."

// FindEmails gives email its own search box.
func FindEmails(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Email).SearchableIndividually())
}

```

If you want to search a phone number only from its own box, add `WithoutGlobalSearch`:

```go title="admin/columns.go" preview="A Phone column with +1 415 555 0142 and a dash, under a Search Phone box of its own and no list search."

// FindPhones keeps phone searches separate.
func FindPhones(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Phone).SearchableIndividually().WithoutGlobalSearch())
}

```

### Sorting codes

By default, text sorts alphabetically, with upper and lower case together. To tell them apart when [sorting](columns.md#sorting-and-searching) a code, pass the binary collation to `SortCollation`:

```go title="admin/columns.go"

// SortCodes orders SKUs by character.
func SortCodes(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).Sortable().SortCollation(table.CollationBinary))
}

```

### Showing translated text

Your team chooses a content language above the table. To show a [translated field](../forms/translatable-fields.md) in that language, use `Translatable`:

```go title="admin/columns.go" preview="A Summary column with a Spanish translation and an English fallback marked en."
table.NewTextColumn(&p.Summary).Translatable(),
```

The panel needs its content locales and a translation driver that handles the field. Halogen checks both when the panel registers. If the driver falls back to another language, the cell names that language.

If you enable sorting, Halogen sorts by the selected language. A search checks both the selected language and the fallback.

## Adding a tooltip

To explain what a total includes, you may give every cell the same `Tooltip`:

```go title="admin/columns.go"

// ShippingCost explains what the total covers.
func ShippingCost(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Total).Money("USD").Tooltip("Shipping included"))
}

```

If the explanation depends on the order, use `TooltipFunc`. Here, an order without a note has no tooltip:

```go title="admin/columns.go"

// DeliveryNote shows the note on the number.
func DeliveryNote(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).TooltipFunc(func(_ context.Context, order *models.Order) string {
		if order.Notes == nil {
			return ""
		}
		return *order.Notes
	}))
}

```

## Copying a value

You may put a copy button beside the value using `Copyable`. For example, your team may need a product code to look up a shipment:

```go title="admin/columns.go" preview="A Sku column with AUD-1001 and AUD-1002, each followed by a copy button."

// CopyCode lets staff copy the SKU.
func CopyCode(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).Copyable())
}

```

To let someone select the text without opening the record, use `WithoutClick`:

```go title="admin/columns.go"

// SelectableCode leaves clicks on the SKU to the browser.
func SelectableCode(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.SKU).WithoutClick())
}

```

## Running an action from a cell

You may run a [record action](../actions/index.md) when someone clicks a cell, using `Action`. Here, a member of staff clicks the status to mark an order as shipped:

```go title="admin/columns.go"

// Ship offers the row's shipping action in the status cell.
func Ship(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Status).Badge().Action[MarkAsShipped]())
}

```

The action must also be one of the resource's `RecordActions`:

```go title="admin/order_pages.go"
orders.RecordActions(
	action.NewRecordAction(MarkAsShipped{}),
	action.NewActionGroup(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()),
)

```

If the action isn't available on a row, clicking the cell does what clicking the row usually does.

## Available methods

A text column also has the [methods that columns share](columns.md). See [relationship columns](relationship-columns.md) for the methods that read related records, calculate a value or load values for a page.

| Option | Method | Does |
|---|---|---|
| Value | `NewTextColumn` | Read a field from the record. |
| Second line | `Description`, `DescriptionFunc` | Show another field or a description for this row. |
| Affixes | `Prefix`, `Suffix` | Put text before or after a value. |
| Missing values | `Placeholder`, `Default` | Show muted text or format a fallback. |
| Badge | `Badge` | Put a badge around the value. |
| Labels | `Labels`, `EnumLabels`, `ValueLabel` | Name the stored values. |
| Colors | `Color`, `Colors`, `EnumColors`, `ValueColor`, `ColorFunc` | Use one color, a color per value or a function. |
| Avatar | `Avatar` | Show a person's initials before the name. |
| Icon | `Icon`, `Icons`, `EnumIcons`, `ValueIcon`, `IconFunc` | Use one icon, an icon per value or a function. |
| Numbers | `Numeric`, `Money`, `MoneyFunc` | Set decimal places, one currency, or a currency for each record. |
| Scale | `DivideBy`, `MinorUnits`, `Compact` | Change units, read amounts stored in cents or shorten large numbers. |
| Locale | `Locale` | Choose a number format by language tag. |
| Dates | `Date`, `DateTime`, `Time`, `Since` | Show a date, time, both or a relative time. |
| Detail | `DateStyle`, `TimeStyle` | Set the length of each part. |
| Time on hover | `DateTooltip`, `DateTimeTooltip`, `TimeTooltip`, `SinceTooltip` | Show a second format on hover or focus. |
| Time zone | `Timezone` | Use a named zone for timestamps. |
| Phone numbers | `Phone` | Group a phone number and link it to a call. |
| Codes | `CountryName`, `CurrencyName`, `LanguageName`, `TimeZoneName` | Show names in place of codes. |
| Length | `Limit`, `Words` | Cut after a number of characters or words. |
| Lines | `Wrap`, `LineClamp` | Wrap freely or up to a line count. |
| Type | `Size`, `Weight`, `FontFamily` | Choose the size, weight and font. |
| Items | `List`, `Bulleted`, `Separator` | Put items on separate lines, add bullets or split text. |
| Long lists | `LimitList`, `ExpandableLimitedList` | Count the remaining items or let users reveal them. |
| Rich text | `Markdown`, `HTML` | Show sanitized Markdown or HTML. |
| Search | `WithoutSearchFolding`, `SearchableIndividually`, `WithoutGlobalSearch` | Keep case and accents or use a separate search box. |
| Order | `SortCollation` | Choose how the database compares text. |
| Translation | `Translatable` | Read a translation in the selected language. |
| Help | `Tooltip`, `TooltipFunc` | Explain a value on hover or focus. |
| Clipboard | `Copyable` | Add a copy button. |
| Click | `Action`, `WithoutClick` | Run an action or leave the click to the browser. |
