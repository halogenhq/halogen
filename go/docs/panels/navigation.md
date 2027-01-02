# Navigation

Arrange the sidebar in groups and clusters, add your own links and counts, and customize the user menu.

## Introduction

By default, every resource, page and dashboard you register gets an item in the sidebar. You don't need to write the menu yourself. A [nested resource](../resources/nested-resources.md) is the exception, because users reach it from its parent record.

Users only see the items they may open, because Halogen asks each page's policy first.

As the menu grows, you may put related items in groups. Name the groups on the panel using the `NavigationGroups` method:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel files the orders and the customers under Sales, and the catalog
// under Catalog, which the team may fold.
func Panel() *halogen.Panel[models.User] {
	products := Products()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		NavigationGroups(
			navigation.NewGroup(sales).Icon(schema.IconShoppingCart),
			navigation.NewGroup(catalog).Icon(schema.IconStore).Collapsible(),
		).
		Resources(Orders(), Customers(), products, Categories(products))
}

```

A resource joins a group with its own `NavigationGroup` option, as [shown below](#arranging-the-items).

## Grouping items

Items without a group come first in the sidebar. The groups follow in the order you name them. If an item uses a group that you didn't name on the panel, that group comes last.

An `Icon` represents the group when the sidebar is collapsed. When the sidebar is open, you see the icon of each item instead.

### Folding a group

You may let users fold a group away using `Collapsible`, and their browser remembers it. If a group is rarely used, you may fold it from the start using `Collapsed`:

```go title="admin/panel.go"
NavigationGroups(navigation.NewGroup(catalog).Icon(schema.IconStore).Collapsed())
```

## Arranging the items

Each resource decides how its own item looks and where it goes. You may set these options on the resource:

```go title="admin/categories.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Categories shows under the products in the Catalog group, with an open
// folder while one of its pages is open.
func Categories(products *halogen.Resource[models.Product, models.User]) *halogen.Resource[models.Category, models.User] {
	return shopCategories().
		NavigationGroup(catalog).
		NavigationParentItem(products).
		NavigationIcon(schema.IconFolderTree).
		NavigationActiveIcon(schema.IconFolderOpen)
}

```

- `NavigationLabel` changes the text, which is otherwise the plural name of the resource.
- `NavigationIcon` sets the icon, and `NavigationActiveIcon` sets another one for when the page is open.
- `NavigationGroup` puts the item in a group.
- `NavigationSort` sets its place in the group. Lower numbers come first, and items without a number come last.

A page has the same options, except `NavigationActiveIcon` and `NavigationParentItem`. To set those, [replace the page's item](#changing-an-existing-item).

If you don't want an item at all, use `WithoutNavigation`. The page stays available to anyone who has its link and may open it.

### Showing a count

You may show a number beside an item, such as how many orders wait for payment. Return a badge from `NavigationBadgeFunc`, or `nil` to show nothing:

```go title="admin/orders.go"
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Orders counts the pending orders that the user may see beside the item of
// the list.
func Orders() *halogen.Resource[models.Order, models.User] {
	orders := shopOrders()

	return orders.NavigationBadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
		scoped, err := orders.ScopedQuery(ctx)
		if err != nil {
			return nil, err
		}
		pending, err := scoped.WhereEq("status", models.OrderStatusPending).Count(ctx)
		if err != nil || pending == 0 {
			return nil, err
		}

		return &schema.NavigationBadge{
			Label:   strconv.Itoa(pending),
			Color:   schema.ColorWarning,
			Tooltip: new("Pending orders"),
		}, nil
	})
}

```

Start the query from the resource's own scope, so that users only count the records they may see.

The count loads after the page, so a slow query doesn't delay it. If a query fails, the item shows no badge and Laravel reports the error. When the sidebar is collapsed, a dot takes the place of the number.

A badge has a `Label`, a `Color` and a `Tooltip`, which appears when the user points at it.

### Placing an item under another

If a resource belongs to another one, you may show it below that item using `NavigationParentItem`. The first example in this section does this, so **Categories** appears under **Products**.

Both items must be in the same group, and there is only one level: a child can't have children. If a user may open the child but not its parent, the child takes the parent's place.

## Adding your own links

You may add any link to the sidebar using the `NavigationItems` method. In this example, one link opens the form that creates an order, and the other opens the store itself:

```go title="admin/panel.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel leads its Sales group with a link to a new order, for those who may
// take one, and links the storefront.
func Panel() *halogen.Panel[models.User] {
	orders := Orders()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(orders, Customers(), Products(), Categories()).
		NavigationItems(
			navigation.NewItem("New order").
				URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
					return orders.CreateURL(ctx)
				}).
				Icon(schema.IconCirclePlus).
				Group(sales).
				Sort(0).
				VisibleFor(policies.CreateOrder),
			navigation.NewItem("Storefront").
				URL("https://shop.example.com").
				OpenURLInNewTab().
				Icon(schema.IconExternalLink),
		)
}

```

These methods set where the link leads and who sees it:

- `URL` takes a fixed address, and `URLFunc` builds one that depends on the user or on a page of the panel.
- `OpenURLInNewTab` keeps the panel open.
- `VisibleFor` shows the link to some users only. This only hides the link, so the page behind it needs a rule of its own.

Unless the link opens in a new tab, the panel opens an address below its own path as one of its pages. Give a [page of your own HTML](custom-pages.md#own-html) an address outside it, or open it in a new tab.

These methods place the link and change how it looks:

- `Group` sets its group, and `Sort` its position in the group.
- `ParentItem` shows it below another item.
- `BadgeFunc` adds a count.
- `ActiveIcon` sets the icon for when the page is open.

### Changing an existing item

Sometimes you want to change the item of a resource for one panel only. You may replace it with an item made from the resource:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel shows the categories under the products.
func Panel() *halogen.Panel[models.User] {
	products, categories := Products(), Categories()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(products, categories, Tags()).
		NavigationItems(navigation.NewResourceItem(categories).ParentItem(products))
}

```

You may do the same for a page with `navigation.NewPageItem`, or for a cluster with `navigation.NewClusterItem`. The resource or page must be registered on the panel, and may have only one such item.

Your item keeps the label, icon and place of the original unless you change them. The original access rule always applies, and `VisibleFor` may only hide the item from more users.

## Building the menu for each user

If admins and staff need different menus, you may build the whole menu yourself using `NavigationFunc`. Your function receives the user:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel groups the sidebar for the admins, and gives the staff the orders,
// the customers and the products alone.
func Panel() *halogen.Panel[models.User] {
	dashboard := ShopDashboard()
	orders, customers, products, categories := Orders(), Customers(), Products(), Categories()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Dashboards(dashboard).
		Resources(orders, customers, products, categories).
		NavigationFunc(func(user *models.User) *navigation.Builder {
			builder := navigation.NewBuilder().Items(navigation.NewPageItem(dashboard))
			switch user.Role {
			case models.RoleAdmin:
				return builder.
					Group(navigation.NewGroup(sales).Icon(schema.IconShoppingCart),
						navigation.NewResourceItem(orders),
						navigation.NewResourceItem(customers)).
					Group(navigation.NewGroup(catalog).Icon(schema.IconStore),
						navigation.NewResourceItem(products),
						navigation.NewResourceItem(categories))
			default:
				return builder.Items(
					navigation.NewResourceItem(orders),
					navigation.NewResourceItem(customers),
					navigation.NewResourceItem(products),
				)
			}
		})
}

```

Add items without a group using `Items`, and a group with its items using `Group`. This replaces the automatic menu, so an item that you leave out doesn't appear. Policies still apply to the ones you add.

## Moving the menu

### Showing the menu at the top

If your panel has few pages, you may show the menu in the top bar using `TopNavigation`. Each group becomes a menu that opens:

```go title="admin/panel.go"
Resources(Orders()).
TopNavigation()
```

On a small screen, the same items open from the side.

### Hiding the top bar

You may remove the top bar using `WithoutTopbar`. The user menu and the notification bell then move to the bottom of the sidebar, and the breadcrumbs to the top of the page:

```go title="admin/panel.go"
WithoutTopbar()
```

### Hiding the menu

If a panel has a single page, it may not need a menu. You may remove it using `WithoutNavigation`. All pages keep their addresses:

```go title="admin/panel.go"
WithoutNavigation()
```

You may use only one of these three methods, since each of them needs what another removes. To change the width of the sidebar or how it folds, read the [appearance page](appearance.md#layout).

## Grouping pages in a cluster

A cluster puts several pages behind one item in the sidebar. The pages share a part of their address, and each shows a small menu that leads to the others. For example, products and categories may be together under **Catalog**:

```go title="admin/catalog_cluster.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// CatalogCluster is the catalog: the products, their categories, and what
// runs low.
var CatalogCluster = halogen.NewCluster("Catalog").NavigationIcon(schema.IconStore).NavigationSort(2)

```

A cluster has a title, which also gives its slug. You may set `Slug`, `NavigationLabel`, `NavigationIcon`, `NavigationGroup`, `NavigationSort` and `Breadcrumb`.

Then tell each resource which cluster it belongs to, using `Cluster`:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Products lists the catalog's products first among its members.
func Products() *halogen.Resource[models.Product, models.User] {
	return shopProducts().
		Cluster(CatalogCluster).
		NavigationIcon(schema.IconPackage).
		NavigationSort(1)
}

// Categories files the products' shelves in the catalog after them.
func Categories() *halogen.Resource[models.Category, models.User] {
	return shopCategories().
		Cluster(CatalogCluster).
		NavigationIcon(schema.IconFolderTree).
		NavigationSort(2)
}

```

Products are then at `/admin/catalog/products`. You don't register the cluster itself, because it appears with its first member. The members are in the order of their `NavigationSort`.

When someone opens `/admin/catalog`, they go to the first page they may see. If there is none, they get a `403` response.

A member can't have a group, a parent item or an active icon, since its item isn't in the sidebar. A resource nested under another one can't join a cluster.

### Adding a page to a cluster

A [page](custom-pages.md) or a dashboard joins with its `Cluster` method as well:

```go title="admin/stock_count.go"
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// StockCount is the count that the team walks the shelves with.
type StockCount struct{}

func (StockCount) Component() string { return "StockCount" }

func (StockCount) Slug() string { return "stock-count" }

func (StockCount) Title(context.Context) string { return "Stock count" }

func (StockCount) Authorize(ctx context.Context, user *models.User) error {
	return policies.ViewAnyProducts()(ctx, user)
}

func (StockCount) Props(context.Context, *models.User, struct{}) (struct{}, error) {
	return struct{}{}, nil
}

// StockCountPage registers the count in the catalog.
func StockCountPage() *halogen.CustomPage[models.User] {
	return halogen.NewCustomPage(StockCount{}).Cluster(CatalogCluster)
}

```

The home dashboard can't join, because its address is the panel's own.

### Letting the application choose

If you write a [plugin](../plugins/build-a-plugin.md), you don't know which cluster the application has. You may let it choose. Keep a `halogen.Placement` on the plugin, and pass it to what you register using the `Placement` method:

```go title="admin/plugins/low_stock.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// LowStock lists the active products that run low, in the cluster that the
// panel gives it.
type LowStock struct {
	placement halogen.Placement
}

// Cluster files the list in the panel's cluster c.
func (l *LowStock) Cluster(c *halogen.Cluster) *LowStock {
	l.placement.Cluster(c)

	return l
}

func (*LowStock) ID() string { return "low-stock" }

func (*LowStock) Schema() int { return 1 }

func (l *LowStock) Register(panel *halogen.Panel[models.User]) {
	panel.Resources(halogen.For[models.User]().NewResource[models.Product]().
		Slug("low-stock").
		Policy(halogen.Policy[models.Product, models.User]{
			Owner:   "LowStockPolicy",
			ViewAny: policies.CreateProduct,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		WithoutCreatePage().
		WithoutEditPage().
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name), table.NewTextColumn(&p.Stock))
		}).
		Placement(&l.placement))
}

```

The application then names its cluster when it adds the plugin:

```go title="admin/panel.go"
Plugins(new(plugins.LowStock).Cluster(CatalogCluster))
```

### Placing the cluster's menu

The menu of a cluster is beside the content, at the start. You may move it to the other side, or show it as tabs above the content, using `SubNavigationPosition`:

```go title="admin/panel.go"
SubNavigationPosition(schema.SubNavigationPositionTop)
```

### Showing a count on a cluster

A cluster has no count of its own. To add one, replace its item in the sidebar. Its members keep their own counts:

```go title="admin/panel.go"
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel counts the products with five units or fewer on the catalog's item.
func Panel() *halogen.Panel[models.User] {
	products := Products()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(products).
		NavigationItems(navigation.NewClusterItem(CatalogCluster).
			BadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
				scoped, err := products.ScopedQuery(ctx)
				if err != nil {
					return nil, err
				}
				low, err := scoped.Where("stock", "<=", 5).Count(ctx)
				if err != nil || low == 0 {
					return nil, err
				}

				return &schema.NavigationBadge{
					Label:   strconv.Itoa(low),
					Color:   schema.ColorDanger,
					Tooltip: new("Products low on stock"),
				}, nil
			}))
}

```

## Breadcrumbs

Above its title, a page shows where the user is. For example, the edit page of an order shows **Orders**, then the order, then **Edit**. In a cluster, the name of the cluster comes first.

To change the cluster's part, use `Breadcrumb` on the cluster. To change how a record is named, read [naming individual records](../resources/labels-and-urls.md#name-individual-records).

You may also change the last part of a resource's page, using `PageHeadingFunc` or `RecordHeadingFunc`. The [same page](../resources/labels-and-urls.md#changing-page-headings) shows how.

If you don't want breadcrumbs, you may remove them from every page using `WithoutBreadcrumbs`:

```go title="admin/panel.go"
WithoutBreadcrumbs()
```

## The user menu

The user menu opens from the user's picture. It holds a link to the [profile page](../users/profile.md) if there is one, the choice between light and dark, the languages and the logout button.

You may add links and actions to it using `UserMenuItems`. The items of each call form a group of their own:

```go title="admin/panel.go"
import (
	"context"
	"fmt"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel puts the storefront and order cleanup in separate menu groups.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		UserMenuItems(
			navigation.NewMenuItem("Storefront").URL("https://shop.example.com").Icon(schema.IconStore).OpenURLInNewTab(),
			navigation.NewMenuItem("Help center").URL("https://help.shop.example.com").Icon(schema.IconLifeBuoy).OpenURLInNewTab(),
		).
		UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(CancelUnpaidOrders{})))
}

// CancelUnpaidOrders closes orders that have waited over a week for payment.
type CancelUnpaidOrders struct{}

// Definition asks the admin to confirm the cutoff.
func (CancelUnpaidOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Cancel unpaid orders").Icon(schema.IconCircleX).Color("danger").
		RequiresConfirmation().ModalDescription("Cancel orders pending for more than 7 days.")
}

// Authorize reserves cancellation for admins.
func (CancelUnpaidOrders) Authorize(_ context.Context, u *models.User) error {
	return auth.Allow(u.Role == models.RoleAdmin)
}

// Handle checks payment status in the update itself.
func (CancelUnpaidOrders) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	count, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusPending).
		Where("placed_at", "<", date.Now(ctx).Add(-7*24*time.Hour)).
		Update(ctx, db.Values{"status": models.OrderStatusCancelled, "lock_version": db.Raw("lock_version + 1")})
	if err != nil {
		return nil, err
	}
	return action.Success(fmt.Sprintf("Orders cancelled: %d", count)), nil
}

```

A link has the same options as one in the sidebar: `URL`, `OpenURLInNewTab`, `Icon` and `VisibleFor`. You may also give it a `Color`, such as red for something that can't be undone.

If the address depends on the user, use `URLFunc`.

To add an [action](../actions/index.md) instead of a link, use `navigation.NewActionMenuItem`. It runs on the server and may ask for confirmation first. Its label comes from the action, and users who may not run it don't see it. Two actions in the menu can't have the same name.

### Offering languages

If your panel speaks more than one language, users may choose theirs from this menu:

```go title="admin/languages.go"
import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// Languages offers the team English and Spanish.
func Languages() *halogen.Panel[models.User] {
	return Panel().Translations("es", []byte(`{"resources.created":"Creado"}`)).Locales("en", "es")
}

```

The [languages page](languages.md) explains how to translate the panel and save the choice.

### Changing the name and picture

By default, Halogen reads the user's `name`, or the field they log in with if there is no name. For the picture it reads `avatar_url`, and shows the user's initials if it is empty. You may change both using `UserNameFunc` and `UserAvatarFunc`:

```go title="admin/identity.go"
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"

	"shop/models"
)

// WithIdentity adds the member's role and portrait.
func WithIdentity() *halogen.Panel[models.User] {
	return Languages().UserNameFunc(func(_ context.Context, u *models.User) string {
		return fmt.Sprintf("%s (%s)", u.Name, u.Role)
	}).UserAvatarFunc(func(u *models.User) *string {
		return new(fmt.Sprintf("/avatars/%d.png", u.ID))
	})
}

```

### Moving or removing the menu

You may move the menu from the top bar to the bottom of the sidebar using `UserMenuPosition`:

```go title="admin/panel.go"
UserMenuPosition(schema.UserMenuPositionSidebar)
```

To remove it, use `WithoutUserMenu`:

```go title="admin/panel.go"
WithoutUserMenu()
```

This also removes the theme, the languages and the logout button, so give your team another way to log out.

## Available methods

These methods belong to the panel:

| Option | Method | Does |
|---|---|---|
| Groups | `NavigationGroups` | Name the groups in their order. |
| Links | `NavigationItems` | Add a link or replace an item. |
| Whole menu | `NavigationFunc` | Build the menu for each user. |
| Position | `TopNavigation`, `WithoutNavigation`, `WithoutTopbar` | Move the menu to the top, or hide the menu or the top bar. |
| Cluster menu | `SubNavigationPosition` | Place it at the start, at the end or as tabs. |
| Breadcrumbs | `WithoutBreadcrumbs` | Remove them from every page. |
| User menu | `UserMenuItems`, `UserMenuPosition`, `WithoutUserMenu` | Add items, move the menu or remove it. |
| Identity | `UserNameFunc`, `UserAvatarFunc` | Choose the user's name and picture. |

These belong to groups, items and menu links:

| Option | Method | Does |
|---|---|---|
| Group | `Icon`, `Collapsible`, `Collapsed` | Set its icon and let it fold. |
| Item | `NewItem`, `NewResourceItem`, `NewPageItem`, `NewClusterItem` | Make a link, or start from something you registered. |
| Address | `URL`, `URLFunc`, `OpenURLInNewTab` | Set where the link leads. |
| Place | `Group`, `Sort`, `ParentItem` | Place the item in the menu. |
| Icons | `Icon`, `ActiveIcon` | Set the icon, and the one for the open page. |
| Access | `VisibleFor` | Show the link to some users. |
| Count | `BadgeFunc` | Show a badge beside the item. |
| User menu link | `NewMenuItem`, `NewActionMenuItem`, `Color` | Add a link or an action to the user menu. |
| Plugin's place | `Placement` | Let the application choose the cluster or group of a plugin's pages. |
| Your own menu | `Items`, `Group` | Add items and groups when you build the whole menu. |
