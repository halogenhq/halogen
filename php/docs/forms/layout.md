# Layout

Arrange fields in columns, put a sidebar beside them and add notes between them.

## Introduction

By default, each field of a form takes a full row. To put fields side by side, place them in a `Grid`:

```php title="app/Admin/CustomerResource.php" preview="Name across the full row, with Email and Phone side by side below it."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Grid;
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
            Grid::make()->schema([
                TextInput::make($customer->email)->email()->required(),
                TextInput::make($customer->phone)->tel()->nullable(),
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

A grid is a layout. It changes where fields appear, and never what is saved. You add its fields with `schema`, and you may place one layout inside another.

This page covers grids, rows and the notes you may add between fields. For fields under a heading, in tabs or in steps, see [sections, tabs and wizards](sections.md). An [infolist](../infolists/entries.md) uses the same layouts.

## Choosing the number of columns

By default, a grid has two columns. You may choose another number using `columns`. The form has this method too, but its fields still take the full row until you give them a [column span](fields.md#arranging-fields-in-columns):

```php title="app/Admin/OrderResource.php" preview="Number and Total side by side, Shipping country below them, and a Notes textarea across the full row."
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;

return Form::make([
    TextInput::make($order->number)->prefix('#')->required()->columnSpan(1),
    TextInput::make($order->total)->prefix('$')->required()->columnSpan(1),
    TextInput::make($order->shipping_country)->required()->columnSpan(1),
    Textarea::make($order->notes)->nullable()->rows(3)->columnSpanFull(),
])->columns(3);
```

The number is a maximum. If the form is too narrow for three columns, it shows two, and one on a phone.

### Adapting to the available width

You may choose the number of columns for each width yourself. Start with the narrowest form, then add a size from which the number changes. Pass them to `columns` as an array:

```php title="app/Admin/CustomerResource.php" preview="Name, Email, Phone and Country side by side in one row of four columns."
use Halogen\Form\Grid;

Grid::make()->columns(['default' => 1, 'sm' => 2, 'xl' => 4])->schema([
    TextInput::make($customer->name)->required(),
    TextInput::make($customer->email)->email()->required(),
    TextInput::make($customer->phone)->tel()->nullable(),
    TextInput::make($customer->country)->required(),
]),
```

This form has one column at first, two from 24rem and four from 36rem. The width is that of the space around the grid, not of the window, so a form in a narrow modal has fewer columns than on a full page.

These are the sizes:

| Size | Width | Size | Width |
|---|---|---|---|
| `xs` | 20rem | `3xl` | 48rem |
| `sm` | 24rem | `4xl` | 56rem |
| `md` | 28rem | `5xl` | 64rem |
| `lg` | 32rem | `6xl` | 72rem |
| `xl` | 36rem | `7xl` | 80rem |
| `2xl` | 42rem | | |

In the array, use the names above and `default` for the narrowest form. Methods that take one size, such as `from`, take a case of `ContainerSize`, such as `ContainerSize::Sm` or `ContainerSize::ThreeXl`.

### Placing a layout in a grid

A layout may take several columns of the grid around it, as a field does. The `columnSpan`, `columnSpanFull`, `columnStart` and `columnOrder` methods work as they do [on a field](fields.md#arranging-fields-in-columns). For a span that changes with the width, pass such an array to `columnSpan`.

## Putting a sidebar beside the form

A `Flex` puts its children in one row. In this example, a small section with the status sits beside the details:

```php title="app/Admin/ProductResource.php" preview="A Details section with the name and price beside a Status section with Featured on."
use Halogen\Form\Flex;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Schema\ContainerSize;

Flex::make()->from(ContainerSize::Md)->schema([
    Section::make('Details')->schema([
        TextInput::make($product->name)->required(),
        TextInput::make($product->price)->prefix('$')->required(),
    ]),
    Section::make('Status')->withoutGrow()->schema([
        Toggle::make($product->featured),
    ]),
]),
```

The `from` method sets the width from which the children share a row. Below it, they are stacked. If you leave it out, they stay side by side on every screen.

By default, the children share the row equally. The `withoutGrow` method keeps a section or a group at 20rem, and the others take the rest. On a full page, `3xl` is a good width for a form with a sidebar.

## Grouping fields

A `Group` keeps fields together without drawing anything around them. You may use it to stack several sections on one side of a `Flex`, or to give several fields [one condition](conditional-fields.md#showing-several-fields-together).

A group has one column, and you may give it more using `columns`. Its fields may also belong to a [related record](sections.md#edit-one-related-record), such as the customer of an order.

## Joining inputs under one label

Some values read as one, such as a region and its country. A `FusedGroup` joins their inputs into one box with a single label:

```php title="app/Admin/CustomerResource.php" preview="California and United States joined in one box under the label Region and country."
use Halogen\Form\FusedGroup;
use Halogen\Form\TextInput;

FusedGroup::make('Region and country')->columns(3)->schema([
    TextInput::make($customer->region)->nullable(),
    TextInput::make($customer->country)->required()->columnSpan(2),
]),
```

Each input takes an equal part of the box. To make one wider, set the number of parts using `columns`, then give the input a `columnSpan`.

Each field keeps its own rules, and any errors appear together below the box. Screen readers still read each field's own label. If the box is too narrow, the inputs are stacked.

## Placing labels beside the inputs

By default, a label sits above its input. The `inlineLabel` method moves every label of a layout beside its input:

```php title="app/Admin/CustomerResource.php" preview="A Contact section with the Email and Phone labels to the left of their inputs."
use Halogen\Form\Section;
use Halogen\Form\TextInput;

Section::make('Contact')->inlineLabel()->schema([
    TextInput::make($customer->email)->email()->required(),
    TextInput::make($customer->phone)->tel()->nullable(),
]),
```

You may call it on a grid, a group, a section, a fieldset or tabs. On a narrow screen, the labels move back above. To move one label only, call it [on the field](fields.md#placing-the-label-beside-the-input).

## Choosing the width of the form

By default, a form is up to 48rem wide. It takes the whole page in two cases: when its sections sit side by side, and when a section has its heading beside its fields. A section that holds only repeaters, builders or editors takes the whole page too.

If your form only has a few short fields, you may make it narrower using `maxWidth`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Schema\Width;

return Form::make([
    TextInput::make($customer->name)->required(),
    TextInput::make($customer->email)->email()->required(),
])->maxWidth(Width::FourXl);
```

To always fill the page, pass `Width::Full`.

## Listing the sections of a long form

If a form has many [sections](sections.md), you may show links to them above the form using `tableOfContents`:

```php title="app/Admin/ProductResource.php" preview="Links to Details and Inventory above the two sections of a product form."
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\TextInput;

return Form::make([
    Section::make('Details')->schema([
        TextInput::make($product->name)->required(),
    ]),
    Section::make('Inventory')->schema([
        TextInput::make($product->sku)->label('SKU')->required(),
    ]),
])->tableOfContents();
```

The links stay at the top as someone scrolls, and the current section is highlighted. If the sections sit side by side in a `Flex`, the links are hidden.

## Showing or hiding a layout

You may hide a layout on a page using `hiddenOn`, and show it only to some users using `visibleFor`. In this example, the cost and the sale price aren't on the create page. On the edit page, only users who may see the cost see them:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\Group;
use Halogen\Form\TextInput;
use Halogen\Schema\Operation;

TextInput::make($product->name)->required(),
Group::make()
    ->hiddenOn(Operation::Create)
    ->visibleFor('viewCost')
    ->schema([
        TextInput::make($product->cost)->nullable()->prefix('$'),
        TextInput::make($product->sale_price)->nullable()->prefix('$'),
    ]),
```

Hidden fields are neither validated nor saved, even if a request sends a value for them. If a column needs a value, keep its field on the create page.

To show a layout depending on the values in the form, give it a [condition](conditional-fields.md#showing-several-fields-together) using `visibleWhen` or `hiddenWhen`.

An [infolist](../infolists/entries.md) takes the same conditions, and there they read the record. You may also decide in your own code, using `visibleUsing`. A form can't use this method. If it does, the panel doesn't start.

## Showing a callout

You may need to tell your team something before they save. A callout shows a note between the fields, and its `status` sets the color and the icon:

```php title="app/Admin/OrderResource.php" preview="An amber callout headed Check the shipping address, with a line about confirming the ZIP code."
use Halogen\Form\Callout;
use Halogen\Schema\Status;

Callout::make('Check the shipping address')
    ->description('Confirm the ZIP code before buying a label.')
    ->status(Status::Warning),
```

The `description` is optional. Without a status, a callout is gray and has no icon. Screen readers announce the status too.

To show a callout only when it matters, give it a [condition](conditional-fields.md#comparing-numbers-and-dates).

You may also place a callout, or any other content on this page, between the entries of an infolist, but without form actions.

### Changing the icon and color

If no status fits, you may choose an icon and a color of your own using `icon` and `color`:

```php title="app/Admin/OrderResource.php" preview="A green Gift order callout with a gift icon."
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

Callout::make('Gift order')->icon(Icon::Gift)->color(Color::Success),
```

If you also set a status, your icon and color replace the ones it gives.

### Adding an action to a callout

A callout may hold the [form actions](form-actions.md) that help with its message. Place them below the text using `footerActions`. This one copies the number from the field below:

```php title="app/Admin/OrderResource.php" preview="A Gift order callout with a Copy number button below its heading, above the Number input."
use Halogen\Action\ClientAction;
use Halogen\Form\TextInput;

Callout::make('Gift order')->footerActions([
    ClientAction::copy('Copy number', $order->number),
]),
TextInput::make($order->number)->required(),
```

To place them at the end of the heading's row instead, use `controlActions`:

```php title="app/Admin/OrderResource.php" preview="A Gift order callout with a Copy number button at the end of its heading row, above the Number input."
Callout::make('Gift order')->controlActions([
    ClientAction::copy('Copy number', $order->number),
]),
TextInput::make($order->number)->required(),
```

## Explaining an empty list

If a list starts empty, you may say what belongs in it using an `EmptyState`. In this example, a condition hides it once the customer has an address:

```php title="app/Admin/CustomerResource.php" preview="An empty Addresses repeater above a No address yet panel with a map pin."
use App\Admin\Items\Address;
use Halogen\Form\EmptyState;
use Halogen\Form\Repeater;
use Halogen\Schema\Icon;

use function Halogen\Form\field;

Repeater::make($customer->addresses, Address::class, Address::fields(...)),
EmptyState::make('No address yet')
    ->description('Add the address the customer ships to.')
    ->icon(Icon::MapPin)
    ->visibleWhen(field($customer->addresses)->blank()),
```

The `description` and `icon` are optional.

## Adding text

For a short note between two fields, use `Text::make`. It's muted unless you set a `color`:

```php title="app/Admin/OrderResource.php" preview="A line of blue text saying where refunds go."
use Halogen\Form\Text;
use Halogen\Schema\Color;

Text::make('Refunds go back to the card the customer paid with.')->color(Color::Info),
```

For several points, use `UnorderedList::make`:

```php title="app/Admin/OrderResource.php" preview="A bulleted list of two packing steps."
use Halogen\Form\UnorderedList;

UnorderedList::make([
    'Check every item against the packing slip.',
    'Seal the parcel and print the label.',
]),
```

If the note is about one field, prefer its [helper text](fields.md#helping-your-team-fill-in-a-field).

## Adding an icon or an image

You may place an icon using `Halogen\Form\Icon`. If it means something, say what with a `label`. The label appears when someone points at the icon, and screen readers read it:

```php title="app/Admin/OrderResource.php" preview="An amber lock icon."
use Halogen\Form\Icon as IconNote;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

IconNote::make(Icon::Lock)
    ->label('Only an admin deletes an order')
    ->color(Color::Warning),
```

Without a label, screen readers skip the icon.

This class and the enum of the icons are both named `Icon`. The example imports the first one with `use Halogen\Form\Icon as IconNote`.

For an image, pass its URL and a text that describes it to `Image::make`. If the image only decorates the page, use `Image::decorative` instead:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\Image;

Image::make('/images/size-chart.png', 'The sizes in centimeters')->width(480),
Image::decorative('/images/divider.svg')->width(480)->height(24),
```

By default, an image fills its column. The `width` and `height` methods set its size in pixels. If you only set the width, the height follows. If you only set the height, the image still fills its column and may look stretched, so set both.

## Available methods

These methods arrange fields. The form, a grid, a group and a fused group have most of them:

| Option | Method | Does |
|---|---|---|
| Fields | `Form::make`, `schema` | Add fields to the form or to a layout. |
| Grid | `Grid::make` | Place fields in columns. |
| Row | `Flex::make`, `from` | Place children side by side, from a width. |
| Group | `Group::make` | Keep fields together without a border. |
| Joined inputs | `FusedGroup::make` | Join inputs under one label. |
| Columns | `columns` | Set the number of columns, or one for each width. |
| Fixed width | `withoutGrow` | Keep a section or group narrow in a row. |
| Labels | `inlineLabel` | Place labels beside the inputs. |
| Form width | `maxWidth` | Set the width of the form. |
| Links | `tableOfContents` | List the sections above the form. |
| Position | `columnSpan`, `columnSpanFull`, `columnStart`, `columnOrder` | Place a layout in the grid around it. |
| Pages | `hiddenOn` | Hide a layout on a page. |
| Condition | `visibleWhen`, `hiddenWhen` | Show or hide a layout from the form's values, or an infolist's record. |
| Access | `visibleFor` | Show a layout to those with an ability. |
| Record | `visibleUsing` | Decide from the record, in an infolist. |

These add something to read between the fields:

| Option | Method | Does |
|---|---|---|
| Callout | `Callout::make`, `description` | Show a note. |
| Callout's look | `status`, `icon`, `color` | Set its color and icon. |
| Callout's actions | `footerActions`, `controlActions` | Add actions below or beside the heading. |
| Empty list | `EmptyState::make`, `description`, `icon` | Explain what is missing. |
| Text | `Text::make`, `color` | Show a line of text. |
| List | `UnorderedList::make` | Show several points. |
| Icon | `Icon::make`, `label`, `color` | Show an icon and what it means. |
| Image | `Image::make`, `decorative` | Show an image. |
| Image size | `width`, `height` | Set its size in pixels. |
