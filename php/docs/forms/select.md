# Select

Let your team choose one or more options from a list.

## Introduction

A select lets your team choose from a list of options. You may pass the options to the `options` method:

```php title="app/Admin/OrderResource.php" preview="An open Status select offering Waiting for payment, Being packed and With the carrier, which is chosen."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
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
            Select::make($order->status)->options([
                'pending' => 'Waiting for payment',
                'processing' => 'Being packed',
                'shipped' => 'With the carrier',
            ]),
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

Each option has a value and a label. Your team sees the label, and only the value is saved, so you may change a label later without updating your records.

You don't need to write a validation rule for the options. When the form is submitted, the server checks that the value is one of them.

Like every field, a select also has methods such as `label`, `required` and `helperText`. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your column is an enum, you don't need to list its cases again. The `Select::enum` method reads their labels for you:

```php title="app/Admin/OrderResource.php" preview="An open Status select offering the five order statuses, with Shipped chosen."
use Halogen\Form\Select;

Select::enum($order->status),
```

The options appear in the order you declare the cases. The [enums page](../resources/enums.md) shows how to write the labels.

### Grouping options

If the list is long, you may put related options under a heading using the `optionGroups` method:

```php title="app/Admin/CustomerResource.php" preview="An open Country select with Canada and United States under North America, and France and Germany under Europe."
Select::make($customer->country)->optionGroups([
    'North America' => ['Canada' => 'Canada', 'United States' => 'United States'],
    'Europe' => ['France' => 'France', 'Germany' => 'Germany'],
]),
```

A value may only appear once, even in different groups.

### Boolean options

For a boolean column, the `Select::boolean` method offers "Yes" and "No":

```php title="app/Admin/ProductResource.php" preview="An open Featured select offering Yes, which is chosen, and No."
Select::boolean($product->featured),
```

### Countries, currencies, languages and time zones

Halogen includes these lists, so you don't have to write them yourself. A country select saves a two-letter code, such as `VN`, and shows the country's name in the user's language:

```php title="app/Admin/CustomerResource.php" preview="An open Country select with a search field, listing every country from Afghanistan on."
Select::country($customer->country)->required(),
```

A time zone is saved by its name, such as `Asia/Ho_Chi_Minh`:

```php title="app/Admin/UserResource.php"
Select::timeZone($user->timezone)->nullable(),
```

Debian's and Ubuntu's own PHP packages leave out the former names of time zones, such as `Asia/Saigon`. If your records still hold one, install the `tzdata-legacy` package.

For a currency, use `Select::currency`, which saves a code such as `VND`. For a language, use `Select::language`, which saves a tag such as `vi`.

All four lists have a search box. To move the options your team uses most to the top, use the `preferred` method:

```php title="app/Admin/CustomerResource.php" preview="An open Country select with United States and United Kingdom above the other countries."
Select::country($customer->country)->preferred('US', 'GB'),
```

To offer only some of them, use the `only` method. In this example, your team chooses between two languages:

```php title="app/Admin/UserResource.php" preview="An open Locale select offering English, which is chosen, and Spanish."
Select::language($user->locale)->nullable()->only('en', 'es'),
```

## Searching options

When there are many options, you may add a search box using the `searchable` method:

```php title="app/Admin/CustomerResource.php" preview="An open Country select whose field takes text to search, offering Canada and United States."
use Halogen\Form\Select;

Select::make($customer->country)->options($countries)->searchable(),
```

The search runs in the browser, over the options that are already on the page.

### Searching on the server

If you have too many options to load at once, you may search for them on the server instead. Pass a function to `searchResultsUsing`. It receives what the user typed and returns the options that match, so it may query your database or call another service.

You also need the `optionLabelsUsing` method, which returns the label of a value that is already saved. When someone opens a record to edit it, they haven't searched for anything yet, and the saved value has no label:

```php title="app/Admin/OrderResource.php"
use App\Models\Customer;

Select::make($order->shipping_country)
    ->searchResultsUsing(fn (string $search): array => Customer::query()
        ->whereLike('country', "%{$search}%")
        ->distinct()
        ->limit(50)
        ->get(['country'])
        ->mapWithKeys(fn (Customer $customer): array => [$customer->country => $customer->country])
        ->all())
    ->optionLabelsUsing(fn (array $countries): array => array_combine($countries, $countries)),
```

:::warning
Halogen also uses this label to validate the form. If you return a label for a value, users may save that value. Only return labels for values they are allowed to choose.
:::

If your options are records of another model, use a [relationship select](relationship-select.md) instead. It searches them for you.

### Changing the search delay

Halogen waits for the user to stop typing before it searches on the server. If your search is slow or expensive, you may wait longer using the `searchDebounce` method:

```php title="app/Admin/OrderResource.php"
Select::relationship($order->customer->name)->searchDebounce(500)->required(),
```

## Options that depend on another field

Sometimes the options depend on another field, as the regions of a country do. You may load them using the `optionsUsing` method:

```php title="app/Admin/CustomerResource.php" preview="A customer in the United States, with an open Region select offering California, New York and Texas."
use Halogen\Form\Select;

Select::make($customer->country)->options(['Canada' => 'Canada', 'United States' => 'United States']),
Select::make($customer->region)
    ->nullable()
    ->optionsUsing(fn (string $country): array => match ($country) {
        'Canada' => ['ON' => 'Ontario', 'QC' => 'Quebec'],
        'United States' => ['CA' => 'California', 'NY' => 'New York', 'TX' => 'Texas'],
        default => [],
    }, $customer->country),
```

Until the user chooses a country, there are no regions to choose. When they change the country, Halogen loads the regions again and clears the chosen one if it isn't among them. When the form is saved, the server checks that the region belongs to the country.

To depend on several fields, pass their columns after the function. It receives their values as strings, in the same order:

```php title="app/Admin/OrderResource.php"
Select::make($order->shipping_method)->optionsUsing(fn (string $country, string $giftWrap): array => [
    'standard' => 'Standard',
    ...($giftWrap === 'true' ? [] : ['express' => 'Express']),
    ...($country === 'United States' ? ['pickup' => 'Pickup'] : []),
], $order->shipping_country, $order->gift_wrap),
```

### Depending on the form around an item

A select in an item of a [repeater](repeater.md) or a [builder](builder.md) may depend on a field of the form around it. Pass the column to the `outerField` function. Here each address offers the cities of the customer's country:

```php title="app/Admin/CustomerResource.php"
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

use function Halogen\Form\outerField;

Select::make($customer->country)->options(['Canada' => 'Canada', 'United States' => 'United States']),
Repeater::make($customer->addresses, Address::class, fn (Columns $address): array => [
    Select::make($address->city)->optionsUsing(fn (string $country): array => match ($country) {
        'Canada' => ['Montreal' => 'Montreal', 'Toronto' => 'Toronto'],
        'United States' => ['Austin' => 'Austin', 'New York' => 'New York'],
        default => [],
    }, outerField($customer->country)),
]),
```

When the user changes the country, every address loads its cities again and clears a city that isn't among them. When the form is saved, the server checks each city against the country that is saved with it.

You may pass columns of the item and `outerField` together.

## Selecting multiple options

If your column stores a list, your team may choose several options. Use the `multiple` method:

```php title="app/Admin/CustomerResource.php" preview="An open Newsletters select with New arrivals and Offers chosen, and Back in stock not."
use Halogen\Form\Select;

Select::enum($customer->newsletters)->nullable()->multiple(),
```

The column must be able to hold a list, such as one that your model casts to `array`.

### Limiting the number of options

You may set how many options your team must choose using `minItems`, and how many they may choose using `maxItems`:

```php title="app/Admin/CustomerResource.php"
Select::enum($customer->newsletters)->nullable()->multiple()->minItems(1)->maxItems(2),
```

### Reordering the selected options

If the order matters, use the `reorderable` method. Your team may then drag the chosen options or move them with the arrows, and the list is saved in that order:

```php title="app/Admin/CustomerResource.php" preview="A Newsletters select holding the first two choices, each with a drag handle, two arrows and a remove button."
// The customer's welcome email leads with the first newsletter.
Select::enum($customer->newsletters)->nullable()->multiple()->reorderable(),
```

### Limiting the size of a request

By default, the server refuses a request with more than 500 chosen options. You may change this number using the `maxItemsForProcessing` method:

```php title="app/Admin/CustomerResource.php"
Select::enum($customer->newsletters)->nullable()->multiple()->maxItemsForProcessing(20),
```

## Setting a default option

You may choose an option in advance on the create page using the `default` method:

```php title="app/Admin/CustomerResource.php"
use App\Enums\Newsletter;
use Halogen\Form\Select;

Select::enum($customer->newsletters)->nullable()->multiple()->default(Newsletter::NewArrivals),
```

If the default depends on who is creating the record, pass a function to `defaultUsing`. In this example, orders that an admin creates start as already paid:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use Illuminate\Support\Facades\Auth;

// Admins enter the orders that a customer pays by invoice, already paid.
Select::enum($order->status)->defaultUsing(
    fn (): OrderStatus => Auth::user()?->isAdmin() ? OrderStatus::Processing : OrderStatus::Pending,
),
```

A default never changes a record that already exists.

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the `disabledOptionsUsing` method. In this example, only the carrier marks an order as delivered:

```php title="app/Admin/OrderResource.php" preview="An open Status select with Delivered faded, since it is disabled."
use Halogen\Form\Select;

// The carrier's tracking marks an order delivered, never the team.
Select::enum($order->status)->disabledOptionsUsing(fn (string $status): bool => $status === 'delivered'),
```

The server refuses a disabled option too.

If you already know which values to disable, pass them to the `disabledOptions` method instead of writing a function.

### Preventing the same option twice in a repeater

Inside a [repeater](repeater.md), you may want each item to have a different option. The `distinctSiblingOptions` method disables the options that other items have already taken:

```php title="app/Admin/CustomerResource.php" preview="Two addresses, the first labelled Home. The open select of the second has Home faded, and offers Work and Warehouse."
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

Repeater::make($customer->addresses, Address::class, fn (Columns $address): array => [
    Select::make($address->label)
        ->options(['home' => 'Home', 'work' => 'Work', 'warehouse' => 'Warehouse'])
        ->distinctSiblingOptions()
        ->required(),
]),
```

If two items are submitted with the same option anyway, the later one shows an error.

## Customizing the options

### Adding descriptions

If a label isn't enough, you may show a line of text under each option using the `descriptions` method:

```php title="app/Admin/CustomerResource.php" preview="An open Newsletters select with a line of text under each newsletter."
use App\Enums\Newsletter;
use Halogen\Form\Select;

Select::enum($customer->newsletters)->nullable()->multiple()->descriptions(Newsletter::descriptions()),
```

### Adding icons

You may show an icon beside each option by passing the icons by value to the `icons` method. An [enum with icons](../resources/enums.md#choosing-the-icons) shows them without this call, and `withoutIcons` leaves them out:

```php title="app/Admin/OrderResource.php" preview="An open Status select with an icon before each status."
use App\Enums\OrderStatus;

Select::enum($order->status)->icons(OrderStatus::icons()),
```

### Opening the list above the field

By default, the list opens below the field, or above it when there isn't enough room. To always open it above, use the `position` method:

```php title="app/Admin/CustomerResource.php"
use Halogen\Schema\SelectPosition;

Select::make($customer->country)->options($countries)->position(SelectPosition::Top),
```

## Customizing the empty state

### Preventing the selection from being cleared

If you call the `nullable` method on the field, your team may clear their choice. You may stop this using the `withoutSelectablePlaceholder` method. They may still leave the field empty, but once they have chosen an option, they can only change it to another one:

```php title="app/Admin/CustomerResource.php" preview="An open Region select reading Choose a state, offering California, New York and Texas."
use Halogen\Form\Select;

Select::make($customer->region)
    ->nullable()
    ->options(['CA' => 'California', 'NY' => 'New York', 'TX' => 'Texas'])
    ->placeholder('Choose a state')
    ->withoutSelectablePlaceholder(),
```

This only changes what the form offers. If the server must refuse an empty value, use `required`.

### Changing the empty message

When a list has no options, or a search finds none, it says "No options found". You may change this text using the `emptyMessage` method:

```php title="app/Admin/CustomerResource.php" preview="An open Region select saying Addresses in this country have no region."
Select::make($customer->region)
    ->nullable()
    ->optionsUsing(fn (string $country): array => match ($country) {
        'Canada' => ['ON' => 'Ontario', 'QC' => 'Quebec'],
        'United States' => ['CA' => 'California', 'NY' => 'New York', 'TX' => 'Texas'],
        default => [],
    }, $customer->country)
    ->emptyMessage('Addresses in this country have no region.'),
```

A good message says what to do next. This one sends your team to the page where they can add the missing customer:

```php title="app/Admin/OrderResource.php"
Select::relationship($order->customer->name)
    ->required()
    ->emptyMessage('No customer by that name. Add them from Customers first.'),
```

To change the text of every select in the panel, [change the panel's own text](../panels/languages.md#reword-english-messages) instead.

## Adding text or an icon beside the field

You may show text before the field using `prefix` and after it using `suffix`. The text isn't saved with the value:

```php title="app/Admin/CustomerResource.php" preview="A Discount select on 10 with a % off add-on after it."
use Halogen\Form\Select;

Select::make($customer->discount)->options([0 => '0', 5 => '5', 10 => '10', 15 => '15'])->suffix('% off'),
```

To show an icon instead, use `prefixIcon` or `suffixIcon`:

```php title="app/Admin/OrderResource.php" preview="A Status select showing Shipped with a truck icon before the control."
use Halogen\Schema\Icon;

Select::enum($order->status)->prefixIcon(Icon::Truck),
```

## Available methods

A select also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `options`, `Select::enum`, `optionGroups` | Supply value and label pairs, enum choices or named groups. |
| Yes and no | `Select::boolean` | Offer both states of a boolean. |
| Dependent choices | `optionsUsing` | Reload from [other fields](conditional-fields.md#dependent-options). |
| Server search | `searchResultsUsing`, `optionLabelsUsing` | Find matches and resolve stored values. |
| Standard codes | `Select::timeZone`, `Select::country`, `Select::currency`, `Select::language` | Offer time zones, countries, currencies or languages. |
| Code lists | `only`, `preferred` | Restrict accepted codes or put favourites first. |
| List column | `multiple`, `minItems`, `maxItems` | Declare multiple selection explicitly and bound the count. |
| Order | `reorderable` | Save the order the user chooses. |
| Request limit | `maxItemsForProcessing` | Change the 500-value processing limit. |
| Repeater | `distinctSiblingOptions` | Disable choices taken by siblings and reject duplicates. |
| Search | `searchable`, `searchDebounce` | Filter labels or set the delay before a search. |
| Details | `descriptions`, `icons`, `withoutIcons` | Explain or illustrate choices. |
| Unavailable choices | `disabledOptionsUsing`, `disabledOptions` | Show options the user can't select or save. |
| Empty message | `emptyMessage` | Set the text shown when there is nothing to choose. |
| Clearing | `withoutSelectablePlaceholder` | Remove the empty choice and clear button. |
| Menu | `position` | Choose the opening side. |
| Affixes | `prefix`, `suffix`, `prefixIcon`, `suffixIcon` | Put text or icons beside the control. |
