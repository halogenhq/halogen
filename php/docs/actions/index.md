# Actions

Write an action, choose where its button goes, customize how it looks and decide who may run it.

## Introduction

An action is a button that does one job, such as cancelling an order. You define how the action looks, who may run it and what it does.

For example, this action cancels an order after your team confirms:

```php title="app/Admin/Actions/CancelOrder.php" preview="A Cancel order confirmation for order 10265, a line on what cancelling does, and a red Cancel order button beside Cancel."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
final class CancelOrder extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleX)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription('The customer gets no parcel, and the order leaves the open tabs.')
            ->visibleUsing(fn (Order $order): bool => $order->status->isOpen());
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success("Order #{$order->number} cancelled.");
    }
}
```

It has three parts:

- `definition` describes the button and its modal.
- `ability` names the method of your [policy](../users/authorization.md) that says who may cancel this order.
- `handle` changes the record and returns the message to show.

You may put the same action in a row and in a page's header. The same checks run in both places.

Halogen also comes with actions for [editing, deleting, copying and more](built-in-actions.md).

## Writing an action

You may [generate the action](../reference/commands.md) and its test:

```shell
php artisan make:halogen-action CancelOrder --model=Order --test
```

The file goes in `app/Admin/Actions`. In a panel with another ID, name it with `--panel`.

Add `--input` if the action has [fields to fill in](modals.md), or `--bulk` if it runs on [selected records](bulk-actions.md). For an action on a page, use `--page` instead of `--model=Order`.

The first parameter of `handle` is the record, with the type of your model. If the action has fields, their values come second. Leave out a parameter that you don't use. The method returns an `ActionResult`, or nothing if there is no message to show.

The action runs on the model of the resource that you add it to. The `@extends` line tells PHPStan and your editor which model that is. When the panel starts, it reports a `handle` that can't take what it gets.

### Adding the action to a resource

To show the action on every row, pass it to `recordActions` on your resource's table. Use the class name for an action of your own and `ActionGroup::make` for a menu:

```php title="app/Admin/OrderResource.php" preview="An order row with a truck button and an open menu offering Cancel order, Edit and Delete."
use App\Admin\Actions\CancelOrder;
use App\Admin\Actions\MarkAsShipped;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

return Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->shipping_country),
])->recordActions([
    MarkAsShipped::class,
    ActionGroup::make([
        CancelOrder::class, // [!code ++]
        EditAction::make(),
        DeleteAction::make(),
    ]),
]);
```

By default, a row has a menu with **Edit** and **Delete**. Your list replaces that menu, so add both again if you want to keep them.

## Choosing what an action runs on

Most actions run on one record. If yours doesn't, extend another class:

| Runs on | In code | Button goes in |
|---|---|---|
| One record | `Action` | A row or the header of a record's page |
| Each selected record | `BulkAction` | The [selection bar](bulk-actions.md) |
| All selected records at once | `BulkCollectionAction` | The [selection bar](bulk-actions.md) |
| The resource as a whole | `ResourceAction` | A list's header or toolbar |
| A page or dashboard | `PageAction` | The page's header |
| The signed-in user | `PageAction` | The user menu |
| Values in an unsaved form | `FormAction` | [A form](../forms/form-actions.md) |

A form action runs on the server and changes the values on the page. If you only need to copy a value or fill one field from another, use `ClientAction`, which runs in the browser. In both cases, your team still has to save the form. See [Form actions](../forms/form-actions.md) for examples.

### Running an action without a record

Some actions aren't about a single record. For example, an admin may cancel every order that waited too long for payment. Use a resource action for this:

```php title="app/Policies/OrderPolicy.php"
use App\Models\User;
use Illuminate\Auth\Access\Response;

public function cancelStale(User $user): Response
{
    return $user->isAdmin()
        ? Response::allow()
        : Response::deny('Only an admin cancels orders in bulk.');
}
```

```php title="app/Admin/Actions/CancelStaleOrders.php" preview="A Cancel stale orders confirmation over the orders list, saying that pending orders placed more than 30 days ago are cancelled."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;

/** @extends ResourceAction<Order> */
final class CancelStaleOrders extends ResourceAction
{
    public function ability(): string
    {
        return 'cancelStale';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Clock)
            ->requiresConfirmation()
            ->modalDescription('Pending orders placed more than 30 days ago are cancelled.');
    }

    public function handle(): ActionResult
    {
        $count = Order::query()
            ->where('status', OrderStatus::Pending)
            ->where('placed_at', '<', now()->subDays(30))
            ->update(['status' => OrderStatus::Cancelled]);

        return ActionResult::success("Cancelled {$count} stale orders.");
    }
}
```

Put it in the list's header or toolbar.

Halogen checks access once, before the action runs. If a user may only change some of the orders, narrow the query or check each order yourself.

### Adding an action to a page

You may add actions to the header of a [dashboard or page](../panels/custom-pages.md). Extend `PageAction`, name the model whose policy to ask with `abilityModel` and return the class from `headerActions`:

```php title="app/Policies/ProductPolicy.php"
public function archiveSoldOut(User $user): Response
{
    return $this->keepsCatalog($user);
}
```

```php title="app/Admin/Actions/ArchiveSoldOut.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;
use Halogen\Schema\Icon;

/** @extends PageAction<NoInput> */
final class ArchiveSoldOut extends PageAction
{
    public function ability(): string
    {
        return 'archiveSoldOut';
    }

    public function abilityModel(): string
    {
        return Product::class;
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Archive sold-out products')
            ->icon(Icon::Archive)
            ->requiresConfirmation();
    }

    public function handle(): ActionResult
    {
        $count = Product::query()
            ->where('status', ProductStatus::Active)
            ->where('stock', 0)
            ->update(['status' => ProductStatus::Archived]);

        return ActionResult::success("Archived {$count} products.");
    }
}
```

```php title="app/Admin/Stock.php"
use App\Admin\Actions\ArchiveSoldOut;

public function headerActions(): array
{
    return [ArchiveSoldOut::class];
}
```

The user needs access to both the page and the action.

### Adding an action to the user menu

An action in the [user menu](../panels/navigation.md) runs for the person who is signed in. For example, you may let your team change their own name:

```php title="app/Admin/Actions/ChangeMyName.php"
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\PageAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Auth;

/** @extends PageAction<ChangeMyNameInput> */
final class ChangeMyName extends PageAction
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::UserPen)->schema(ChangeMyNameInput::class, fn (Columns $input): array => [
            TextInput::make($input->name)->required()->maxLength(255),
        ]);
    }

    public function handle(ChangeMyNameInput $input): ActionResult
    {
        Auth::user()?->forceFill(['name' => $input->name])->save();

        return ActionResult::success('Your name is changed.');
    }
}
```

```php title="app/Admin/Actions/ChangeMyNameInput.php"
use Halogen\Action\Input;

final readonly class ChangeMyNameInput implements Input
{
    public function __construct(public string $name) {}
}
```

Then add it to the panel's `userMenuItems`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Actions\ChangeMyName;
use Halogen\Navigation\MenuItem;

->userMenuItems([MenuItem::action(ChangeMyName::class)]);
```

## Placing actions

Each place on a resource has its own method. Calling one replaces the default list:

| Place | In code | By default |
|---|---|---|
| Each row | `recordActions` | A menu with **Edit** and **Delete** |
| Toolbar and selection bar | `toolbarActions` | **Delete** for the selection |
| Above the list | `indexHeaderActions` | **Import** and **Export**, if you set them up and the toolbar doesn't have them. They follow the actions you list |
| Create page | `createHeaderActions` | Nothing |
| Edit page | `editHeaderActions` | **View** and **Delete**. **View** stays out if the record's [tabs](../resources/record-pages.md) lead there |
| View page | `viewHeaderActions` | **Edit**, unless the record's tabs lead there |
| Dashboard or page | `headerActions` | Nothing |

The first two are methods of the table, and the others are methods of the resource or the page. Each takes a list of class names. To change an action in one place, pass `CancelOrder::using(...)` instead of its name. The panel checks at startup that each action fits its place.

You may list an action once in each place, counting the groups inside it. A [relation manager](../resources/managing-relationships.md) has lists of its own.

### Adding actions to a header

Four pages of a resource have a header. The list and the create page have no record, so their headers take resource actions and [links without a record](#list-header-links). The edit and view pages take actions that run on the open record:

```php title="app/Admin/OrderResource.php" preview="The page of order 10265 with a Mark as shipped button and a three-dot button in its header."
use App\Admin\Actions\CancelStaleOrders;
use App\Admin\Actions\MarkAsShipped;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;

public function indexHeaderActions(): array
{
    return [CancelStaleOrders::class];
}

public function createHeaderActions(): array
{
    return [UrlAction::make('Shipping rates')->icon(Icon::Truck)->url('https://carrier.example/rates')];
}

public function editHeaderActions(Columns $order): array
{
    return [MarkAsShipped::class, DeleteAction::make()];
}

public function viewHeaderActions(Columns $order): array
{
    return [MarkAsShipped::class, EditAction::make()];
}
```

In a header, **Delete** is always in the menu behind the three dots.

### Grouping actions in a menu

If a row has many buttons, you may put the less common ones in a menu using an `ActionGroup`. A group inside another becomes a section with its own label:

```php title="app/Admin/OrderResource.php" preview="An order row with a truck button and an open menu holding a Customer section with Open customer, then Edit and Delete."
use App\Models\Order;
use Halogen\Action\ActionGroup;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

return Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->shipping_country),
])->recordActions([
    MarkAsShipped::class,
    ActionGroup::make([
        ActionGroup::make([
            UrlAction::make('Open customer')
                ->icon(Icon::User)
                ->urlUsing(fn (Order $order): ?string => $order->customer === null ? null : CustomerResource::editUrl($order->customer)),
        ])->label('Customer'),
        EditAction::make(),
        DeleteAction::make(),
    ]),
]);
```

The same `ActionGroup` works in a row, a toolbar and a page header.

By default, a menu opens from a button with three dots. You may give the group a `label`, an `icon` and a style such as `button`:

```php title="app/Admin/OrderResource.php" preview="An order row with a Documents button and its open menu holding Packing slip and Resend confirmation."
use App\Admin\Actions\DownloadPackingSlip;

return Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->shipping_country),
])->recordActions([
    ActionGroup::make([DownloadPackingSlip::class, ResendConfirmation::class])
        ->label('Documents')
        ->icon(Icon::Files)
        ->button(),
]);
```

The menu opens below the button, aligned with its trailing edge. You may open it somewhere else using `dropdownPlacement`. If the menu is long, set its height in pixels using `maxHeight` to make it scroll:

```php title="app/Admin/OrderResource.php"
use Halogen\Schema\DropdownPlacement;

return Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->shipping_country),
])->recordActions([
    ActionGroup::make([DownloadPackingSlip::class, ResendConfirmation::class])
        ->dropdownPlacement(DropdownPlacement::BottomStart)
        ->maxHeight(240),
]);
```

The same methods work on a page. This page has a **Catalog** menu with a **Stock** section:

```php title="app/Admin/Stock.php"
use App\Admin\Actions\ArchiveSoldOut;
use App\Admin\Actions\ReorderLowStock;

public function headerActions(): array
{
    return [
        ActionGroup::make([
            ArchiveSoldOut::class,
            ActionGroup::make([ReorderLowStock::class])->label('Stock'),
        ])
            ->label('Catalog')
            ->icon(Icon::Store)
            ->button()
            ->outlined()
            ->dropdownPlacement(DropdownPlacement::BottomStart),
    ];
}
```

### Joining buttons together

If two buttons belong together, you may join them using `buttonGroup`. A group inside it becomes a menu at the end:

```php title="app/Admin/OrderResource.php" preview="A Ship button joined to a three-dot button, whose open menu holds Packing slip and Resend confirmation."
use Halogen\Action\Definition;

return Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->shipping_country),
])->recordActions([
    ActionGroup::make([
        MarkAsShipped::using(fn (Definition $action) => $action->label('Ship')),
        ActionGroup::make([DownloadPackingSlip::class, ResendConfirmation::class]),
    ])->buttonGroup(),
]);
```

### Showing different actions in each panel

If two panels show the same resource, they may need different actions. For example, the warehouse edits orders but shouldn't delete them. Extend the resource for the warehouse panel, and register the new class there instead:

```php title="app/Warehouse/OrderResource.php"
use App\Admin\Actions\MarkAsShipped;
use App\Admin\OrderResource as AdminOrderResource;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;

final class OrderResource extends AdminOrderResource
{
    public function table(Columns $order): Table
    {
        return parent::table($order)->recordActions([MarkAsShipped::class, EditAction::make()]);
    }

    public function editHeaderActions(Columns $order): array
    {
        return [ViewAction::make()];
    }
}
```

:::warning
Leaving out a button doesn't protect the record. Your [policy](../users/authorization.md) decides who may edit or delete it.
:::

## Customizing the button

By default, an action's label comes from its name, so `CancelOrder` becomes "Cancel order". You may change the text using `label`, the icon using `icon` and the color using `color`:

```php title="app/Admin/OrderResource.php" preview="Order 10265 with a solid green Ship button that has a parcel icon."
use App\Admin\Actions\MarkAsShipped;
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

MarkAsShipped::using(fn (Definition $action) => $action
    ->label('Ship')
    ->icon(Icon::PackageCheck)
    ->color(Color::Success)),
```

If you call these methods in the action's definition, they apply everywhere. Call them in `using` on the listed class to change one place.

A page's header fills one button with color, so your team sees the main action first. It's the first action that has a color and isn't outlined, and it takes the panel's primary color. The others there stay neutral, except that `danger` stays red. This action is last on every page of a record. On the create and edit pages it has an outline, since **Save** is the filled button there. In a row, a toolbar or a modal, each button has the color you chose.

### Naming what it did

When someone runs this action, the [activity log](../resources/activity-log.md) says "Ran Cancel order". You may give it better words, such as "Cancelled the order", using `pastLabel` in the definition.

### Choosing a style

An action may look like a `button`, a `link`, an `iconButton` or a `badge`. An icon button shows its label when someone points at it. You may show something more helpful using `tooltip`:

```php title="app/Admin/OrderResource.php" preview="Order 10265 with a Ship button, a Resend link, a download icon and an Open customer badge."
use App\Admin\Actions\DownloadPackingSlip;
use App\Models\Order;
use Halogen\Action\UrlAction;

MarkAsShipped::using(fn (Definition $action) => $action->label('Ship')->button()),
ResendConfirmation::using(fn (Definition $action) => $action->label('Resend')->link()),
DownloadPackingSlip::using(fn (Definition $action) => $action
    ->iconButton()
    ->tooltip('Download the packing slip as CSV')),
UrlAction::make('Open customer')
    ->icon(Icon::User)
    ->urlUsing(fn (Order $order): ?string => $order->customer === null ? null : CustomerResource::editUrl($order->customer))
    ->badge(),
```

If the header has no room for all of its actions, the rest go into a menu. On a phone, a list keeps its main action beside the title. A record's actions move to a bar at the bottom of the screen, with the main one as a button and the rest in a menu. On the edit page, that menu is beside **Save**.

### Changing the size and icon position

By default, a button is medium in a header or toolbar, and small in a row or the selection bar. You may change this using `size`, and draw a border using `outlined`. To move the icon after the label, use `iconPosition`:

```php title="app/Admin/OrderResource.php" preview="Order 10265 with a very small outlined Mark as shipped button whose truck comes after the label."
use Halogen\Schema\ActionSize;
use Halogen\Schema\IconPosition;

MarkAsShipped::using(fn (Definition $action) => $action
    ->button()
    ->outlined()
    ->size(ActionSize::Xs)
    ->iconPosition(IconPosition::After)),
```

### Hiding the label on a narrow list

On a narrow list, an action with an icon hides its label to save room. By default, this happens below the width `4xl`. You may choose another width using `labeledFrom`:

```php title="app/Admin/OrderResource.php" preview="A Mark as shipped button with its label in an order row."
use Halogen\Schema\ContainerSize;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

return Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->shipping_country),
])->recordActions([
    MarkAsShipped::using(fn (Definition $action) => $action->button()->labeledFrom(ContainerSize::Md)),
]);
```

An action without an icon keeps its label. But if the table would scroll sideways, rows show icons alone, and an action without one moves into the row's menu.

### Adding a badge

You may show a short note or a number inside the button using `countBadge`:

```php title="app/Admin/OrderResource.php" preview="Order 10265 with a Mark as shipped button that carries a blue Beta badge."
use Halogen\Schema\NavigationBadge;

MarkAsShipped::using(fn (Definition $action) => $action->countBadge(new NavigationBadge('Beta', Color::Info))),
```

If an action has no record, its badge may count something. Use `countBadgeUsing`, which runs after the page loads, so a slow query doesn't hold the page up. This link shows how many products are still drafts:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;

UrlAction::make('Drafts')
    ->icon(Icon::Pencil)
    ->badge()
    ->color(Color::Gray)
    ->url(ProductResource::indexUrl(['filter' => ['status' => ProductStatus::Draft->value]]))
    ->visibleFor('create')
    ->countBadgeUsing(function (): ?NavigationBadge {
        $drafts = (new ProductResource)->scopedQuery()->where('status', ProductStatus::Draft)->count();

        return $drafts === 0 ? null : new NavigationBadge((string) $drafts);
    }),
```

Return `null` to show the fixed badge, or none if there isn't one. Start the count with `scopedQuery` so it only includes products the user can reach. If the function fails, the button shows the same as without a count, and Laravel reports the error.

### Changing the button for each record

An action on a record may read it to choose how the button looks. For example, the button may say **Feature** or **Unfeature** depending on the product. Use `labelUsing`, `iconUsing` and `colorUsing`, and `countBadgeUsing` for a badge:

```php title="app/Admin/Actions/ToggleFeatured.php"
use App\Models\Product;

public function definition(Definition $action): Definition
{
    return $action
        ->labelUsing(fn (Product $product): string => $product->featured ? 'Unfeature' : 'Feature')
        ->iconUsing(fn (Product $product): Icon => $product->featured ? Icon::StarOff : Icon::Star)
        ->colorUsing(fn (Product $product): Color => $product->featured ? Color::Gray : Color::Warning)
        ->countBadgeUsing(fn (Product $product): ?NavigationBadge => $product->stock > 0 ? null : new NavigationBadge('Sold out'));
}
```

If the badge function returns `null`, the button shows its fixed badge, or none if there isn't one.

## Adding a keyboard shortcut

If your team runs an action all day, you may give it a shortcut using `keyBindings`. This one ships the order with `Ctrl+Shift+S`, or `⌘⇧S` on a Mac:

```php title="app/Admin/Actions/MarkAsShipped.php"
use Halogen\Action\Definition;
use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Schema\Icon;

public function definition(Definition $action): Definition
{
    return $action->icon(Icon::Truck)->keyBindings(KeyBinding::make(Key::S)->primary()->shift());
}
```

The shortcut works in a page's header and on the focused row of a list, but not on selected records. See [the command palette](../panels/command-palette.md#key-bindings) for the keys you may use and the ones Halogen keeps.

## Hiding and disabling an action

To show an action only when it makes sense, use `visibleUsing`, as **Cancel order** does for open orders. To keep the button in view but stop anyone from pressing it, use `disabledUsing`. Here an archived product can't receive stock, and the tooltip says why:

```php title="app/Admin/Actions/Restock.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

public function ability(): string
{
    return 'update';
}

public function definition(Definition $action): Definition
{
    return $action->label('Receive ten units')
        ->icon(Icon::PackagePlus)
        ->authorizationTooltip()
        ->disabledUsing(fn (Product $product): bool => $product->status === ProductStatus::Archived)
        ->tooltip('An archived product takes no stock.');
}
```

The server checks both again when the action runs. For an action without a record, these functions take no argument.

### Explaining who may run it

By default, an action disappears when your policy denies it. You may explain the denial instead:

- `authorizationTooltip` disables the button and shows the reason in a tooltip.
- `authorizationNotification` keeps the button and shows the reason in a toast when someone presses it.

Both show the message that your policy returns. If it returns none, the action stays hidden unless you set `authorizationMessage`. The check in this example only answers yes or no, so the action brings its own message:

```php title="app/Policies/OrderPolicy.php"
use App\Models\Order;
use App\Models\User;

public function archive(User $user, Order $order): bool
{
    return $user->isAdmin();
}
```

```php title="app/Admin/Actions/ArchiveOrder.php"
public function ability(): string
{
    return 'archive';
}

public function definition(Definition $action): Definition
{
    return $action->authorizationNotification()
        ->authorizationMessage('Ask an admin to archive this order.');
}
```

## Linking to another page

If a button only opens a page, you don't need a handler. Give a `UrlAction` a label, and build its address from the record using `urlUsing`. Add it to a row, a menu or a record's header like any other action:

```php title="app/Admin/CustomerResource.php" preview="A customer row with an envelope button and an open menu offering New order, Edit and Delete."
use App\Models\Customer;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\UrlAction;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

return Table::make([
    TextColumn::make($customer->name),
    TextColumn::make($customer->country),
])->recordActions([
    UrlAction::make('Email')
        ->icon(Icon::Mail)
        ->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}"),
    ActionGroup::make([
        UrlAction::make('New order')
            ->icon(Icon::ShoppingCart)
            ->urlUsing(fn (Customer $customer): string => OrderResource::createUrl(['fill' => [
                'customer_id' => $customer->id,
                'shipping_country' => $customer->country,
            ]])),
        EditAction::make(),
        DeleteAction::make(),
    ]),
]);
```

You may link to a relative path or an address that starts with `http`, `https`, `mailto` or `tel`. If you return `null` or any other scheme, the link hides. The panel won't start if you forget to set an address.

See [resource links](../resources/labels-and-urls.md#linking) for the address of a list, a record or a [form that's already filled in](../resources/labels-and-urls.md#prefill).

### Opening the link in a tab

To keep the panel open, use `openUrlInNewTab`. You may also show the link for some records only using `visibleUsing`:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use App\Models\Order;

UrlAction::make('Track parcel')
    ->icon(Icon::MapPin)
    ->urlUsing(fn (Order $order): string => "https://carrier.example/track/{$order->number}")
    ->visibleUsing(fn (Order $order): bool => $order->status === OrderStatus::Shipped)
    ->openUrlInNewTab(),
```

### Checking a policy before showing a link

Halogen doesn't check where a link leads. The page it opens does that. If you want to hide the link from someone who can't open that page, pass the policy's check to `visibleFor`:

```php title="app/Admin/CategoryResource.php"
use App\Models\Category;
use App\Models\Product;

UrlAction::make('Add product')
    ->icon(Icon::Plus)
    ->urlUsing(fn (Category $category): string => ProductResource::createUrl(['fill' => ['category_id' => $category->id]]))
    ->visibleFor('create', Product::class),
```

### Linking from a list's header

The header of a list or a create page has no record, so give the `UrlAction` a fixed address with `url`. The **Drafts** link in [Adding a badge](#adding-a-badge) does this to open the products list with a filter already set.

### Adding a link beside a value

You may also put a link at the end of a value on a View page using `suffixAction`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Entries\TextEntry;

TextEntry::make($customer->email)->suffixAction(
    UrlAction::make('Email')->icon(Icon::Mail)->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}"),
),
```

## Sharing an action between resources

If two resources show the same model, both may list the same action:

```php title="app/Admin/Actions/CancelOrder.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;

/** @extends Action<Order> */
final class CancelOrder extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success('Order cancelled.');
    }
}
```

If an action should appear on resources with different models, [add it from the panel](../resources/listing-records.md#extend-several-lists).

## Understanding what happens on a click

When someone runs an action, the server checks everything again. It doesn't trust what the browser showed:

1. It finds the record among those the user can reach. If the record is gone, the answer is `404`.
2. It checks that the action is visible, enabled and allowed. If not, the answer is `403`.
3. It asks for a [password](modals.md#asking-for-a-password) if the action needs one, then counts the run against its [rate limit](queued-actions.md#rate-limits).
4. It validates the fields. A mistake returns `422` and shows beside its field.
5. It calls your handler.

An action on a record runs in a transaction. Halogen locks the record and checks access once more before your handler. Throw an exception to undo everything the handler wrote.

An action without a record runs in no transaction, so open one yourself if it writes several rows. The same goes for an action that [downloads a file](results-and-undo.md#downloading-a-file).

### Calling another service

A call to a payment provider or carrier can take seconds. Inside a transaction, the record stays locked all that time, and a rollback can't undo what the service did.

Use `withoutDatabaseTransactions` to run the handler outside a transaction:

```php title="app/Admin/Actions/BookPickup.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Illuminate\Support\Facades\Http;

/** @extends Action<Order> */
final class BookPickup extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->withoutDatabaseTransactions();
    }

    public function handle(Order $order): ActionResult
    {
        // The carrier may take seconds to answer.
        $reference = Http::post('https://carrier.example/pickups', ['order' => $order->number])->throw()->body();
        $order->forceFill(['status' => OrderStatus::Processing, 'notes' => "Pickup {$reference}"])->save();

        return ActionResult::success('Pickup booked.');
    }
}
```

The record isn't locked, before or while the handler runs. If several writes belong together, wrap those in `DB::transaction`.

You can't use this method with [atomic bulk actions](bulk-actions.md), form actions, resource actions without a record or the built-in actions.

## Keeping an action's address

Each action has an ID that appears in its address. By default, `MarkAsShipped` becomes `mark-as-shipped`. If you rename the class, that address changes too. To keep the old ID, pass it to `name` in the definition:

```php title="app/Admin/Actions/ShipOrder.php"
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

public function definition(Definition $action): Definition
{
    return $action->name('mark-as-shipped')->icon(Icon::Truck);
}
```

Use lowercase letters, digits and hyphens. The panel won't start with an invalid ID. A link takes its ID from its label.

## Testing an action

You may run an action in a test as one of your users. This test ships an order and checks the message:

```php title="tests/MarkAsShippedTest.php"
use App\Admin\Actions\MarkAsShipped;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('lets the staff ship an open order', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    actingAs($staff);
    $this->panel()->resource(OrderResource::class)
        ->callAction(MarkAsShipped::class, $order)
        ->assertNotified(Status::Success, "Order #{$order->number} shipped.");

    expect($order->refresh()->status)->toBe(OrderStatus::Shipped);
});
```

See [Testing actions](../testing/actions-and-accounts.md) for input, denials and selections.

## Available methods

This table lists the methods on this page. An action also has methods for its [modal](modals.md), its [result](results-and-undo.md), a [selection](bulk-actions.md) and the [queue](queued-actions.md).

| Option | Method | Does |
|---|---|---|
| Text and color | `label`, `icon`, `color` | Name the button and set its icon and color. |
| Activity | `pastLabel` | Say in the activity log what a run did. |
| Per record | `labelUsing`, `iconUsing`, `colorUsing`, `countBadgeUsing` | Read the text, icon, color or badge from the record. |
| Style | `button`, `link`, `iconButton`, `badge` | Choose how the action looks. |
| Border and size | `outlined`, `size` | Draw a border or change the size. |
| Icon position | `iconPosition` | Put the icon before or after the label. |
| Narrow lists | `labeledFrom` | Choose the width from which the label shows. |
| Badge | `countBadge`, `countBadgeUsing` | Show a fixed badge, or load one after the page. |
| Hint | `tooltip` | Explain the button when someone points at it. |
| Shortcut | `keyBindings` | Run the action from the keyboard. |
| Visibility | `visibleUsing`, `disabledUsing` | Hide or disable the action. |
| Denials | `authorizationTooltip`, `authorizationNotification`, `authorizationMessage` | Explain why the user may not run it. |
| Transactions | `withoutDatabaseTransactions` | Run the handler outside a transaction. |
| ID | `name` | Keep the action's address when you rename the type. |
| Adding | `using` | List an action in one place. |

| Group | `ActionGroup` | Put actions in a menu or a section. |
| Joined buttons | `buttonGroup` | Join a group's buttons. |
| Menu | `dropdownPlacement`, `maxHeight` | Choose where a menu opens and how tall it is. |
| Record link | `UrlAction`, `urlUsing` | Open an address built from the record. |
| List link | `UrlAction`, `url` | Open an address from a list's header. |
| Link options | `visibleFor`, `openUrlInNewTab` | Check a policy first or open another tab. |
| Link beside a value | `suffixAction` | Put a link at the end of an entry. |
