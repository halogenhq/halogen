# Labels & URLs

Name a resource and its records, arrange the sidebar and link to the right page, panel or action.

## Introduction

By default, Halogen names a resource after its model. The `User` model gives you a list called **Users** at `/admin/users`.

If your team calls each user a team member, you may change the names of one record and of the list using `modelLabel` and `pluralModelLabel`. The `navigationLabel` method names the sidebar item, and the `#[Slug]` attribute sets the address:

```php title="app/Admin/UserResource.php"
use App\Models\User;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<User> */
#[Slug('team')]
final class UserResource extends Resource
{
    public function modelLabel(): string
    {
        return 'team member';
    }

    public function pluralModelLabel(): string
    {
        return 'team';
    }

    public function navigationLabel(): string
    {
        return 'Team';
    }

    public function recordTitle(Columns $user): Column
    {
        return $user->name;
    }

    public function form(Columns $user): Form
    {
        return Form::make([
            TextInput::make($user->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([
            TextColumn::make($user->name)->sortable()->searchable(),
        ]);
    }
}
```

```php title="app/Policies/UserPolicy.php" preview="A Team list with a searchable Name column showing Olivia Martin and Sam Rivera."
use App\Enums\Role;
use App\Models\User;

final class UserPolicy
{
    public function viewAny(User $user): bool
    {
        return $user->role === Role::Admin;
    }

    public function create(User $user): bool
    {
        return $user->role === Role::Admin;
    }

    public function update(User $user, User $member): bool
    {
        return $user->role === Role::Admin;
    }

    public function delete(User $user, User $member): bool
    {
        return $user->role === Role::Admin && $user->isNot($member);
    }
}
```

The model keeps its name. You may change the labels later without changing the address.

## Arranging the sidebar

You may put related resources together using the `group` of `#[Navigation]`, and choose the order of the groups using `navigationGroups` on the panel:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Halogen\Navigation\NavigationGroup;
use Halogen\Schema\Icon;

->navigationGroups([
    NavigationGroup::make('Sales')->icon(Icon::ShoppingCart),
    NavigationGroup::make('Catalog')->icon(Icon::Store)->collapsible(),
])
->resources([
    OrderResource::class,
    CustomerResource::class,
    ProductResource::class,
    CategoryResource::class,
    TagResource::class,
]);
```

Inside a group, `sort` puts lower numbers first. To place Categories under Products, register both in the same group and set `navigationParentItem` on Categories.

The attribute's `icon` sets the item's icon, and `navigationActiveIcon` another one for while the user is on that page:

```php title="app/Admin/CategoryResource.php"
use App\Models\Category;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
#[Navigation(icon: Icon::FolderTree, group: 'Catalog', sort: 2)]
final class CategoryResource extends Resource
{
    public function navigationActiveIcon(): Icon
    {
        return Icon::FolderOpen;
    }

    public function navigationParentItem(): string
    {
        return ProductResource::class;
    }

    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            TextInput::make($category->name)->required()->maxLength(255),
            TextInput::make($category->slug)->required()->maxLength(255)->unique(),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name),
        ]);
    }
}
```

Users only see the item if they may list the resource. If they may open Categories but not Products, Categories appears on its own.

### Hiding an item

To leave the resource out of the sidebar, return `false` from `hasNavigation`:

```php title="app/Admin/TagResource.php"
public function hasNavigation(): bool
{
    return false;
}
```

This only hides the link. Anyone who may list the resource can still open its address, so use the [policy](../users/policies.md) to keep people out.

### Sharing a URL prefix

A [cluster](../panels/navigation.md) gives several pages a common address and navigation. Here Products joins the Catalog cluster using `cluster`:

```php title="app/Admin/ProductResource.php"
use App\Admin\Clusters\CatalogCluster;
use App\Models\Product;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
#[Navigation(icon: Icon::Package, sort: 1)]
final class ProductResource extends Resource
{
    public function cluster(): string
    {
        return CatalogCluster::class;
    }

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->slug)->required()->maxLength(255)->unique(),
            TextInput::make($product->sku)->required()->maxLength(32)->unique(),
            TextInput::make($product->price)->required()->minValue(0),
            Select::relationship($product->category->name)->required(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->sortable()->searchable(),
        ]);
    }
}
```

### Showing a count

You may use `navigationBadge` to show a count beside a resource that implements `HasNavigationBadge`. This badge counts the orders waiting to be packed. It starts with `scopedQuery`, so it only counts orders this user can reach:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource implements HasNavigationBadge
{
    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20)->unique(),
            Select::relationship($order->customer->name)->required(),
            TextInput::make($order->total)->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $waiting = $this->scopedQuery()->where('status', OrderStatus::Processing)->count();

        return $waiting === 0 ? null : new NavigationBadge((string) $waiting, Color::Warning, 'Orders to pack');
    }
}
```

Return `null` to hide the badge when the queue is empty. The badge loads after the page, so a slow count doesn't hold it up.

A nested resource counts the records of the parent that is open. See [showing a count](nested-resources.md#showing-a-count) on a nested resource.

## Naming individual records

By default, a record's title is its route key, the value that identifies it in the address. To show a column instead, such as the team member's name, use `recordTitle`, as in the first example.

If one column isn't enough, return the title from the `recordTitleUsing` method, which receives the record. The list asks for it on each row, so load any relationship you read there in `query`.

Choose a title that everyone who may open the list may read. Search results, messages and the selects of other forms show it, even if the form hides the column's field from a user.

### Changing page headings

You may change the heading of the list and Create pages using `pageHeading`. For Edit and View, `recordHeading` also receives the record. This example says on the list when orders ship, and warns your team on the Edit page of a shipped order:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Page;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\PageHeading;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    // The list says when the team ships.
    public function pageHeading(Page $page): ?PageHeading
    {
        return $page === Page::Index
            ? new PageHeading(subheading: 'Paid orders ship within two working days.')
            : null;
    }

    // A shipped order's edit page says it has left.
    public function recordHeading(Page $page, Model $order): ?PageHeading
    {
        return $page === Page::Edit && $order->status === OrderStatus::Shipped
            ? new PageHeading(subheading: 'This order has shipped: a change reaches the customer\'s receipt only.')
            : null;
    }

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([TextInput::make($order->number)->required()]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->number)]);
    }
}
```

Only set the parts of `PageHeading` you want to change:

- The title appears in the browser tab. It's also the heading, unless you set one.
- The subheading appears below the heading.
- The breadcrumb is the last item in the trail.

## Registering the same resource twice

Suppose your packing team wants its own list of paid orders waiting to be packed. You may keep the usual Orders list and register the resource again at `/admin/packing-queue`.

Extend your resource, which can't be `final` then, and give the new class its own slug, labels and query. It keeps the model. You may also give it its own `table` and `indexHeaderActions`. Returning `false` from `hasCreatePage` removes creation from the queue:

```php title="app/Admin/PackingQueue.php"
use App\Enums\OrderStatus;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

/** The orders paid for and waiting to be packed, which no order starts in. */
#[Slug('packing-queue')]
final class PackingQueue extends OrderResource
{
    public function pluralModelLabel(): string
    {
        return 'orders to pack';
    }

    public function navigationLabel(): string
    {
        return 'Packing queue';
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function query(Builder $query): Builder
    {
        return $query->where('status', OrderStatus::Processing);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->sortable()->searchable(),
        ]);
    }
}
```

Register both resources using `resources`. Links to an order from other parts of the panel open the one you register first. If your panel [discovers its resources](../panels/index.md#adding-pages-to-a-panel), list the default in `resources` too, since the others follow in the order of their names. To link to the queue, call `PackingQueue::indexUrl()`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\OrderResource;
use App\Admin\PackingQueue;

->resources([OrderResource::class, PackingQueue::class]);
```

## Linking to a resource

In an address, the resource's slug names the list and the route key identifies one record. The store uses `getRouteKeyName` to identify orders by number. These paths start at the panel's address:

| Page | Path |
|---|---|
| List | `orders` |
| Create | `orders/create` |
| View | `orders/{number}` |
| Edit | `orders/{number}/edit` |

To build a link, use `indexUrl`, `createUrl`, `viewUrl` or `editUrl` on the resource. View and Edit take the record. The other two also take a query string:

```php title="app/Admin/OrderLinks.php"
use App\Admin\OrderResource;
use App\Models\Order;

final class OrderLinks
{
    /** @return array<string, string> */
    public function to(Order $order): array
    {
        return [
            'list' => OrderResource::indexUrl(),
            'pending' => OrderResource::indexUrl(['filter' => ['status' => 'pending']]),
            'create' => OrderResource::createUrl(),
            'view' => OrderResource::viewUrl($order),
            'edit' => OrderResource::editUrl($order),
        ];
    }
}
```

When someone follows a link, the page checks their [scope and permission](../users/authorization.md). A key outside the scope returns `404`.

### Choosing a panel

These methods link within the panel of the request. To link from elsewhere, such as a queued job or another panel, use the name of the route. It has the panel's ID and the resource's slug:

```php title="app/Admin/WarehouseLinks.php"
use App\Models\Order;

final class WarehouseLinks
{
    /** @return array<string, string> */
    public function to(Order $order): array
    {
        return [
            'list' => route('halogen.warehouse.orders.index'),
            'create' => route('halogen.warehouse.orders.create'),
            'view' => route('halogen.warehouse.orders.show', ['record' => $order]),
            'edit' => route('halogen.warehouse.orders.edit', ['record' => $order]),
        ];
    }
}
```

In a panel with [tenants](../users/tenancy.md), pass the tenant to `route` too, as in `route('halogen.admin.orders.index', ['tenant' => $store])`. A [nested resource](nested-resources.md#linking-from-elsewhere) also needs its parent: pass it as `parent` to `indexUrl` or `createUrl`.

A [simple resource](listing-records.md#simple-resources) has no Create or Edit page, so these links open the list with `?create=1` or `?edit={key}`, which opens the modal.

### Opening an action

To open an action's modal, link to the list. Put the action's ID in `action` and the record in `record`. For example, a link in an email may take the user to the shipping action for one order:

```php title="app/Mail/OrderToShip.php"
use Illuminate\Mail\Mailables\Content;

public function content(): Content
{
    // Open the shipping action for this order.
    $url = route('halogen.admin.orders.index', ['action' => 'mark-as-shipped', 'record' => $this->order]);

    return new Content(htmlString: '<a href="'.e($url).'">Ship the order</a>');
}
```

The ID is the name of the action's class in kebab case, unless you [set another](../actions/index.md#keeping-an-actions-address).

If an action needs no input, a notification may run it directly. Build the address with the resource's `runUrl`, and pass it to the button's `runUrl`. The resource must offer the action. For example, your team may ship an order as soon as it's paid:

```php title="app/Notifications/Messages.php"
use App\Admin\Actions\MarkAsShipped;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Schema\Status;

Notification::make("Order #{$order->number} is paid")
    ->status(Status::Success)
    ->actions([
        NotificationAction::make('Mark as shipped')
            ->button()
            ->runUrl(OrderResource::runUrl($order, MarkAsShipped::class))
            ->close(),
    ])
    ->send();
```

### Filling in a form from a link

If someone starts an order from a customer's page, you already know which customer to select. You may fill in that field on Create using `createUrl`:

```php title="app/Admin/NewOrderLinks.php"
use App\Admin\OrderResource;
use App\Models\Customer;

final class NewOrderLinks
{
    /** The order form, with the customer chosen. */
    public function for(Customer $customer): string
    {
        return OrderResource::createUrl(['fill' => ['customer_id' => $customer->id]]);
    }
}
```

:::warning
Anyone who sees the link can read the values in it. Only add values that you are happy to share.
:::

Halogen validates the form when the user saves, whatever the link filled in.

A link only fills in fields that the user may write. It never fills in a password, a file or a field that holds a list.

## Registering routes

The panel's [provider](../panels/index.md) registers its routes. Halogen runs its own middleware on them, so don't add them to your `web` group.

To add a middleware of your own, use `middleware` for all [panel routes](../panels/index.md), or `authMiddleware` for the routes behind the login. If guests may read a resource, the second one runs for them too, without a user.

You may set the panel's [language](../panels/languages.md) with `locale`, or choose one for each request with `localeUsing`.

### Keeping links stable

Halogen makes a slug from the model's name, with the plural that Laravel's string helpers give. For example, `OrderItem` gives `order-items` and `HTTPLog` gives `http-logs`. If you rename the model, the address changes with it.

To keep an address, set the slug yourself. Use lowercase ASCII letters and digits joined by single hyphens. Halogen refuses a slug that another resource uses, or one it needs itself, such as `login` and `lang`. To check the slug of a tenant, use the `ReservedSlug` rule.

Put `#[Slug]` on a [page](../panels/custom-pages.md) or cluster to keep its path. If the path comes from your configuration, return it from the `slug` method instead. Pass a name to `name` in an action's definition, and return one from a widget's `name` method, to keep their identifiers stable.

See the [route catalogue](../shared/routes.md) for account pages, assets, health checks, HTTP methods and throttles. In the [query string](../shared/records-and-queries.md), `page=2` opens the second page of a list. For a table on another page, use `table[page]=2`.

## Available methods

These methods name resources, build links and keep paths stable across the panel.

| Option | Method | Does |
|---|---|---|
| Labels | `modelLabel`, `pluralModelLabel`, `navigationLabel` | Name one record, the list and the sidebar item. |
| Path | `#[Slug]`, `slug` | Set a stable URL segment. |
| Groups | `navigationGroups`, `#[Navigation]`, `navigationGroup` | Order groups and choose one. |
| Placement | `navigationParentItem`, `#[Navigation]`, `navigationSort` | Nest or order items. |
| Icons | `#[Navigation]`, `navigationIcon`, `navigationActiveIcon` | Set the usual and active icons. |
| Visibility | `hasNavigation` | Keep the routes and hide the item. |
| Cluster | `cluster` | Share a path and navigation. |
| Count | `navigationBadge`, `scopedQuery` | Count records for the user or parent. |
| Title | `recordTitle`, `recordTitleUsing` | Use a column or compose a title. |
| Scope | `query` | Load relationships or restrict a registration. |
| Headings | `pageHeading`, `recordHeading` | Customize the title, heading, subheading and breadcrumb. |
| Configuration | `table`, `hasCreatePage` | Vary the list and creation by registration. |
| Registration | `resources` | Register the default and the alternative. |
| Registration links | `indexUrl` | Link to the queue. |
| Page | `indexUrl`, `createUrl`, `viewUrl`, `editUrl` | Build a link to a resource page. |
| [Related records](record-pages.md#linking-to-the-related-records) | `relationUrl` | Link to a manager's page of a record. |
| Nested page | `parent` | Name the parent when you link to a nested page. |
| Other panel | `route` | Choose the panel explicitly. |
| Action | `route`, `runUrl` | Open a modal or run an action from a notification. |
| Initial values | `createUrl` | Fill in a field from the link. |
| Route key | `getRouteKeyName` | Choose the value that identifies a record. |
| Tenant paths | `ReservedSlug` | Check whether a tenant may use a path. |
| Middleware | `middleware`, `authMiddleware` | Run middleware on all routes or on those behind the login. |
| Language | `locale`, `localeUsing` | Choose the language for the panel or request. |
| Page and cluster paths | `#[Slug]`, `slug` | Fix the path of a page or cluster. |
| Page links | `url` | Link to a schema or custom page. |
| Action and widget names | `name` | Keep the same identifier through a rename. |
