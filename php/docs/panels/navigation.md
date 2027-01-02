# Navigation

Arrange the sidebar in groups and clusters, add your own links and counts, and customize the user menu.

## Introduction

By default, every resource, page and dashboard you register gets an item in the sidebar. You don't need to write the menu yourself. A [nested resource](../resources/nested-resources.md) is the exception, because users reach it from its parent record.

Users only see the items they may open, because Halogen asks each page's policy first.

As the menu grows, you may put related items in groups. Name the groups on the panel using the `navigationGroups` method:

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

A resource joins a group with its own `group` option, as [shown below](#arranging-the-items).

## Grouping items

Items without a group come first in the sidebar. The groups follow in the order you name them. If an item uses a group that you didn't name on the panel, that group comes last.

Instead of a text, you may pass the case of an enum, as in `NavigationGroup::make(Desk::Newsroom)`. A resource then uses the same case, so PHPStan finds a misspelt group. The group takes [the label of the case](../resources/enums.md#writing-the-labels).

An `icon` represents the group when the sidebar is collapsed. When the sidebar is open, you see the icon of each item instead.

### Folding a group

You may let users fold a group away using `collapsible`, and their browser remembers it. If a group is rarely used, you may fold it from the start using `collapsed`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Navigation\NavigationGroup;
use Halogen\Schema\Icon;

->navigationGroups([NavigationGroup::make('Catalog')->icon(Icon::Store)->collapsed()]);
```

## Arranging the items

Each resource decides how its own item looks and where it goes. You may set these options on the resource:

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
#[Navigation(icon: Icon::FolderTree, group: 'Catalog')]
final class CategoryResource extends Resource
{
    public function navigationParentItem(): string
    {
        return ProductResource::class;
    }

    public function navigationActiveIcon(): Icon
    {
        return Icon::FolderOpen;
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
            TextColumn::make($category->name)->sortable()->searchable(),
        ]);
    }
}
```

- `navigationLabel` changes the text, which is otherwise the plural name of the resource.
- The `icon` of `#[Navigation]` sets the icon, and `navigationActiveIcon` sets another one for when the page is open.
- Its `group` puts the item in a group.
- Its `sort` sets its place in the group. Lower numbers come first, and items without a number come last.

A page has the same options.

If the icon, the group or the place depends on the user, the language or the request, return it from the method `navigationIcon`, `navigationGroup` or `navigationSort` instead. A method wins over the attribute.

A class without the attribute takes the one of its parent. If it has its own, that one counts as a whole, so repeat what you want to keep.

If you don't want an item at all, return `false` from `hasNavigation`. The page stays available to anyone who has its link and may open it.

### Showing a count

You may show a number beside an item, such as how many orders wait for payment. Return a badge from the `navigationBadge` method of the `HasNavigationBadge` interface, or `null` to show nothing:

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
        $pending = $this->scopedQuery()->where('status', OrderStatus::Pending)->count();

        return $pending === 0 ? null : new NavigationBadge((string) $pending, Color::Warning, 'Pending orders');
    }
}
```

Start the query from the resource's own scope, so that users only count the records they may see.

The count loads after the page, so a slow query doesn't delay it. If a query fails, the item shows no badge and Laravel reports the error. When the sidebar is collapsed, a dot takes the place of the number.

A badge has a label, a color and a tooltip, which appears when the user points at it. The badge is in the primary color unless you pass another.

### Placing an item under another

If a resource belongs to another one, you may show it below that item using `navigationParentItem`. The first example in this section does this, so **Categories** appears under **Products**.

Both items must be in the same group, and there is only one level: a child can't have children. If a user may open the child but not its parent, the child takes the parent's place.

## Adding your own links

You may add any link to the sidebar using the `navigationItems` method. In this example, one link opens the form that creates an order, and the other opens the store itself:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Models\Order;
use Halogen\Navigation\NavigationItem;
use Halogen\Schema\Icon;

->resources([OrderResource::class, CustomerResource::class])
->navigationItems([
    NavigationItem::make('New order')
        ->urlUsing(fn (): string => OrderResource::createUrl())
        ->icon(Icon::CirclePlus)
        ->group('Sales')
        ->sort(0)
        ->visibleFor('create', Order::class),
    NavigationItem::make('Storefront')
        ->url('https://shop.example.com')
        ->openUrlInNewTab()
        ->icon(Icon::ExternalLink),
]);
```

These methods set where the link leads and who sees it:

- `url` takes a fixed address, and `urlUsing` builds one that depends on the user or on a page of the panel.
- `openUrlInNewTab` keeps the panel open.
- `visibleFor` shows the link to some users only. This only hides the link, so the page behind it needs a rule of its own.

Unless the link opens in a new tab, the panel opens an address below its own path as one of its pages. Give a [page of your own HTML](custom-pages.md#own-html) an address outside it, or open it in a new tab.

These methods place the link and change how it looks:

- `group` sets its group, and `sort` its position in the group.
- `parentItem` shows it below another item.
- `badgeUsing` adds a count.
- `activeIcon` sets the icon for when the page is open.

### Changing an existing item

Sometimes you want to change the item of a resource for one panel only. You may replace it with an item made from the resource:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;

->resources([ProductResource::class, CategoryResource::class, TagResource::class])
->navigationItems([
    NavigationItem::for(CategoryResource::class)->parentItem(ProductResource::class),
]);
```

You may do the same for a page with `NavigationItem::for`, or for a cluster with the same method. The resource or page must be registered on the panel, and may have only one such item.

Your item keeps the label, icon and place of the original unless you change them. The original access rule always applies, and `visibleFor` may only hide the item from more users.

## Building the menu for each user

If admins and staff need different menus, you may build the whole menu yourself using `navigationUsing`. Your function receives the user:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Models\User;
use Halogen\Navigation\NavigationBuilder;
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
use Halogen\Schema\Icon;

->resources([
    OrderResource::class,
    CustomerResource::class,
    ProductResource::class,
    CategoryResource::class,
    TagResource::class,
])
->navigationUsing(function (NavigationBuilder $sidebar, User $user): NavigationBuilder {
    $sales = [
        NavigationItem::for(OrderResource::class),
        NavigationItem::for(CustomerResource::class),
    ];
    if (! $user->isAdmin()) {
        return $sidebar->items([...$sales, NavigationItem::for(ProductResource::class)]);
    }

    return $sidebar
        ->group(NavigationGroup::make('Sales')->icon(Icon::ShoppingCart), $sales)
        ->group(NavigationGroup::make('Catalog')->icon(Icon::Store), [
            NavigationItem::for(ProductResource::class),
            NavigationItem::for(CategoryResource::class),
        ]);
});
```

Add items without a group using `items`, and a group with its items using `group`. This replaces the automatic menu, so an item that you leave out doesn't appear. Policies still apply to the ones you add.

## Moving the menu

### Showing the menu at the top

If your panel has few pages, you may show the menu in the top bar using `topNavigation`. Each group becomes a menu that opens:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CustomerResource;
use App\Admin\OrderResource;

->resources([OrderResource::class, CustomerResource::class])
->topNavigation();
```

On a small screen, the same items open from the side.

### Hiding the top bar

You may remove the top bar using `withoutTopbar`. The user menu and the notification bell then move to the bottom of the sidebar, and the breadcrumbs to the top of the page:

```php title="app/Providers/AdminPanelProvider.php"
->withoutTopbar();
```

### Hiding the menu

If a panel has a single page, it may not need a menu. You may remove it using `withoutNavigation`. All pages keep their addresses:

```php title="app/Providers/AdminPanelProvider.php"
->withoutNavigation();
```

You may use only one of these three methods, since each of them needs what another removes. To change the width of the sidebar or how it folds, read the [appearance page](appearance.md#layout).

## Grouping pages in a cluster

A cluster puts several pages behind one item in the sidebar. The pages share a part of their address, and each shows a small menu that leads to the others. For example, products and categories may be together under **Catalog**:

```php title="app/Admin/Clusters/CatalogCluster.php"
use Halogen\Attributes\Navigation;
use Halogen\Cluster;
use Halogen\Schema\Icon;

#[Navigation(icon: Icon::Store, sort: 2)]
final class CatalogCluster extends Cluster {}
```

The cluster's name and address come from the class's name, so `CatalogCluster` gives **Catalog** at `catalog`. `#[Navigation]` sets its icon, group and place, and `#[Slug]` its address. You may override `title`, `navigationLabel` and `breadcrumb`. The `php artisan make:halogen-cluster Catalog` command writes such a class.

Then tell each resource which cluster it belongs to, using `cluster`:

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

Products are then at `/admin/catalog/products`. You don't register the cluster itself, because it appears with its first member. The members are in the order of their `sort`.

When someone opens `/admin/catalog`, they go to the first page they may see. If there is none, they get a `403` response.

A member can't have a group, a parent item or an active icon, since its item isn't in the sidebar. A resource nested under another one can't join a cluster.

### Adding a page to a cluster

A [page](custom-pages.md) or a dashboard joins with its `cluster` method as well:

```php title="app/Admin/Pages/StockCountPage.php"
use App\Admin\Clusters\CatalogCluster;
use App\Models\Product;
use Halogen\CustomPage;

final class StockCountPage extends CustomPage
{
    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Product::class;
    }

    public function cluster(): string
    {
        return CatalogCluster::class;
    }

    public function component(): string
    {
        return 'StockCount';
    }
}
```

The home dashboard can't join, because its address is the panel's own.

### Letting the application choose

If you write a [plugin](../plugins/build-a-plugin.md), you don't know which cluster the application has. You may let it choose. Keep the cluster on the plugin:

```php title="app/Admin/Plugins/LowStock.php"
use Halogen\Cluster;
use Halogen\Panel;
use Halogen\Plugin;

/** Lists the products that run low, in the cluster that the application chooses. */
final class LowStock implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<Cluster> $cluster */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function id(): string
    {
        return 'low-stock';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->pages([LowStockDashboard::class]);
    }
}
```

What the plugin registers may take the plugin in its constructor, and return the cluster:

```php title="app/Admin/Plugins/LowStockDashboard.php"
use Halogen\Dashboard;

final class LowStockDashboard extends Dashboard
{
    public function __construct(private readonly LowStock $plugin) {}

    public function ability(): string
    {
        return 'open-admin';
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    public function widgets(): array
    {
        return [LowStockCount::class];
    }
}
```

The application then names its cluster when it adds the plugin:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Plugins\LowStock;

->plugins([LowStock::make()->cluster(CatalogCluster::class)]);
```

### Placing the cluster's menu

The menu of a cluster is beside the content, at the start. You may move it to the other side, or show it as tabs above the content, using `subNavigationPosition`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Schema\SubNavigationPosition;

->subNavigationPosition(SubNavigationPosition::Top);
```

### Showing a count on a cluster

A cluster has no count of its own. To add one, replace its item in the sidebar. Its members keep their own counts:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\ProductResource;
use Halogen\Navigation\NavigationItem;
use Halogen\Schema\Color;
use Halogen\Schema\NavigationBadge;

->resources([ProductResource::class, CategoryResource::class])
->navigationItems([
    NavigationItem::for(CatalogCluster::class)->badgeUsing(function (): ?NavigationBadge {
        $low = (new ProductResource)->scopedQuery()->where('stock', '<=', 5)->count();

        return $low === 0 ? null : new NavigationBadge((string) $low, Color::Danger, 'Products low on stock');
    }),
]);
```

## Breadcrumbs

Above its title, a page shows where the user is. For example, the edit page of an order shows **Orders**, then the order, then **Edit**. In a cluster, the name of the cluster comes first.

To change the cluster's part, use `breadcrumb` on the cluster. To change how a record is named, read [naming individual records](../resources/labels-and-urls.md#name-individual-records).

You may also change the last part of a resource's page, using `pageHeading` or `recordHeading`. The [same page](../resources/labels-and-urls.md#changing-page-headings) shows how.

If you don't want breadcrumbs, you may remove them from every page using `withoutBreadcrumbs`:

```php title="app/Providers/AdminPanelProvider.php"
->withoutBreadcrumbs();
```

## The user menu

The user menu opens from the user's picture. It holds a link to the [profile page](../users/profile.md) if there is one, the choice between light and dark, the languages and the logout button.

You may add links and actions to it using `userMenuItems`. The items of each call form a group of their own:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Actions\CancelUnpaidOrders;
use Halogen\Navigation\MenuItem;
use Halogen\Schema\Icon;

->userMenuItems([
    MenuItem::make('Storefront')->url('https://shop.example.com')->icon(Icon::Store)->openUrlInNewTab(),
    MenuItem::make('Help center')->url('https://help.shop.example.com')->icon(Icon::LifeBuoy)->openUrlInNewTab(),
])
->userMenuItems([MenuItem::action(CancelUnpaidOrders::class)]);
```

```php title="app/Admin/Actions/CancelUnpaidOrders.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\PageAction;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

final class CancelUnpaidOrders extends PageAction
{
    public function ability(): string
    {
        return 'cancelUnpaid';
    }

    public function abilityModel(): string
    {
        return Order::class;
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Cancel unpaid orders')
            ->icon(Icon::CircleX)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription('Cancel orders pending for more than 7 days.');
    }

    public function handle(): ActionResult
    {
        $count = Order::query()
            ->where('status', OrderStatus::Pending)
            ->where('placed_at', '<', now()->subWeek())
            ->update(['status' => OrderStatus::Cancelled]);

        return ActionResult::success("Orders cancelled: {$count}");
    }
}
```

A link has the same options as one in the sidebar: `url`, `openUrlInNewTab`, `icon` and `visibleFor`. You may also give it a `color`, such as red for something that can't be undone.

If the address depends on the user, use `urlUsing`.

To add an [action](../actions/index.md) instead of a link, use `MenuItem::action`. It runs on the server and may ask for confirmation first. Its label comes from the action, and users who may not run it don't see it. Two actions in the menu can't have the same name.

### Offering languages

If your panel speaks more than one language, users may choose theirs from this menu:

```php title="app/Providers/AdminPanelProvider.php"
->translations('es', resource_path('messages/es.json'))
->locales(['en', 'es']);
```

The [languages page](languages.md) explains how to translate the panel and save the choice.

### Changing the name and picture

By default, Halogen reads the user's `name`, or their `email` if there is no name, and shows their initials in place of a picture. You may change both using `userNameUsing` and `userAvatarUsing`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Models\User;

->userNameUsing(fn (User $user): string => "{$user->name} ({$user->role->name})")
->userAvatarUsing(fn (User $user): string => "/avatars/{$user->id}.png");
```

### Moving or removing the menu

You may move the menu from the top bar to the bottom of the sidebar using `userMenuPosition`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Schema\UserMenuPosition;

->userMenuPosition(UserMenuPosition::Sidebar);
```

## Available methods

These methods belong to the panel:

| Option | Method | Does |
|---|---|---|
| Groups | `navigationGroups` | Name the groups in their order. |
| Links | `navigationItems` | Add a link or replace an item. |
| Whole menu | `navigationUsing` | Build the menu for each user. |
| Position | `topNavigation`, `withoutNavigation`, `withoutTopbar` | Move the menu to the top, or hide the menu or the top bar. |
| Cluster menu | `subNavigationPosition` | Place it at the start, at the end or as tabs. |
| Breadcrumbs | `withoutBreadcrumbs` | Remove them from every page. |
| User menu | `userMenuItems`, `userMenuPosition` | Add items, move the menu or remove it. |
| Identity | `userNameUsing`, `userAvatarUsing` | Choose the user's name and picture. |

These belong to groups, items and menu links:

| Option | Method | Does |
|---|---|---|
| Group | `icon`, `collapsible`, `collapsed` | Set its icon and let it fold. |
| Item | `NavigationItem::make`, `NavigationItem::for` | Make a link, or start from something you registered. |
| Address | `url`, `urlUsing`, `openUrlInNewTab` | Set where the link leads. |
| Place | `group`, `sort`, `parentItem` | Place the item in the menu. |
| Icons | `icon`, `activeIcon` | Set the icon, and the one for the open page. |
| Access | `visibleFor` | Show the link to some users. |
| Count | `badgeUsing` | Show a badge beside the item. |
| User menu link | `MenuItem::make`, `MenuItem::action`, `color` | Add a link or an action to the user menu. |

| Your own menu | `items`, `group` | Add items and groups when you build the whole menu. |
