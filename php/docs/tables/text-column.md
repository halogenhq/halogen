# Text Column

Show text, badges, prices, dates and lists, with a description or an action for each row.

## Introduction

A text column shows a value from each record. For example, to show the order number, pass it to `TextColumn::make`:

```php title="app/Admin/OrderResource.php" preview="A Number column with orders 10263, 10264 and 10265."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ]);
    }
}
```

You may change how the value looks without changing what you store. For example, a status can appear as a badge and a total as an amount in dollars.

For headings, visibility and links, see [columns](columns.md). You may also show [related or calculated values](relationship-columns.md) and [summarize a column](summaries.md) below the table.

## Adding a second line

You may show another field below the value using `description`. Here, the shipping country appears below the order number:

```php title="app/Admin/OrderResource.php" preview="A Number column with each order number over its shipping country in muted text, such as 10263 over United States."
use Halogen\Table\TextColumn;

TextColumn::make($order->number)->description($order->shipping_country),
```

If a user can't see that field, Halogen leaves out the description.

Sometimes the second line depends on several fields. In that case, pass a function to `descriptionUsing`. It runs on the server for each record, like every function you pass to a column. In this example, the destination appears only after the order has shipped:

```php title="app/Admin/OrderResource.php" preview="Order 10263 with Shipped to United States below it and 10264 without a second line."
use App\Models\Order;

TextColumn::make($order->number)
    ->descriptionUsing(fn (Order $order): ?string => $order->shipped_at === null ? null : "Shipped to {$order->shipping_country}"),
```

## Adding text before or after a value

You may put a number sign before each order number using `prefix`:

```php title="app/Admin/OrderResource.php" preview="A Number column with each order number after a # prefix: #10263, #10264 and #10265."
use Halogen\Table\TextColumn;

TextColumn::make($order->number)->prefix('#'),
```

To put the unit after a quantity, use `suffix`:

```php title="app/Admin/ProductResource.php" preview="Aria Wireless Headphones with 25 units and Pulse Sport Earbuds with 64 units in the Stock column."
TextColumn::make($product->name),
TextColumn::make($product->stock)->numeric(0)->suffix(' units'),
```

## Showing a missing value

By default, an empty cell shows a dash. You may explain why a date is missing using `placeholder`:

```php title="app/Admin/OrderResource.php" preview="A Shipped at column with Nov 15, 2026, 4:05 PM for order 10263 and Not shipped in muted text for the others."
use Halogen\Table\TextColumn;

TextColumn::make($order->shipped_at)->dateTime()->placeholder('Not shipped'),
```

A placeholder appears in muted text. If the column should format a fallback just like any other value, pass it to `default` instead:

```php title="app/Admin/CustomerResource.php" preview="A Phone column with +1 415 555 0142 for the first customer and Not given for the second, who has none."
TextColumn::make($customer->phone)->default('Not given'),
```

For example, a default of zero in a dollar column appears as **$0.00**. Neither method writes to the record.

## Showing badges and labels

You may put a value in a badge using `badge`:

```php title="app/Admin/ProductResource.php" preview="A Status column with active in a gray badge for both products."
use Halogen\Table\TextColumn;

TextColumn::make($product->status)->badge(),
```

By default, badges are gray. To choose one color for the whole column, use `color`:

```php title="app/Admin/CustomerResource.php" preview="A Country column with United States and United Kingdom in blue badges."
use Halogen\Schema\Color;

TextColumn::make($customer->country)->badge()->color(Color::Info),
```

If your team knows a value by another name, pass the stored value and its label to `labels`:

```php title="app/Admin/ProductResource.php" preview="A Featured column reading Featured for the headphones and Not featured for the earbuds."
TextColumn::make($product->featured)->labels([true => 'Featured', false => 'Not featured']),
```

You may also give each value its own color using `colors`. If the column holds an [enum](../resources/enums.md), each value may bring both its label and its color:

```php title="app/Admin/OrderResource.php" preview="A Status column of badges with the statuses’ labels and colors: Shipped in the primary color, Processing in blue and Pending in amber."
TextColumn::enum($order->status)
    ->badge(),
```

`TextColumn::enum` reads them from the enum, and the icon too if it has one. For a single value, pass `['pending' => Color::Warning]` to `colors`. To choose the labels yourself, use `TextColumn::make` with `labels`.

A value without a color uses the column's color.

If the color depends on more than the value, return it from `colorUsing`, which receives the whole record. In this example, zero appears in red and quantities from one to nine appear in amber:

```php title="app/Admin/ProductResource.php" preview="Three products with a stock of 0 in red, 7 in amber and 64 in the usual text color."
use App\Models\Product;

TextColumn::make($product->name),
TextColumn::make($product->stock)->numeric(0)->colorUsing(fn (Product $product): ?Color => match (true) {
    $product->stock === 0 => Color::Danger,
    $product->stock < 10 => Color::Warning,
    default => null,
}),
```

## Showing a person's avatar

If a column names a person, you may show their initials before the name using `avatar`:

```php title="app/Admin/CustomerResource.php" preview="A Name column with the initials EC before Ethan Carter and PT before Poppy Turner."
use Halogen\Table\TextColumn;

TextColumn::make($customer->name)->avatar(),
```

Halogen picks the avatar's color from the name, so a person has the same color everywhere in the panel. On a card, the avatar takes the place of the column's label.

## Adding an icon

You may put an icon before each value using `icon`:

```php title="app/Admin/OrderResource.php" preview="A Shipping country column with a map pin before United States, United Kingdom and France."
use Halogen\Schema\Icon;
use Halogen\Table\TextColumn;

TextColumn::make($order->shipping_country)->icon(Icon::MapPin),
```

To give each value an icon of its own, use `icons`. The icon goes inside the value's badge, or before the text when there is no badge:

```php title="app/Admin/OrderResource.php" preview="A Status column of gray badges: a truck in Shipped, a package in Processing and a clock in Pending."
use App\Enums\OrderStatus;

TextColumn::enum($order->status)->badge()->icons(OrderStatus::icons()),
```

Here, `OrderStatus::icons()` returns an icon for each value, as in `['shipped' => Icon::Truck]`. The badge of an [enum that has icons](../resources/enums.md#choosing-the-icons) shows them without this method, as it shows the colors. To leave them out, call `withoutIcons`.

A value without an icon shows the column's icon if it has one. In a list of badges, each badge has its own icon. A list shown as text has the column's icon only.

If the icon depends on the whole record, return it from `iconUsing`. In this example, a speech bubble marks an open order that has a note:

```php title="app/Admin/OrderResource.php" preview="A Number column with a speech bubble before 10263 and none before 10264."
use App\Models\Order;

TextColumn::make($order->number)
    ->iconUsing(fn (Order $order): ?Icon => $order->status->isOpen() && $order->notes !== null ? Icon::MessageSquare : null),
```

To show the icon on its own, use an [icon column](icon-column.md).

## Formatting numbers and prices

You may group the digits of a number and align it at the end of the cell using `numeric`. Pass the number of decimal places to show:

```php title="app/Admin/ProductResource.php" preview="Two products with the whole numbers 25 and 64 aligned at the end of the Stock column."
use Halogen\Table\TextColumn;

TextColumn::make($product->stock)->numeric(0),
```

For money, pass a three-letter ISO 4217 currency code to `money`:

```php title="app/Admin/ProductResource.php" preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."
TextColumn::make($product->price)->money('USD'),
```

If your records are in several currencies, pass a function to `moneyUsing` and return the code for each one. If your model keeps the code in a column, return that column. Here, an order is charged in the currency of the country it ships to:

```php title="app/Admin/OrderResource.php" preview="A Total column with each order in its own currency: $378.00, £129.00 and €64.50."
use App\Models\Order;

TextColumn::make($order->total)->moneyUsing(fn (Order $order): string => match ($order->shipping_country) {
    'United Kingdom' => 'GBP',
    'France' => 'EUR',
    default => 'USD',
}),
```

If the function returns `null`, the amount uses the currency you passed to `money`. Without one, it shows as a plain number. An [export](../resources/exporting.md) writes the code after the amount, such as `129.00 GBP`.

A [summary](summaries.md#showing-a-sum-or-an-average) can't add up amounts in several currencies, so the column takes no sum, average or range. You may still count the records.

By default, Halogen uses the currency's decimal places. A price in yen or dong has none. To show prices in whole dollars, pass zero to `numeric`:

```php title="app/Admin/ProductResource.php" preview="A Price column showing $249 and $129 without cents."
TextColumn::make($product->name),
TextColumn::make($product->price)->money('USD')->numeric(0),
```

### Changing the unit

You may divide the number before Halogen formats it using `divideBy`. Here, the shop counts units by the dozen:

```php title="app/Admin/ProductResource.php" preview="A Stock column counted in dozens: 2.1 dozen for the headphones and 5.3 dozen for the earbuds."
TextColumn::make($product->stock)->numeric(1)->divideBy(12)->suffix(' dozen'),
```

The divisor must be greater than zero.

Payment providers often send amounts in cents, or in the smallest unit of another currency. If your column stores them that way, add `minorUnits` after the currency. Each amount is divided by its own currency's unit, so `500` is $5.00 in dollars and ¥500 in yen. Halogen takes the units from ISO 4217. An amount without a currency shows as it is stored. This replaces the divisor, so a column can't have both.

To shorten large numbers, use `compact`:

```php title="app/Admin/ProductResource.php" preview="A Stock column with 12,000 and 25,000 shortened to 12K and 25K."
TextColumn::make($product->stock)->numeric(0)->compact(),
```

### Choosing a locale

By default, numbers follow the panel's locale. To use a different format, pass a BCP 47 language tag to `locale`. Here, the totals are in euros and use German punctuation:

```php title="app/Admin/OrderResource.php" preview="Three orders with their totals in euros written the German way: 378,00 €, 129,00 € and 64,50 €."
TextColumn::make($order->total)->money('EUR')->locale('de-DE'),
```

A currency or a locale only changes how the number looks. Halogen doesn't convert the amount.

## Formatting dates and times

To show the date a customer joined, use `date`:

```php title="app/Admin/CustomerResource.php" preview="A Customer since column with each customer’s join date, Nov 3, 2025 and Nov 18, 2025."
use Halogen\Table\TextColumn;

TextColumn::make($customer->created_at)->label('Customer since')->date(),
```

If the time matters too, use `dateTime`:

```php title="app/Admin/OrderResource.php" preview="A Placed at column with each order’s date and time, from Nov 14, 2026, 9:30 AM to Nov 21, 2026, 8:47 AM."
TextColumn::make($order->placed_at)->dateTime(),
```

To show only the time, use `time`:

```php title="app/Admin/OrderResource.php" preview="A Placed at column with the times alone: 9:30 AM, 2:12 PM and 8:47 AM."
TextColumn::make($order->placed_at)->time(),
```

The column must hold the right kind of value. For example, an order number is a string, so the panel doesn't start if you format it as a date and time.

Keep the number as text and use `$order->placed_at` for the date.

### Choosing how much detail to show

By default, dates use the medium style and times use the short style. To spell out the month, pass the long style to `dateStyle`:

```php title="app/Admin/OrderResource.php" preview="A Placed at column with the dates written out: November 14, 2026, November 20, 2026 and November 21, 2026."
use Halogen\Schema\DateStyle;

TextColumn::make($order->placed_at)->date()->dateStyle(DateStyle::Long),
```

To include seconds, pass the medium style to `timeStyle`:

```php title="app/Admin/OrderResource.php" preview="A Placed at column with dates and times to the second, such as Nov 14, 2026, 9:30:00 AM."
TextColumn::make($order->placed_at)->dateTime()->timeStyle(DateStyle::Medium),
```

### Showing how long ago something happened

When your team checks a queue, the age of an order may matter more than the date. To show a relative time such as **3 days ago**, use `since`. If the moment is more than 30 days away, the column shows its day, such as **Nov 11**, and adds the year if it isn't this one:

```php title="app/Admin/OrderResource.php" preview="A Placed at column that tells when each of three orders was placed."
TextColumn::make($order->placed_at)->since(),
```

### Showing another format on hover

You may show a second format when someone hovers over the cell or focuses it. For example, use `dateTooltip` with `DateFormat::Date` to pair a relative time with the date:

```php title="app/Admin/OrderResource.php"
use Halogen\Schema\DateFormat;

TextColumn::make($order->placed_at)->since()->dateTooltip(DateFormat::Date),
```

To include the exact time as well, leave out the format:

```php title="app/Admin/OrderResource.php"
TextColumn::make($order->placed_at)->since()->dateTooltip(),
```

If the cell already shows the date, use `DateFormat::Time` to show the time on hover:

```php title="app/Admin/OrderResource.php"
TextColumn::make($order->placed_at)->date()->dateTooltip(DateFormat::Time),
```

Or show the exact date and time in the cell, and use `DateFormat::Since` for the relative time:

```php title="app/Admin/OrderResource.php"
TextColumn::make($order->placed_at)->dateTime()->dateTooltip(DateFormat::Since),
```

### Choosing a time zone

By default, timestamps use the panel's [time zone](../panels/languages.md#time-zones), which is your application's unless you change it. If your team ships from one warehouse, you may prefer its local time for one column. Pass an IANA time zone name to `timezone`:

```php title="app/Admin/OrderResource.php" preview="A Shipped at column with 10263’s shipping time in Berlin, Nov 15, 2026, 5:05 PM, and dashes for the orders not shipped."
TextColumn::make($order->shipped_at)->dateTime()->timezone('Europe/Berlin'),
```

A calendar date or a time of day has no time zone to convert, so Halogen rejects a time zone on either kind of field.

## Showing phone numbers

If your team enters phone numbers with a [phone input](../forms/phone-input.md), use `phone` to group the digits and to call the number with a click:

```php title="app/Admin/CustomerResource.php" preview="A Phone column with +1 415 555 0142 and +44 20 7946 0018 as links."
use Halogen\Table\TextColumn;

TextColumn::make($customer->phone)->phone(),
```

The `PhoneFormat::National` format leaves out the calling code, as in `(415) 555-0142`. If the cell has a link, an action or a tooltip of its own, it keeps that in place of the call. Text that isn't a phone number stays as it is.

## Showing names in place of codes

If you store a two-letter country code such as `US`, you may show the country's name in the viewer's language using `countryName`:

```php title="app/Admin/CustomerResource.php" preview="A Country column with United States and United Kingdom for the stored codes US and GB."
use Halogen\Table\TextColumn;

TextColumn::make($customer->country)->countryName(),
```

For a currency code such as `USD`, `currencyName` shows the currency's name and code:

```php title="app/Admin/OrderResource.php" preview="An order currency shown as US Dollar (USD)."
use App\Models\Order;

TextColumn::computed('currency', fn (Order $order): string => 'USD')->currencyName(),
```

You may also show the name of a language using `languageName` and a time zone with its UTC offset using `timeZoneName`:

```php title="app/Admin/UserResource.php" preview="Spanish and Vietnamese beside the time zones for Madrid and Ho Chi Minh City with their offsets."
TextColumn::make($user->locale)->languageName(),
TextColumn::make($user->timezone)->timeZoneName(),
```

If the browser doesn't recognize a code, the cell shows the stored value.

## Fitting long text

By default, text stays on one line. You may limit a note to its first 60 characters using `limit`:

```php title="app/Admin/OrderResource.php" preview="A delivery note cut short after 60 characters and a shorter note shown in full."
use Halogen\Table\TextColumn;

TextColumn::make($order->notes)->limit(60),
```

To cut it at the end of a word, use `words` instead. In both cases, hovering over the text shows the full value:

```php title="app/Admin/OrderResource.php" preview="The first twelve words of a delivery note followed by an ellipsis."
TextColumn::make($order->notes)->words(12),
```

If your team needs to read the whole note, let it continue onto another line using `wrap`:

```php title="app/Admin/OrderResource.php" preview="A Notes column with 10263’s delivery note wrapped over several lines, and dashes for the orders without notes."
TextColumn::make($order->notes)->wrap(),
```

To allow only a certain number of lines, use `lineClamp`:

```php title="app/Admin/OrderResource.php" preview="A Notes column with 10263’s delivery note cut after two lines with an ellipsis, and dashes for the orders without notes."
TextColumn::make($order->notes)->lineClamp(2),
```

All three limits must be greater than zero, and a cell may show up to 255 lines.

### Changing the size, weight and font

By default, the table uses small text. To fit a product code into less space, you may change its `size`:

```php title="app/Admin/ProductResource.php" preview="A Sku column with AUD-1001 and AUD-1002 in extra-small text."
use Halogen\Schema\TextSize;

TextColumn::make($product->sku)->size(TextSize::Xs),
```

To draw attention to the product name, use `weight`:

```php title="app/Admin/ProductResource.php" preview="A Name column with Aria Wireless Headphones and Pulse Sport Earbuds in semibold type."
use Halogen\Schema\FontWeight;

TextColumn::make($product->name)->weight(FontWeight::Semibold),
```

If your team compares codes, a monospace font can help them spot a single different character. You may choose one using `fontFamily`:

```php title="app/Admin/ProductResource.php" preview="A Sku column with AUD-1001 and AUD-1002 in a monospace font."
use Halogen\Schema\FontFamily;

TextColumn::make($product->sku)->fontFamily(FontFamily::Mono),
```

## Showing a list

If the field holds a list, use the `list` method to put each item on its own line:

```php title="app/Admin/ProductResource.php" preview="A Files column listing each product’s photo paths one per line, three for the headphones and one for the earbuds."
use Halogen\Table\TextColumn;

TextColumn::make($product->images)->label('Files')->list(),
```

To put a bullet before each item, use `bulleted`:

```php title="app/Admin/ProductResource.php" preview="A Files column listing each product’s photo paths as bullet points, three for the headphones and one for the earbuds."
TextColumn::make($product->images)->label('Files')->bulleted(),
```

If you store the items in one string, pass the text between them to `separator`. Here, each part of a delivery note gets a badge:

```php title="app/Admin/OrderResource.php" preview="A Notes column with Leave at the front desk and Ring the bell twice in two gray badges, and dashes for the other orders."
TextColumn::make($order->notes)->separator(';')->badge(),
```

### Limiting the number of items

You may show the first few items and count the others using `limitList`. The number must be greater than zero:

```php title="app/Admin/ProductResource.php" preview="A Files column with the headphones’ first two photo paths followed by and 1 more, and the earbuds’ single path."
TextColumn::make($product->images)->label('Files')->list()->limitList(2),
```

To let users reveal the remaining items and hide them again, use `expandableLimitedList`:

```php title="app/Admin/ProductResource.php" preview="An Images column with the headphones’ first two photo paths and a Show 1 more link, and the earbuds’ single path."
TextColumn::make($product->images)->list()->limitList(2)->expandableLimitedList(),
```

## Showing formatted text

If your notes are written in Markdown, you may show them with their formatting using `markdown`:

```php title="app/Admin/OrderResource.php" preview="Delivery notes with front desk in bold and twice in italics."
use Halogen\Table\TextColumn;

TextColumn::make($order->notes)->markdown()->lineClamp(2),
```

If the field already holds HTML, use `html`:

```php title="app/Admin/ProductResource.php" preview="A Description column with each product’s formatted text: active noise cancelling in bold and two bullet points for the headphones, one sentence for the earbuds."
TextColumn::make($product->description)->html()->lineClamp(3),
```

In both cases, the server removes any HTML that the [rich editor](../forms/rich-editor.md) doesn't allow before it sends the text. The column also leaves out the images that your team attached in the editor. To show them, use a [text entry](../infolists/text-entry.md#showing-images-from-a-disk).

## Searching and sorting text

You may include a name in the table's [search](searching.md) using `searchable`:

```php title="app/Admin/CustomerResource.php" preview="A Name column with Ethan Carter and Poppy Turner under a Search by Name box."
use Halogen\Table\TextColumn;

TextColumn::make($customer->name)->searchable(),
```

By default, the search [ignores case and accents](searching.md#accents-and-capital-letters). If they distinguish one product code from another, use `withoutSearchFolding`:

```php title="app/Admin/ProductResource.php"
TextColumn::make($product->sku)->searchable()->withoutSearchFolding(),
```

To give a column a search box of its own, use `searchableIndividually`. The column still takes part in the table's search:

```php title="app/Admin/CustomerResource.php" preview="An Email column with both customers’ addresses under the list’s search box and a Search by Email box of its own."
TextColumn::make($customer->email)->searchableIndividually(),
```

If you want to search a phone number only from its own box, add `withoutListSearch`:

```php title="app/Admin/CustomerResource.php" preview="A Phone column with +1 415 555 0142 and a dash, under a Search Phone box of its own and no list search."
TextColumn::make($customer->phone)->searchableIndividually()->withoutListSearch(),
```

### Sorting codes

By default, text sorts alphabetically, with upper and lower case together. To tell them apart when [sorting](columns.md#sorting-and-searching) a code, pass the binary collation to `sortCollation`:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\Collation;

TextColumn::make($product->sku)->sortable()->sortCollation(Collation::Binary),
```

### Showing translated text

Your team chooses a content language above the table. To show a [translated field](../forms/translatable-fields.md) in that language, use `translatable`:

```php title="app/Admin/ProductResource.php" preview="A Summary column with a Spanish translation and an English fallback marked en."
TextColumn::make($product->summary)->translatable(),
```

The panel needs its content locales and a translation driver that handles the field. Halogen checks both in the panel's test. If the driver falls back to another language, the cell names that language.

If you enable sorting, Halogen sorts by the selected language. A search checks both the selected language and the fallback.

## Adding a tooltip

To explain what a total includes, you may give every cell the same `tooltip`:

```php title="app/Admin/OrderResource.php"
use Halogen\Table\TextColumn;

TextColumn::make($order->total)->money('USD')->tooltip('Shipping included'),
```

If the explanation depends on the order, use `tooltipUsing`. Here, an order without a note has no tooltip:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;

TextColumn::make($order->number)->tooltipUsing(fn (Order $order): ?string => $order->notes),
```

## Copying a value

You may put a copy button beside the value using `copyable`. For example, your team may need a product code to look up a shipment:

```php title="app/Admin/ProductResource.php" preview="A Sku column with AUD-1001 and AUD-1002, each followed by a copy button."
use Halogen\Table\TextColumn;

TextColumn::make($product->sku)->copyable(),
```

To let someone select the text without opening the record, use `withoutClick`:

```php title="app/Admin/ProductResource.php"
TextColumn::make($product->sku)->withoutClick(),
```

## Running an action from a cell

You may run a [record action](../actions/index.md) when someone clicks a cell, using `action`. Here, a member of staff clicks the status to mark an order as shipped:

```php title="app/Admin/OrderResource.php"
use App\Admin\Actions\MarkAsShipped;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$shippable = Table::make([
    TextColumn::make($order->status)->badge()->action(MarkAsShipped::class),
])->recordActions([MarkAsShipped::class]);
```

The action must also be one of the table's `recordActions`, as above.

If the action isn't available on a row, clicking the cell does what clicking the row usually does.

## Available methods

A text column also has the [methods that columns share](columns.md). See [relationship columns](relationship-columns.md) for the methods that read related records, calculate a value or load values for a page.

| Option | Method | Does |
|---|---|---|
| Value | `TextColumn::make`, `TextColumn::enum` | Read a field from the record. |
| Second line | `description`, `descriptionUsing` | Show another field or a description for this row. |
| Affixes | `prefix`, `suffix` | Put text before or after a value. |
| Missing values | `placeholder`, `default` | Show muted text or format a fallback. |
| Badge | `badge` | Put a badge around the value. |
| Labels | `labels` | Name the stored values. |
| Colors | `color`, `colors`, `colorUsing` | Use one color, a color per value or a function. |
| Avatar | `avatar` | Show a person's initials before the name. |
| Icon | `icon`, `icons`, `withoutIcons`, `iconUsing` | Use one icon, an icon per value or a function. |
| Numbers | `numeric`, `money`, `moneyUsing` | Set decimal places, one currency, or a currency for each record. |
| Scale | `divideBy`, `minorUnits`, `compact` | Change units, read amounts stored in cents or shorten large numbers. |
| Locale | `locale` | Choose a number format by language tag. |
| Dates | `date`, `dateTime`, `time`, `since` | Show a date, time, both or a relative time. |
| Detail | `dateStyle`, `timeStyle` | Set the length of each part. |
| Time on hover | `dateTooltip` | Show a second format on hover or focus. |
| Time zone | `timezone` | Use a named zone for timestamps. |
| Phone numbers | `phone` | Group a phone number and link it to a call. |
| Codes | `countryName`, `currencyName`, `languageName`, `timeZoneName` | Show names in place of codes. |
| Length | `limit`, `words` | Cut after a number of characters or words. |
| Lines | `wrap`, `lineClamp` | Wrap freely or up to a line count. |
| Type | `size`, `weight`, `fontFamily` | Choose the size, weight and font. |
| Items | `list`, `bulleted`, `separator` | Put items on separate lines, add bullets or split text. |
| Long lists | `limitList`, `expandableLimitedList` | Count the remaining items or let users reveal them. |
| Rich text | `markdown`, `html` | Show sanitized Markdown or HTML. |
| Search | `withoutSearchFolding`, `searchableIndividually`, `withoutListSearch` | Keep case and accents or use a separate search box. |
| Order | `sortCollation` | Choose how the database compares text. |
| Translation | `translatable` | Read a translation in the selected language. |
| Help | `tooltip`, `tooltipUsing` | Explain a value on hover or focus. |
| Clipboard | `copyable` | Add a copy button. |
| Click | `action`, `withoutClick` | Run an action or leave the click to the browser. |
