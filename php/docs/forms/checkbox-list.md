# Checkbox List

Let your team check several options from a list that is always in view.

## Introduction

A checkbox list shows every option at once and lets your team check several. You may pass the options to the `options` method:

```php title="app/Admin/CustomerResource.php" preview="A Newsletters list with What’s new this week and Sales and coupons, both checked."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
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
            CheckboxList::make($customer->newsletters)->options([
                'new_arrivals' => "What's new this week",
                'offers' => 'Sales and coupons',
            ]),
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

The values of the checked boxes are saved as a list. The column must be able to hold one, such as a JSON column that your model casts to `array`. When the form is submitted, the server checks that each value is one of the options.

If you have many options, a [select](select.md#selecting-multiple-options) takes less space. If your team should choose only one, use a [radio](radio.md).

Like every field, a checkbox list also has methods such as `label` and `required`. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your options are an enum, you don't need to write the labels again. The `CheckboxList::enum` method offers every case with its label:

```php title="app/Admin/CustomerResource.php" preview="A Newsletters list with New arrivals and Offers checked, and Back in stock not."
use Halogen\Form\CheckboxList;

CheckboxList::enum($customer->newsletters),
```

The options appear in the order of the cases in your enum. The [enums page](../resources/enums.md) shows how to write the labels.

In your model, cast the column with `AsEnumCollection::of(Newsletter::class)`.

### Grouping options

You may put related options under a heading using the `optionGroups` method:

```php title="app/Admin/CustomerResource.php" preview="New arrivals and Back in stock under a Products heading, then Offers under a Savings heading."
CheckboxList::make($customer->newsletters)->optionGroups([
    'Products' => ['new_arrivals' => 'New arrivals', 'back_in_stock' => 'Back in stock'],
    'Savings' => ['offers' => 'Offers'],
]),
```

Each key is a heading, and its value holds the options under it.

You may also add options without a heading using `options`. They come before the groups. A value may only appear once, even in different groups.

## Setting the default options

You may check some options in advance on the create page using the `default` method:

```php title="app/Admin/CustomerResource.php" preview="A Newsletters list with New arrivals and Back in stock checked, and Offers not."
use App\Enums\Newsletter;
use Halogen\Form\CheckboxList;

CheckboxList::enum($customer->newsletters)->default(Newsletter::NewArrivals, Newsletter::BackInStock),
```

If the default depends on who is creating the record, pass a function to `defaultUsing`. In this example, "New arrivals" is checked when staff add a customer, and nothing is checked when an admin adds one:

```php title="app/Admin/CustomerResource.php"
use Illuminate\Support\Facades\Auth;

CheckboxList::enum($customer->newsletters)->defaultUsing(
    fn (): array => Auth::user()?->isAdmin() ? [] : [Newsletter::NewArrivals],
),
```

A default never changes a record that already exists.

## Selecting all options at once

If your team often checks every option, you may add a "Select all" link using the `bulkToggleable` method:

```php title="app/Admin/CustomerResource.php" preview="A Newsletters list with a Select all link above its three options."
use Halogen\Form\CheckboxList;

CheckboxList::enum($customer->newsletters)->bulkToggleable(),
```

If the options are in [groups](#grouping-options), each heading has a link of its own, which only changes the options under it.

Once every option is checked, a link reads "Deselect all". It never changes a disabled option. While someone searches the list, it only changes the options they see.

The links don't appear when the list has a [maximum](#limiting-the-number-of-options).

## Limiting the number of options

You may set how many options your team may check using the `maxItems` method. Once they reach the limit, the other boxes are disabled:

```php title="app/Admin/CustomerResource.php" preview="A Newsletters list with two options checked and the third faded, since two is the limit."
use Halogen\Form\CheckboxList;

CheckboxList::enum($customer->newsletters)->maxItems(2),
```

To set the lowest number, use the `minItems` method:

```php title="app/Admin/CustomerResource.php"
CheckboxList::enum($customer->newsletters)->minItems(2),
```

If nothing is checked, the form sends an empty list, and the server refuses it when there is a minimum. The minimum is only skipped when a request leaves the field out or sends `null`.

### Limiting the size of a request

By default, the server refuses a request with more than 500 values for the field. You may change this number using the `maxItemsForProcessing` method:

```php title="app/Admin/CustomerResource.php"
CheckboxList::enum($customer->newsletters)->maxItemsForProcessing(1000),
```

## Disabling options

Sometimes you want to show an option without letting anyone check it. You may do this using the `disabledOptions` method:

```php title="app/Admin/CustomerResource.php" preview="A Newsletters list with the Back in stock box faded, since it is disabled."
use App\Enums\Newsletter;
use Halogen\Form\CheckboxList;

CheckboxList::enum($customer->newsletters)->disabledOptions(Newsletter::BackInStock),
```

The server refuses a disabled option too.

If the answer depends on the user, pass a function to `disabledOptionsUsing` instead. It runs for each request and receives each value as text.

## Adding descriptions

If a label isn't enough, you may show a line of text under each option using the `descriptions` method:

```php title="app/Admin/CustomerResource.php" preview="A Newsletters list with a line of text under each newsletter."
use Halogen\Form\CheckboxList;

CheckboxList::enum($customer->newsletters)->descriptions([
    'new_arrivals' => 'The products added to the catalog each week.',
    'offers' => 'Sales and coupons, a few times a month.',
    'back_in_stock' => 'A product the customer looked at is in stock again.',
]),
```

## Drawing the options as cards

You may give each option a card of its own using the `cards` method. The `icons` method adds an icon to each card:

```php title="app/Admin/CustomerResource.php" preview="Three newsletters as cards, each with an icon and a description. New arrivals and Offers are checked."
use App\Enums\Newsletter;
use Halogen\Form\CheckboxList;

CheckboxList::enum($customer->newsletters)
    ->descriptions(Newsletter::descriptions())
    ->cards()
    ->icons(Newsletter::icons()),
```

A click anywhere on a card checks its option or clears it.

Each key is an option's value. The cards show the icons of an [enum that has them](../resources/enums.md#choosing-the-icons) without this call, and `withoutIcons` leaves them out. Only cards show an icon.

## Arranging the options in columns

By default, the options are stacked. You may split them into columns using the `columns` method:

```php title="app/Admin/CustomerResource.php" preview="New arrivals and Offers side by side, with Back in stock on the next row."
use Halogen\Form\CheckboxList;

CheckboxList::enum($customer->newsletters)->columns(2),
```

If the form is too narrow, the list shows fewer columns.

### Changing the columns with the width

To choose the number of columns for each width yourself, pass an array of sizes. This list has one column, and three once the space around it is at least `md` wide:

```php title="app/Admin/CustomerResource.php" preview="The three newsletters side by side in one row."
CheckboxList::enum($customer->newsletters)->columns(['default' => 1, 'md' => 3]),
```

The layout page lists [how wide each size is](layout.md#container-sizes).

### Filling the columns from top to bottom

By default, the options fill each row before the next. You may fill the first column before the second using the `gridDirection` method:

```php title="app/Admin/CustomerResource.php" preview="New arrivals above Offers in the first column, with Back in stock in the second."
use Halogen\Schema\GridDirection;

CheckboxList::enum($customer->newsletters)->columns(2)->gridDirection(GridDirection::Column),
```

## Choosing related records

If your options are records in a many-to-many relationship, you may show a checkbox for each one. Pass the relationship and the column to show as the label to `CheckboxList::belongsToMany`. This example also has a search box, which you add using the `searchable` method:

```php title="app/Admin/ProductResource.php" preview="Six tags in columns under a search box, with Wireless, Noise cancelling, Bestseller and Travel checked."
use Halogen\Form\CheckboxList;

CheckboxList::belongsToMany($product->tags->name)->columns(3)->searchable(),
```

When the form is saved, Halogen adds and removes rows in the join table to match the checked boxes. The related model needs a resource in the same panel, and the list offers the records of that resource.

The search looks at the labels, the descriptions and the headings, in the browser. It ignores case and accents, and each word may match a different one: "create posts" finds "Create" under the heading "Posts". You may add it to any checkbox list.

:::warning
The list shows the first 50 records, in the order of their labels. You may change this number using the `optionsLimit` method. For a long list, use a [relationship select](relationship-select.md#many-to-many-relationships), which searches all of them.
:::

You can't add your own options to a list of related records, or disable some of them.

## Loading and saving the options yourself

Sometimes neither a column nor a relationship holds the checked values. For example, another package may keep them in a table of its own. You may then write a [related value](../customization/custom-components.md), which loads the options and saves the choice.

Extend `RelatedValue`, implement the `OffersOptions` interface and return the options from its `options` method. Then pass a name and your value to `CheckboxList::related`:

```php title="app/Admin/TagSlugs.php"
use App\Models\Product;
use App\Models\Tag;
use App\Models\User;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\OffersOptions;
use Halogen\RelatedValues\Option;
use Halogen\RelatedValues\Options;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/**
 * A product's tags by slug, which its `product_tag` rows hold. Only an admin adds the On sale tag.
 *
 * @extends RelatedValue<Product, array<int, string>>
 *
 * @implements OffersOptions<Product>
 */
final class TagSlugs extends RelatedValue implements OffersOptions
{
    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        foreach ($records->load('tags') as $product) {
            yield $product->id => $product->tags->map(fn (Tag $tag): string => $tag->slug)->all();
        }
    }

    public function options(?Model $record): Options
    {
        $user = Auth::user();
        $isAdmin = $user instanceof User && $user->isAdmin();

        return Options::make(Tag::query()->orderBy('name')->get()->map(function (Tag $tag) use ($isAdmin): Option {
            $option = Option::make($tag->slug, $tag->name);

            return $tag->slug === 'sale' && ! $isAdmin
                ? $option->description('Only an admin adds this tag.')->disabled()
                : $option;
        })->all());
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $record->tags()->sync(Tag::query()->whereIn('slug', $value)->get());

        return null;
    }
}
```

```php title="app/Admin/ProductResource.php"
use Halogen\Form\CheckboxList;

CheckboxList::related($product->input('tag_slugs'), new TagSlugs)->columns(3)->searchable(),
```

The `load` method returns the saved values of each record, and `save` receives the values that your team checked. Halogen saves them in the same transaction as the record, so a failure undoes both.

The options may differ for each record and user. In this example, only an admin can add the "On sale" tag.

Build the list with `Options::make`. It takes labels by value, or options from `Option::make`. Add options under a heading with `group`. You may add a line of text to an option with `description`, or stop anyone from checking it with `disabled`.

Nobody can add a value that is disabled or that you don't offer, but a record that already holds it may keep it. The server checks this first, then calls the `check` method of your type, if you wrote one.

These lists take their options from your type alone, so methods such as `options`, `optionGroups`, `descriptions`, `icons` and `disabledOptionsUsing` don't apply to them.

## Available methods

A checkbox list also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `options`, `CheckboxList::enum`, `optionGroups` | Supply value and label pairs, enum choices or named groups. |
| Starting options | `default`, `defaultUsing` | Check options in advance on the create page. |
| Bulk selection | `bulkToggleable` | Add a link that checks or clears every option. |
| Count | `minItems`, `maxItems` | Bound the number of checked options. |
| Related records | `optionsLimit` | Change how many related records the list shows. |
| Request limit | `maxItemsForProcessing` | Change the 500-value processing limit. |
| Unavailable choices | `disabledOptions`, `disabledOptionsUsing` | Show options that nobody can check or save. |
| Details | `descriptions` | Explain each option under its label. |
| Cards | `cards` | Draw each option as a card. |
| Icons | `icons`, `withoutIcons` | Show an icon on each card. |
| Columns | `columns` | Split the options into columns. |
| Fill direction | `gridDirection` | Fill the columns across or down. |
| Search | `searchable` | Filter the options by their label, description and heading. |
| Related records | `CheckboxList::belongsToMany` | Save the choice through a join table. |
| Custom storage | `CheckboxList::related` | Load the options and save the choice in your own code. |
