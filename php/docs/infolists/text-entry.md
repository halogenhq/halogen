# Text Entry

Show a record's text, dates, amounts and lists, or a value from related records and other services.

## Introduction

A text entry shows a value of the record as text. For example, to show a customer's name, pass its field to `TextEntry::make`:

```php title="app/Admin/CustomerResource.php" preview="An entry labelled Name showing Ethan Carter."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required(),
        ]);
    }

    public function infolist(Columns $customer): Infolist
    {
        return Infolist::make([
            TextEntry::make($customer->name),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name),
        ]);
    }
}
```

You may change how a value looks without changing what you store. For example, a status may appear as a badge and a total as an amount in dollars.

For labels, placeholders, links and access, see [entries](entries.md). If you know the [text column](../tables/text-column.md) of a table, most of its methods work the same way here.

## Adding text before or after a value

You may put a number sign before an order number using `prefix`:

```php title="app/Admin/OrderResource.php" preview="An order number showing as #10263."
use Halogen\Entries\TextEntry;

TextEntry::make($order->number)->prefix('#'),
```

To name the unit of a quantity, use `suffix`. Halogen adds no space, so start the text with one:

```php title="app/Admin/ProductResource.php" preview="A stock of 25 units."
TextEntry::make($product->stock)->numeric(0)->suffix(' units'),
```

## Showing a badge

You may put a value in a badge using `badge`. Give each stored value a name using `labels` and a color using `colors`, or let an [enum](../resources/enums.md) bring both:

```php title="app/Admin/OrderResource.php" preview="A Shipped badge in the primary color."
use Halogen\Entries\TextEntry;

TextEntry::enum($order->status)
    ->badge(),
```

Here, `TextEntry::enum` reads the label and the color of each `OrderStatus`, and it reads the icon if the enum has one. To leave the icons out, call `withoutIcons`. For other values, use `TextEntry::make` and pass an array with the stored values as keys, such as `['shipped' => 'On its way']`.

A badge is gray unless you give its value a color. If you name the same value twice, Halogen uses the last name.

To put an icon in the badge of each value, use `icons`:

```php title="app/Admin/OrderResource.php" preview="A Shipped badge with a truck before its name."
use App\Enums\OrderStatus;

TextEntry::enum($order->status)
    ->badge()
    ->icons(OrderStatus::icons()),
```

If every value should have the same color, use `color`. It also works on text without a badge:

```php title="app/Admin/ProductResource.php" preview="The name Aria Wireless Headphones in green."
use Halogen\Schema\Color;

TextEntry::make($product->name)->color(Color::Success),
```

A color from `colors` takes precedence over this one.

## Showing a person's avatar

If an entry names a person, you may show their initials before the name using `avatar`:

```php title="app/Admin/CustomerResource.php" preview="The initials EC before Ethan Carter."
use Halogen\Entries\TextEntry;

TextEntry::make($customer->name)->avatar(),
```

Halogen picks the avatar's color from the name, so a person has the same color everywhere in the panel.

## Adding an icon

You may show an icon before the value using `icon`:

```php title="app/Admin/OrderResource.php" preview="A map pin before United States."
use Halogen\Entries\TextEntry;
use Halogen\Schema\Icon;

TextEntry::make($order->shipping_country)->label('Ships to')->icon(Icon::MapPin),
```

The icon is muted by default. To give it a color, use `iconColor`:

```php title="app/Admin/OrderResource.php" preview="A green map pin before United States."
use Halogen\Schema\Color;

TextEntry::make($order->shipping_country)->icon(Icon::MapPin)->iconColor(Color::Success),
```

To put it after the value, use `iconPosition`:

```php title="app/Admin/OrderResource.php" preview="United States followed by a map pin."
use Halogen\Schema\IconPosition;

TextEntry::make($order->shipping_country)->icon(Icon::MapPin)->iconPosition(IconPosition::After),
```

If the icon should replace the text, use an [icon entry](icon-entry.md).

## Formatting numbers and prices

You may group the digits of a number using `numeric`. Pass the number of decimal places to show:

```php title="app/Admin/ProductResource.php" preview="A price of 249.00 without a currency sign."
use Halogen\Entries\TextEntry;

TextEntry::make($product->price)->numeric(2),
```

For money, pass a three-letter ISO 4217 currency code to `money`:

```php title="app/Admin/OrderResource.php" preview="A total of $378.00."
TextEntry::make($order->total)->money('USD'),
```

If your records are in several currencies, pass a function to `moneyUsing` and return the code for the record. If your model keeps the code in a column, return that column. Here, an order is charged in the currency of the country it ships to:

```php title="app/Admin/OrderResource.php" preview="A total of £129.00 for an order to the United Kingdom."
use App\Models\Order;

TextEntry::make($order->total)->moneyUsing(fn (Order $order): string => match ($order->shipping_country) {
    'United Kingdom' => 'GBP',
    'France' => 'EUR',
    default => 'USD',
}),
```

If the function returns `null`, the amount uses the currency you passed to `money`. Without one, it shows as a plain number.

If your column stores amounts in cents, or in the smallest unit of another currency, add `minorUnits`. Then `500` is $5.00 in dollars and ¥500 in yen.

By default, Halogen uses the currency's own decimal places. A price in yen or dong has none. You may change them by adding `numeric`:

```php title="app/Admin/OrderResource.php" preview="A total of $378 without the cents."
TextEntry::make($order->total)->money('USD')->numeric(0),
```

### Choosing a locale

By default, a number follows the [language of the viewer](../panels/languages.md). If its format should stay the same for everyone, pass a BCP 47 language tag to `locale`. Here, the total is in euros and uses German punctuation:

```php title="app/Admin/OrderResource.php" preview="A total of 378,00 € in the German format."
TextEntry::make($order->total)->money('EUR')->locale('de-DE'),
```

A currency or a locale only changes how the number looks. Halogen doesn't convert the amount.

## Formatting dates and times

By default, a timestamp shows its date and time. To show the date alone, use `date`:

```php title="app/Admin/OrderResource.php" preview="Placed at showing Nov 14, 2026."
use Halogen\Entries\TextEntry;

TextEntry::make($order->placed_at)->date(),
```

To ask for both parts explicitly, use `dateTime`:

```php title="app/Admin/OrderResource.php" preview="Shipped at showing Nov 15, 2026, 4:05 PM."
TextEntry::make($order->shipped_at)->dateTime()->placeholder('Not shipped yet'),
```

To show the time of a timestamp alone, use `time`:

```php title="app/Admin/OrderResource.php" preview="Placed at showing 9:30 AM."
TextEntry::make($order->placed_at)->time(),
```

The same method shows a time of day that has no date. The field holds it as text, such as `18:30:00`. For example, a customer may ask the courier to come after 6:30 PM:

```php title="app/Admin/OrderResource.php" preview="Deliver after showing 6:30 PM."
TextEntry::make($order->deliver_after)->time(),
```

Use these methods on a column that holds a date or a time. An order number is text, so it stays as it is.

### Choosing how much detail to show

By default, dates use the medium style and times use the short style. To spell out the month, pass the long style to `dateStyle`:

```php title="app/Admin/OrderResource.php" preview="Placed at showing November 14, 2026."
use Halogen\Schema\DateStyle;

TextEntry::make($order->placed_at)->date()->dateStyle(DateStyle::Long),
```

To include the seconds, pass the medium style to `timeStyle`:

```php title="app/Admin/OrderResource.php" preview="Placed at showing 9:30:00 AM."
TextEntry::make($order->placed_at)->time()->timeStyle(DateStyle::Medium),
```

### Showing how long ago something happened

If the age of an order matters more than its date, use `since`. It shows a relative time such as **3 days ago**. If the moment is more than 30 days away, it shows the day, such as **Nov 11**, and adds the year if it isn't this one:

```php title="app/Admin/OrderResource.php" preview="Placed at showing when the order came in."
TextEntry::make($order->placed_at)->since(),
```

You may keep the exact moment within reach using `dateTooltip`. It appears when someone hovers over the value or focuses it:

```php title="app/Admin/OrderResource.php"
TextEntry::make($order->placed_at)->since()->dateTooltip(),
```

You may choose another format, such as `DateFormat::Date` for the date alone or `DateFormat::Time` for the time alone. If the entry shows the date itself, `DateFormat::Since` adds the relative time:

```php title="app/Admin/OrderResource.php"
use Halogen\Schema\DateFormat;

TextEntry::make($order->placed_at)->since()->dateTooltip(DateFormat::Date),
TextEntry::make($order->shipped_at)->date()->dateTooltip(DateFormat::Time),
TextEntry::make($order->created_at)->dateTime()->dateTooltip(DateFormat::Since),
```

### Choosing a time zone

By default, a timestamp uses the [panel's time zone](../panels/languages.md#time-zones), which is your application's unless you change it. You may also let each user have their own.

If the time at the warehouse matters, pass an IANA time zone name to `timezone`:

```php title="app/Admin/OrderResource.php" preview="Shipped, warehouse time showing Nov 15, 2026, 10:05 AM."
TextEntry::make($order->shipped_at)
    ->label('Shipped, warehouse time')
    ->dateTime()
    ->timezone('America/Chicago'),
```

A calendar date or a time of day has no time zone to convert, so Halogen rejects a time zone on either kind of field.

## Showing phone numbers

If your team enters phone numbers with a [phone input](../forms/phone-input.md), use `phone` to group the digits and to call the number with a click:

```php title="app/Admin/CustomerResource.php" preview="A customer’s Phone showing +1 415 555 0142 as a link."
use Halogen\Entries\TextEntry;
use Halogen\Schema\PhoneFormat;

TextEntry::make($customer->phone)->phone(PhoneFormat::International),
```

The `PhoneFormat::National` format leaves out the calling code, as in `(415) 555-0142`. If the entry has a link or a tooltip of its own, it keeps that in place of the call. Text that isn't a phone number stays as it is.

## Showing names in place of codes

If you store a two-letter country code such as `US`, you may show the country's name in the viewer's language using `countryName`:

```php title="app/Admin/CustomerResource.php" preview="A customer’s country showing United States for the code US."
use Halogen\Entries\TextEntry;

TextEntry::make($customer->country)->countryName(),
```

For a currency code, `currencyName` shows the currency's name and its code:

```php title="app/Admin/OrderResource.php" preview="US Dollar (USD) for the code USD."
use App\Models\Order;

TextEntry::computed('currency', fn (Order $order): string => 'USD')->currencyName(),
```

You may also name a language using `languageName` and a time zone using `timeZoneName`. A time zone also shows its offset from UTC:

```php title="app/Admin/TeamResource.php" preview="Spanish as the locale and Europe/Madrid with its offset as the time zone."
TextEntry::make($user->locale)->languageName(),
TextEntry::make($user->timezone)->timeZoneName(),
```

If the browser doesn't know a code, the entry shows the stored value.

## Fitting long text

By default, long text continues on another line and keeps its own line breaks. You may cut it after a number of characters using `limit`:

```php title="app/Admin/ProductResource.php" preview="The name cut to Aria Wirel and an ellipsis."
use Halogen\Entries\TextEntry;

TextEntry::make($product->name)->limit(10),
```

To cut it at the end of a word, use `words`. In both cases, hovering over the text shows the full value:

```php title="app/Admin/ProductResource.php" preview="The name cut to Aria Wireless and an ellipsis."
TextEntry::make($product->name)->words(2),
```

If you'd rather limit the height, pass the number of lines to `lineClamp`:

```php title="app/Admin/OrderResource.php" preview="The first line of a delivery note, ending in an ellipsis."
TextEntry::make($order->notes)->lineClamp(1)->columnSpan(1),
```

To keep a value on one line, use `withoutWrap`. If the text is too long, it ends in an ellipsis:

```php title="app/Admin/OrderResource.php" preview="A delivery note on one line, ending in an ellipsis."
TextEntry::make($order->notes)->withoutWrap()->columnSpan(1),
```

Each limit must be at least one.

### Changing the size, weight and font

By default, an entry uses small text at a normal weight. You may make a value stand out like a heading using `size` and `weight`:

```php title="app/Admin/ProductResource.php" preview="The name Aria Wireless Headphones in large, semibold text."
use Halogen\Schema\FontWeight;
use Halogen\Schema\TextSize;

TextEntry::make($product->name)->size(TextSize::Lg)->weight(FontWeight::Semibold),
```

A monospace font helps your team tell similar codes apart. Choose one using `fontFamily`, and add a copy button using `copyable`:

```php title="app/Admin/ProductResource.php" preview="The SKU AUD-1001 in a monospace font beside a copy button."
use Halogen\Schema\FontFamily;

TextEntry::make($product->sku)
    ->label('SKU')
    ->fontFamily(FontFamily::Mono)
    ->copyable(),
```

## Showing a list

If the field holds a list, the entry separates its items with commas. To give each item its own line, use `list`:

```php title="app/Admin/CustomerResource.php" preview="Tags showing wholesale and vip on two lines."
use Halogen\Entries\TextEntry;

TextEntry::make($customer->tags)->list(),
```

To put a bullet before each item, use `bulleted`:

```php title="app/Admin/CustomerResource.php" preview="Tags showing wholesale and vip as two bullet points."
TextEntry::make($customer->tags)->bulleted(),
```

If you store the items in one string, pass the text between them to `separator`. Here, each keyword gets a badge:

```php title="app/Admin/ProductResource.php" preview="Four gray badges for over-ear, noise cancelling, bluetooth and travel."
TextEntry::make($product->keywords)
    ->separator(',')
    ->badge()
    ->placeholder('No keywords'),
```

### Limiting the number of items

To show the first few items and count the others, pass a number to `limitList`:

```php title="app/Admin/CustomerResource.php" preview="Two tags, wholesale and vip, followed by a count of two more."
TextEntry::make($customer->tags)->limitList(2),
```

You may let your team reveal the other items and hide them again using `expandableLimitedList`:

```php title="app/Admin/CustomerResource.php" preview="Five order numbers in badges above a button that shows two more."
TextEntry::relationship($customer->orders->number)
    ->label('Orders')
    ->badge()
    ->prefix('#')
    ->limitList(5)
    ->expandableLimitedList(),
```

The `list` and `bulleted` methods need a JSON column, a list that you calculate or a relationship to many records. The panel doesn't start if you use them on a column of text. `expandableLimitedList` needs `limitList`, and `separator` needs text.

## Showing formatted text

If your notes are written in Markdown, you may show them with their formatting using `markdown`:

```php title="app/Admin/OrderResource.php" preview="A delivery note with front desk in bold above two bullet points."
use Halogen\Entries\TextEntry;

TextEntry::make($order->notes)->markdown()->columnSpanFull(),
```

If the field already holds HTML, use `html`:

```php title="app/Admin/ProductResource.php" preview="A description with active noise cancelling in bold above two bullet points."
TextEntry::make($product->description)
    ->html()
    ->placeholder('Not written yet')
    ->columnSpanFull(),
```

In both cases, the server removes any HTML that the [rich editor](../forms/rich-editor.md) doesn't allow before it sends the text.

You may also place the entry [in a form](entries.md#using-an-entry-in-a-form), beside the field that edits the same text. It shows the text that is saved, so it follows your changes after you save them. If the field is [translatable](../forms/translatable-fields.md), the entry doesn't format the text.

### Showing images from a disk

A rich editor saves its images on a disk and keeps their paths in the HTML. To show them, pass the editor's disk to `fileAttachmentsDisk`:

```php title="app/Admin/ProductResource.php" preview="A description with a drawing of the headphones between two paragraphs."
use Halogen\Files\FileVisibility;

TextEntry::make($product->description)
    ->html()
    ->fileAttachmentsDisk('s3')
    ->fileAttachmentsVisibility(FileVisibility::Public),
```

By default, images on a disk whose `visibility` is `public` in `config/filesystems.php` have public URLs. On other disks, Halogen signs URLs that last 30 minutes. A private disk doesn't work with a column of a related record, nor with a value that you calculate.

In this example, anyone may read the bucket, so `fileAttachmentsVisibility` asks for public URLs. If you set the visibility without naming a disk, Halogen uses the default disk. Both methods need `html`, and the panel fails to start without it.

### Showing custom blocks

If the rich editor has [custom blocks](../forms/rich-editor.md#showing-blocks-on-the-view-page), pass their classes to `customBlocks`. The entry leaves out any block that you don't name. This method needs `html` too.

## Showing translated text

Your team chooses a content language on the page. To show a [translated field](../forms/translatable-fields.md) in that language, use `translatable`:

```php title="app/Admin/ProductResource.php" preview="A product summary in Spanish."
use Halogen\Entries\TextEntry;

TextEntry::make($product->summary)->translatable(),
```

The panel needs its content languages and a translation driver that handles the field. Halogen checks both in the panel's test. If a translation is missing and the driver falls back to another language, the entry names that language.

## Reading related records

You may show a field of a related record using `TextEntry::relationship`. Reach the field through the relationship. Here, the product shows its category's name:

```php title="app/Admin/ProductResource.php" preview="A category of Headphones."
use Halogen\Entries\TextEntry;

TextEntry::relationship($product->category->name)->label('Category'),
```

If the relationship holds many records, the entry shows a list. The [methods for lists](#showing-a-list) work on it too.

This entry only works in an infolist, because a form doesn't load related records.

`$product->category` names the relationship and `->name` the column of the related record. When the panel starts, Halogen checks both.

### Peeking at the related record

While your team looks at an order, they may need the customer's phone number. You may show more of the related record in a small card using `peek`, so nobody has to leave the page:

```php title="app/Admin/OrderResource.php" preview="A card open below Ethan Carter that shows the name, email, phone and country of the customer, and the date they joined."
TextEntry::relationship($order->customer->name)->label('Customer')->peek(),
```

The name has a dotted line below it. The card opens when someone rests the pointer on the name, focuses it or presses it. If the entry also has a link or a tooltip, a button beside the name opens the card.

The card shows the infolist of the customer's own resource, without its actions and the sections that [load later](entries.md#loading-a-section-later). Someone who may not view the customer sees the name alone.

To show only a few values, choose them with the `peekUsing` method. They appear in the order you name them:

```php title="app/Admin/OrderResource.php" preview="The same card with the email and phone of the customer alone."
use App\Models\Customer;
use Halogen\Eloquent\Columns;

TextEntry::relationship($order->customer->name)
    ->label('Customer')
    ->peekUsing(Customer::class, fn (Columns $customer): array => [
        $customer->email,
        $customer->phone,
    ]),
```

Each value must be an entry of the customer's infolist, and it keeps the label and the format it has there. You may also choose a related, calculated or counted value, as with the [peek of a column](../tables/relationship-columns.md#peeking-at-the-related-record).

A peek needs a relationship to one record, whose model has a resource with an infolist. Halogen checks this when the panel starts.

### Counting and adding up records

You may also show a summary of the related records. The count and the check take the relationship, and the others take the field to use:

- `TextEntry::count` shows how many records there are.
- `TextEntry::sum` adds up a field.
- `TextEntry::avg` shows the average of a field.
- `TextEntry::max` shows the largest value of a field, such as the last date.
- `TextEntry::min` shows the smallest.
- `TextEntry::exists` shows whether there are any records.

Here, an order shows a summary of its lines:

```php title="app/Admin/OrderResource.php" preview="Two order lines, two units, an average line price of $189.00 and Yes for Has items."
TextEntry::count($order->items)->label('Order lines'),
TextEntry::sum($order->items->quantity)->label('Units'),
TextEntry::avg($order->items->unit_price)->label('Average line price')->money('USD'),
TextEntry::exists($order->items)->label('Has items'),
```

If there are no records, the sum is zero, and the average, the largest and the smallest value show their placeholder.

If the panel has a resource for the related records, Halogen only counts those the user may list. Someone who can't list them receives no number at all.

## Calculating a value

You may work out a value from the record using `TextEntry::computed`. Give the entry a name, then a function that returns the value. Here, the margin is the price without the cost:

```php title="app/Admin/ProductResource.php" preview="A margin of $130.50."
use App\Models\Product;
use Halogen\Entries\TextEntry;

TextEntry::computed('margin', fn (Product $product): ?string => $product->cost === null
    ? null
    : bcsub($product->price, $product->cost, 2))
    ->money('USD')
    ->placeholder('No cost set')
    ->visibleFor('viewCost'),
```

The function runs on the server. To show the placeholder, return `null`. A margin gives away the cost, so it uses [the same ability](entries.md#deciding-who-sees-a-value).

## Loading a value from another service

If the value comes from another service, use `TextEntry::loaded`. Its function loads the values, as `Tracking::deliveries` does on [Relationship Columns](../tables/relationship-columns.md). Here, the carrier knows where the parcel is:

```php title="app/Admin/OrderResource.php" preview="Order 10263 beside a delivery that reads Out for delivery."
use Halogen\Entries\TextEntry;

TextEntry::loaded('delivery', Tracking::deliveries(...))->placeholder('Not with the carrier'),
```

The function receives a list of records and returns their values by ID. You may share it with a [column that loads a page of values](../tables/relationship-columns.md) at once. On the View page, the list holds one record. If the answer leaves the record out, the entry shows its placeholder.

If a [plugin](../plugins/index.md) stores a value in its own table, you may show it using `TextEntry::loaded`. Pass the `load` method of the plugin's related value. Here, the products show the reorder point of a stock plugin in both a column and an entry:

```php title="app/Admin/ProductResource.php"
use App\Admin\Plugins\ReorderPoints;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

public function table(Columns $product): Table
{
    return Table::make([
        TextColumn::make($product->name),
        TextColumn::loaded('reorder_below', (new ReorderPoints)->load(...))
            ->label('Reorder below')
            ->placeholder('Default')
            ->visibleFor('create'),
    ]);
}

public function infolist(Columns $product): Infolist
{
    return Infolist::make([
        TextEntry::make($product->name),
        TextEntry::loaded('reorder_below', (new ReorderPoints)->load(...))
            ->label('Reorder below')
            ->placeholder('Default')
            ->visibleFor('create'),
    ]);
}
```

The entry doesn't know about the plugin's form field. If only some users may see the field, give the entry the same `visibleFor`.

## Available methods

A text entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Value | `TextEntry::make`, `TextEntry::enum` | Read a field from the record. |
| Affixes | `prefix`, `suffix` | Put text before or after the value. |
| Badge | `badge` | Put each value in a badge. |
| Names and colors | `labels`, `colors`, `color` | Name and color each value, or color them all. |
| Icon of each value | `icons`, `withoutIcons` | Show an icon in each value's badge. |
| Avatar | `avatar` | Show a person's initials before the name. |
| Icon | `icon`, `iconColor`, `iconPosition` | Show an icon on either side. |
| Numbers | `numeric`, `money`, `moneyUsing`, `locale` | Set decimal places, one currency, a currency for each record or a language tag. |
| Minor units | `minorUnits` | Read an amount stored in cents. |
| Dates | `date`, `dateTime`, `time`, `since` | Show a date, a time, both or the age. |
| Detail | `dateStyle`, `timeStyle` | Set the length of the date and the time. |
| Hover | `dateTooltip` | Show another format on hover and focus. |
| Time zone | `timezone` | Show a timestamp in one place's time. |
| Phone numbers | `phone` | Group a phone number and link it to a call. |
| Codes | `countryName`, `currencyName`, `languageName`, `timeZoneName` | Show the name of a code. |
| Length | `limit`, `words`, `lineClamp`, `withoutWrap` | Limit characters, words or lines. |
| Text style | `size`, `weight`, `fontFamily` | Change the size, weight or font. |
| Copy | `copyable` | Add a copy button. |
| Lists | `list`, `bulleted`, `separator` | Give each item a line, add bullets or split a string. |
| Long lists | `limitList`, `expandableLimitedList` | Count the other items or let users reveal them. |
| Formatted text | `markdown`, `html` | Show Markdown or HTML. |
| Images in HTML | `fileAttachmentsDisk`, `fileAttachmentsVisibility` | Choose the disk and public or signed URLs. |
| Blocks in HTML | `customBlocks` | Show a rich editor's custom blocks. |
| Translation | `translatable` | Follow the content language. |
| Related field | `TextEntry::relationship` | Read a field from related records. |
| Related card | `peek`, `peekUsing` | Show more of the related record in a card. |
| Summary | `TextEntry::count`, `sum`, `avg`, `max`, `min`, `exists` | Count, add up, average or check related records, or show their largest or smallest value. |
| Calculation | `TextEntry::computed` | Work out a value from the record. |
| Loading | `TextEntry::loaded` | Load a value by key or from a plugin's table. |
