# Coming From Filament

Run Halogen beside your Filament panel, and move one resource at a time.

## Introduction

If you have built panels with [Filament](https://filamentphp.com), you already know most of Halogen. Both have panels, resources, forms, tables, infolists, actions and widgets, and they use many of the same names. Both run in your Laravel application, on the same models, policies and users.

They differ in where a page is drawn. Filament draws it on the server, with Livewire and Blade. Halogen sends a description of the page as JSON, and draws it in the browser. It is a separate project, so a Filament plugin or a Blade component doesn't run in it.

Both panels can run in one application, so you may move one resource at a time while your team keeps working. This page follows the steps that moved the 15 resources of [Filament's demo application](https://github.com/filamentphp/demo). Keep the [Filament Map](../reference/filament-map.md) open beside it to look up a name.

## Deciding whether to move

Halogen doesn't convert a Filament panel. You keep your models and policies, and write your resources again. If your Filament panel serves your team well, that is a good reason to stay.

If you're considering it, move one resource first and choose one that your team uses every day. Check these before you decide:

- **Plugins.** List the Filament plugins you use, and look for each feature in these docs and in the [plugin directory](https://halogenhq.dev/plugins). The plugins for tags, media and settings use the same Spatie packages in both, so they read the same tables.
- **Your own views.** Each Blade component has to be written again, as a [component](../customization/custom-components.md) in JavaScript or TypeScript.
- **Languages.** The panel comes in English and Vietnamese. You may add [another language](../panels/languages.md) yourself.
- **Excel files.** Filament 5 uses OpenSpout 4, and Halogen needs [OpenSpout 5](../resources/exporting.md#choosing-the-format) for an `.xlsx` file. Your application can only have one of them. While both panels run, export and import CSV in Halogen.

## Adding Halogen beside Filament

Halogen needs Laravel 13.47 or later. Update your packages first, because `composer require` leaves an older `laravel/framework` where it is and stops:

```sh
composer update
composer require halogen/halogen
```

Then install the panel. Filament often has `/admin`, so give your Halogen panel another name:

```sh tab="React" tab-group="renderer"
php artisan halogen:install office --renderer=react
```

```sh tab="Svelte" tab-group="renderer"
php artisan halogen:install office --renderer=svelte
```

```sh tab="Vue" tab-group="renderer"
php artisan halogen:install office --renderer=vue
```

Your team opens Filament where it was and Halogen at `/office`. This is what the two panels share:

- **Logging in.** Both use your `web` guard and one session, unless you change it. A user logs in once and may open both, if each panel's rule lets them in. Logging out of one logs out of the other.
- **Middleware.** Each panel has a stack of its own. If you added a middleware to your Filament panel, add it to Halogen's `middleware` too.
- **Records.** Both read and write the same tables. Filament fills your model from the form, so it needs `$fillable` or `$guarded` on the model. Halogen doesn't.
- **Notifications.** Both keep their messages in Laravel's `notifications` table, and each bell shows only its own. On PostgreSQL, Filament needs the `data` column to be `json`, and Halogen works with that.
- **Starting.** If a mistake in one panel stops the application from starting, the other panel doesn't open either. Run your tests before you deploy, as [Checking the move](#checking-the-move) shows.

## Writing the policies first

In Filament, a model without a policy is open to everyone who can use the panel, unless you turn on strict authorization. In Halogen, a resource always needs a [policy](../users/policies.md), and a method that the policy doesn't have refuses.

Both panels ask the same policy. If your models have none, the commands in the next step write one for each of them.

:::warning
The policy that the generator writes refuses everyone by default. Filament obeys it at once, so the resource disappears from your old panel too. Write the rules in `app/Policies` before you deploy.
:::

A policy that you wrote for Filament may need more methods. For example, dragging the rows of a list asks for `reorder`. The panel's test names each method that is missing.

## Sharing the enums

Filament reads a label from `getLabel`, a color from `getColor` and an icon from `getIcon`. Halogen has interfaces of its own for the same three. One [enum](../resources/enums.md) may implement both, and the colors have the same names:

```php {title="app/Enums/OrderStatus.php"}
use BackedEnum;
use Filament\Support\Contracts\HasColor;
use Filament\Support\Contracts\HasIcon;
use Filament\Support\Icons\Heroicon;
use Halogen\HasColor as HalogenColor;
use Halogen\HasIcon as HalogenIcon;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum OrderStatus: string implements HasColor, HasIcon, HalogenColor, HalogenIcon
{
    case Processing = 'processing';
    case Shipped = 'shipped';

    public function getColor(): string
    {
        return $this === self::Shipped ? 'success' : 'warning';
    }

    public function getIcon(): BackedEnum
    {
        return $this === self::Shipped ? Heroicon::Truck : Heroicon::ArrowPath;
    }

    public function color(): Color
    {
        return Color::from($this->getColor());
    }

    public function icon(): Icon
    {
        return $this === self::Shipped ? Icon::Truck : Icon::RefreshCw;
    }
}
```

Filament draws Heroicons and Halogen draws [Lucide](https://lucide.dev/icons), so the icon needs a name from each. If you return a color as an array of shades, use a `CustomColor` in Halogen.

## Generating the resources

The generator reads your model and its table, and writes a form, a table, relation managers and tests:

```sh
php artisan make:halogen-resource Order --panel=office
```

These options match what your Filament resource has:

| Your Filament resource | Option |
|---|---|
| Has a `ManageRecords` page | `--simple` |
| Has a `ViewRecord` page | `--view` |
| Sets `$recordTitleAttribute` to something other than `name` or `title` | `--record-title-attribute` |

To generate a resource for every model in `app/Models`, pass `--all`. A model in a subfolder needs a command of its own, with the folder in its name, such as `make:halogen-resource Shop/Order`.

Some models have no resource in Filament, because you only edit them inside another one. The items of an order are an example. In Halogen, each related model in a select, a repeater or a relation manager has a resource, because its policy and its query decide who sees those records. The generator names the ones that are missing. To keep such a resource out of the menu, return `false` from its `hasNavigation` method.

### Keeping the addresses

Halogen takes the address of a resource from its model, as `/office/orders`. A `#[Slug]` may change it, but it can't hold a slash. If your Filament resource was at `/admin/shop/orders`, use `#[Slug('shop-orders')]`, or put the resources of the shop in a [cluster](../panels/navigation.md#clusters).

### Finding where each part goes

A Filament resource often has a folder of classes. In Halogen, most of them are methods of the resource, and they aren't static:

| In Filament | In Halogen |
|---|---|
| `Schemas/OrderForm`, `Schemas/OrderInfolist` | `form`, `infolist` |
| `Tables/OrdersTable` | `table` |
| `getHeaderActions` on a page | `indexHeaderActions`, `editHeaderActions`, `viewHeaderActions` |
| `getTabs` on the list page | `tabs` on the table |
| `getHeaderWidgets` on a page | `headerWidgets` |
| `mutateFormDataBeforeCreate`, `afterCreate` and the other hooks of a page | [Methods](../resources/lifecycle-hooks.md) with similar names, on the resource |
| `HasWizard`, `getSteps` | A [`Wizard`](../forms/layout.md) in the form |
| `RelationManagers/PaymentsRelationManager` | A class that extends `RelationManager`, listed in `relationManagers` |
| `ManageRelatedRecords` | The same class, listed in `recordSubNavigation` with `SubNavigationPage::relation` |
| `Action::make('ship')` | A class of its own, as [Moving the actions](#moving-the-actions) shows |

If two of your resources share a table or a list of fields, keep it in a static method that receives the columns, and call it from both.

## Moving a form and a table

This is a customer list in Filament:

```php {title="app/Filament/Resources/Customers/CustomerResource.php"}
class CustomerResource extends Resource
{
    protected static ?string $model = Customer::class;

    protected static ?string $recordTitleAttribute = 'name';

    public static function form(Schema $schema): Schema
    {
        return $schema->components([
            TextInput::make('name')->required()->maxLength(255),
            TextInput::make('email')->email()->required()->unique(),
            TextInput::make('country')->required()->maxLength(100),
        ]);
    }

    public static function table(Table $table): Table
    {
        return $table->columns([
            TextColumn::make('name')
                ->description(fn (Customer $record): string => $record->email)
                ->searchable()
                ->sortable(),
            TextColumn::make('orders_count')
                ->counts('orders')
                ->label('Orders')
                ->sortable(),
        ]);
    }
}
```

And this is the same list in Halogen:

```php title="app/Office/CustomerResource.php"
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->country)->required()->maxLength(100),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->description($customer->email)->sortable()->searchable(),
            TextColumn::count($customer->orders)->label('Orders')->sortable(),
        ]);
    }
}
```

Filament finds a column by its name, as in `'email'`. In Halogen you pass the model's column, as in `$customer->email`. If you misspell it, PHPStan reports it. So do the resource's pages in local development, and the [test of your panel](how-it-works.md#when-the-application-starts).

Copy your fields from the Filament class into the generated one and change each `make`. The classes have the same short names, so check that every import starts with `Halogen`.

### Replacing the closures

In Filament, most methods accept a closure. In Halogen, the end of a method's name tells you what it takes:

| You want to hide a field | Use |
|---|---|
| On one page, such as Edit | `hiddenOn(Operation::Edit)` |
| Depending on another field | `visibleWhen`, with an [expression](../forms/conditional-fields.md) |
| Depending on the user | `visibleFor`, with an ability |

An expression runs in the browser as well as on the server, so the field appears at once, without a request. [Method Names](../reference/method-names.md) explains the other endings.

If you used `live` with `$get` and `$set` to calculate a value, use `afterStateUpdated`. For a select whose options depend on another field, use [`optionsUsing`](../forms/select.md#options-that-depend-on-another-field).

:::warning
Only an ability protects a value. A field hidden in any other way is hidden from view, and its value is still sent to the browser.
:::

### Dropping the arguments

A method such as `required` takes no argument, and neither does `Grid::make`. PHP ignores an argument that you leave in, so a field with `required(false)` is still required, and the fields in `Flex::make([...])` don't show. PHPStan reports each of these calls, so run it before you look at the page:

```sh
vendor/bin/phpstan analyse app/Office
```

To give a grid its columns and its fields, use `Grid::make()->columns(2)->schema([...])`.

A pattern changes too. Write the one you pass to `regex` without the slashes around it, as in `regex('^[A-Z]{3}$')`.

### Saving a value that the user can't change

In Filament, `disabled()` with `dehydrated()` shows a field that nobody may edit and still saves its value. In Halogen, a [read-only field](../forms/fields.md#preventing-changes) is never saved, because the browser may not be trusted with it. Show the field with `readOnly`, and set the value on the server in a [hook](../resources/lifecycle-hooks.md):

```php {title="app/Office/OrderResource.php"}
public function form(Columns $order): Form
{
    return Form::make([
        TextInput::make($order->number)->readOnly()->hiddenOn(Operation::Create),
        Select::relationship($order->customer->name)->searchable()->required(),
    ]);
}

public function mutateBeforeCreate(array $attributes): array
{
    return [...$attributes, 'number' => 'OR-'.random_int(100000, 999999)];
}
```

If you leave the hook out, the column stays empty, and the database refuses a record when the column needs a value.

### Checking what a field stores

Most fields store the same value in both panels. Uploads, tags, checkbox lists, repeaters and the blocks of a builder all moved without a change to the data.

Rich text keeps its content, but a save in Halogen may write the HTML differently. A character such as `&#039;` becomes a plain apostrophe, and an empty text is saved as `null` where Filament saves `<p></p>`. If the column doesn't allow `null`, make the field required.

Take care with `KeyValue`. It stores an object in both panels, but with `reorderable`, Halogen [stores a list](../forms/key-value.md#pairs-in-order), which Filament can't read. Leave `reorderable` out while both panels run, and convert the column before you add it.

### Editing related records in the form

A `Group` that saves to a related record needs a `HasOne`, and a `Repeater` needs a `HasMany`. For a `MorphMany`, use a [relation manager](../resources/managing-relationships.md). For a `MorphOne`, such as the address of an order, use an [action with a form](../actions/modals.md#collecting-input).

## Moving the actions

An action in Filament is a chain of calls in the table or on the page:

```php {title="app/Filament/Resources/Orders/Tables/OrdersTable.php"}
Action::make('ship')
    ->label('Mark as shipped')
    ->icon(Heroicon::Truck)
    ->requiresConfirmation()
    ->visible(fn (Order $record): bool => $record->status === OrderStatus::Processing)
    ->action(function (Order $record): void {
        $record->update(['status' => OrderStatus::Shipped]);

        Notification::make()->title('Order shipped')->success()->send();
    })
```

In Halogen, it is a class. `definition` holds what the button looks like, and `handle` what it does. `ability` names the method of the policy that decides who may run it:

```php {title="app/Office/Actions/MarkAsShipped.php"}
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
final class MarkAsShipped extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Truck)
            ->requiresConfirmation()
            ->visibleUsing(fn (Order $order): bool => $order->status === OrderStatus::Processing);
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Shipped])->save();

        return ActionResult::success('Order shipped');
    }
}
```

You may write the class with `php artisan make:halogen-action`. Then place it with its name, as in `MarkAsShipped::class`, wherever the button belongs: in a row, in a header or on several pages at once. The built-in actions, such as `EditAction::make()`, stay as they are.

- **A form in the modal.** What `$data['reason']` holds in Filament is a property of a small [input class](../actions/modals.md#collecting-input) in Halogen.
- **A bulk action.** Extend [`BulkAction`](../actions/bulk-actions.md) to run on each selected record, or `BulkCollectionAction` to receive them together.
- **A link.** For an action with a `url`, use [`UrlAction`](../actions/index.md#url-actions).
- **The create button.** Halogen shows it when the policy allows `create`, so leave `CreateAction` out of the list's header.
- **Refreshing the page.** Halogen draws the buttons and the entries of a page again after an action, so leave `refreshFormData` out. An open form keeps its values until the user saves, and the save [keeps what the action wrote](../resources/editing-records.md#stale-saves).

## Checking the move

Before your team uses a resource in the new panel, let these check it:

1. Run `php artisan halogen:doctor`. It lists what a resource declares and the panel can't draw, the methods that a policy lacks and the keys without an index.
2. Run the generated tests. They open every page of a resource, save a record, delete it and create it again. If they skip a resource, write its policy and remove the `markTestSkipped` line. The test kit needs one more package:

   ```sh
   composer require --dev opis/json-schema
   ```

3. Open the same record in both panels and save it in each. Look for a field that one of them empties.
4. Sign in as each role and open an address that the menu doesn't show. A record that the policy refuses answers `403`, and one that your query leaves out answers `404`.

When you deploy, publish the panel's frontend with `php artisan vendor:publish --tag=halogen-assets --force`. Then run `php artisan optimize`, which caches the panels of Halogen and of Filament together.

## Removing Filament

Once your team has every resource in Halogen, take the old panel out:

1. Send the old addresses to the new ones in `routes/web.php`, as in `Route::redirect('/admin/orders/{record}/edit', '/office/orders/{record}/edit')`.
2. Remove Filament's interfaces and methods from your enums, and `canAccessPanel` from your user.
3. Delete `app/Filament` and its panel provider, and remove the package with Composer.
4. If you want Excel files, [install OpenSpout 5](../resources/exporting.md#choosing-the-format).
