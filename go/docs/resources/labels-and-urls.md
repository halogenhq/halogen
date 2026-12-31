# Labels & URLs

Name a resource and its records, arrange the sidebar and link to the right page, panel or action.

## Introduction

By default, Halogen names a resource after its model. The `User` model gives you a list called **Users** at `/admin/users`.

If your team calls each user a team member, you may change the names of one record and of the list using `ModelLabel` and `PluralModelLabel`. The `NavigationLabel` method names the sidebar item, and `Slug` sets the address:

```go title="admin/team.go" preview="A Team list with a searchable Name column showing Olivia Martin and Sam Rivera."
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Team is the shop's team at /admin/team, each a team member titled by
// their name, whom only an admin manages.
func Team() *halogen.Resource[models.User, models.User] {
	return panels.NewResource[models.User]().
		Slug("team").
		ModelLabel("team member").
		PluralModelLabel("team").
		NavigationLabel("Team").
		NavigationIcon(schema.IconUserCog).
		RecordTitleAttribute(func(u *models.User) *string { return &u.Name }).
		Policy(halogen.Policy[models.User, models.User]{
			ViewAny: managesTeam,
			Create:  managesTeam,
			Update:  func(*models.User) auth.Ability[models.User] { return managesTeam() },
			Delete:  removeMember,
		}).
		Form(func(u *models.User) *form.Form {
			return form.New(form.NewTextInput(&u.Name).Required().MaxLength(255))
		}).
		Table(func(u *models.User) *table.Table {
			return table.New(table.NewTextColumn(&u.Name).Sortable().Searchable())
		})
}

func managesTeam() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// An admin removes anyone from the team but themselves.
func removeMember(member *models.User) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin && user.ID != member.ID)
	}
}

```

The model keeps its name. You may change the labels later without changing the address. To read them in your own code, use `Labels()` on the resource. Its `In` method translates them for the current request.

## Arranging the sidebar

You may put related resources together using `NavigationGroup`, and choose the order of the groups using `NavigationGroups` on the panel:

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

Inside a group, `NavigationSort` puts lower numbers first. To place Categories under Products, register both in the same group and set `NavigationParentItem` on Categories.

`NavigationIcon` sets the item's icon, and `NavigationActiveIcon` another one for while the user is on that page:

```go title="admin/categories.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories sits under the products in the Catalog group, with an open
// folder while one of its pages is open.
func Categories(products *halogen.Resource[models.Product, models.User]) *halogen.Resource[models.Category, models.User] {
	return panels.NewResource[models.Category]().
		Simple().
		NavigationIcon(schema.IconFolderTree).
		NavigationActiveIcon(schema.IconFolderOpen).
		NavigationGroup(catalog).
		NavigationParentItem(products).
		NavigationSort(2).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		Form(func(c *models.Category) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required())
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name))
		})
}

```

Users only see the item if they may list the resource. If they may open Categories but not Products, Categories appears on its own.

### Hiding an item

To leave the resource out of the sidebar, use `WithoutNavigation`:

```go title="admin/panel.go"

func hiddenOrders() *halogen.Resource[models.Order, models.User] {
	return Orders().WithoutNavigation()
}

```

This only hides the link. Anyone who may list the resource can still open its address, so use the [policy](../users/policies.md) to keep people out.

### Sharing a URL prefix

A [cluster](../panels/navigation.md) gives several pages a common address and navigation. Here Products joins the Catalog cluster using `Cluster`:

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

### Showing a count

You may use `NavigationBadgeFunc` to show a count beside a resource. This badge counts the orders waiting to be packed. It starts with `ScopedQuery`, so it only counts orders this user can reach:

```go title="admin/orders.go"
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders counts the orders that are paid for and wait to be packed beside
// its item, when there are any.
func Orders() *halogen.Resource[models.Order, models.User] {
	orders := panels.NewResource[models.Order]()

	return orders.
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		NavigationBadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
			scoped, err := orders.ScopedQuery(ctx)
			if err != nil {
				return nil, err
			}
			waiting, err := scoped.WhereEq("status", models.OrderStatusProcessing).Count(ctx)
			if err != nil || waiting == 0 {
				return nil, err
			}

			return &schema.NavigationBadge{Label: strconv.Itoa(waiting), Color: schema.ColorWarning}, nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

Return `nil, nil` to hide the badge when the queue is empty. The badge loads after the page, so a slow count doesn't hold it up.

A nested resource counts the records of the parent that is open. See [showing a count](nested-resources.md#showing-a-count) on a nested resource.

## Naming individual records

By default, a record's title is its route key, the value that identifies it in the address. To show a column instead, such as the team member's name, use `RecordTitleAttribute`, as in the first example.

If one column isn't enough, use `RecordTitleFunc`. Load any relationship you read there using `Scope`. Here the title has the order number and the customer's name:

```go title="admin/orders.go" preview="A View page titled Order #10263 for Ethan Carter with the order number below."
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders loads the customer so the title can include their name.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Scope(func(query *model.Builder[models.Order]) *model.Builder[models.Order] {
			return query.With("customer")
		}).
		RecordTitleFunc(func(_ context.Context, o *models.Order) string {
			if o.Customer == nil {
				return "Order #" + o.Number
			}

			return "Order #" + o.Number + " for " + o.Customer.Name
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

Choose a title that everyone who may open the list may read. Search results, messages and the selects of other forms show it, even if the form hides the column's field from a user.

### Changing page headings

You may change the heading of the list and Create pages using `PageHeadingFunc`. For Edit and View, `RecordHeadingFunc` also receives the record. This example says on the list when orders ship, and warns your team on the Edit page of a shipped order:

```go title="admin/orders.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders says on its list when the team ships, and on a shipped order's
// edit page that it has left.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		PageHeadingFunc(func(_ context.Context, page halogen.RecordLessPage, _ *models.User) (schema.PageHeading, error) {
			if page != halogen.RecordLessPageIndex {
				return schema.PageHeading{}, nil
			}

			return schema.PageHeading{Subheading: new("Paid orders ship within two working days.")}, nil
		}).
		RecordHeadingFunc(func(_ context.Context, operation schema.Operation, _ *models.User, order *models.Order) (schema.PageHeading, error) {
			if operation != schema.OperationEdit || order.Status != models.OrderStatusShipped {
				return schema.PageHeading{}, nil
			}

			return schema.PageHeading{Subheading: new("This order has shipped: a change reaches the customer's receipt only.")}, nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

Only set the parts of `schema.PageHeading` you want to change:

- The title appears in the browser tab. It's also the heading, unless you set one.
- The subheading appears below the heading.
- The breadcrumb is the last item in the trail.

## Registering the same resource twice

Suppose your packing team wants its own list of paid orders waiting to be packed. You may keep the usual Orders list and register the resource again at `/admin/packing-queue`.

Call `Clone` before you change the slug, labels or query, so the Orders list keeps its own. You may also give the copy its own `Table` and `IndexHeaderActions`. `WithoutCreatePage` removes creation from the queue:

```go title="admin/orders.go"
import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is every order.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Sortable().Searchable())
		})
}

// PackingQueue is the orders paid for and waiting to be packed, at
// packing-queue, which no order starts in.
func PackingQueue(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.Order, models.User] {
	return orders.Clone().
		Slug("packing-queue").
		PluralModelLabel("orders to pack").
		NavigationLabel("Packing queue").
		WithoutCreatePage().
		Scope(func(query *model.Builder[models.Order]) *model.Builder[models.Order] {
			return query.WhereEq("status", models.OrderStatusProcessing)
		})
}

```

Register both resources using `Resources`. To link to the queue, call its `IndexURL` in the current panel or `IndexURLIn` for another panel:

```go title="admin/panel.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lists every order at /admin/orders and the packing queue at
// /admin/packing-queue.
func Panel() *halogen.Panel[models.User] {
	orders := Orders()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(orders, PackingQueue(orders))
}

// PackingQueueURL returns the URL of the packing queue's list in the panel
// of the request on ctx.
func PackingQueueURL(ctx context.Context) (string, error) {
	return PackingQueue(Orders()).IndexURL(ctx)
}

func queueIn(ctx context.Context, panel *halogen.Panel[models.User]) (string, error) {
	return PackingQueue(Orders()).IndexURLIn(ctx, panel)
}

```

## Linking to a resource

In an address, the resource's slug names the list and the route key identifies one record. The store uses `RouteKeyName` to identify orders by number. These paths start at the panel's address:

| Page | Path |
|---|---|
| List | `orders` |
| Create | `orders/create` |
| View | `orders/{number}` |
| Edit | `orders/{number}/edit` |

To build a link, use `IndexURL`, `CreateURL`, `ViewURL` or `EditURL`. View and Edit take the record:

```go title="admin/links.go"
import (
	"context"

	"shop/models"
)

// editOrder returns the URL of order's edit page in the request's panel,
// under its tenant.
func editOrder(ctx context.Context, order *models.Order) (string, error) {
	return Orders().EditURL(ctx, order)
}

func orderLinks(ctx context.Context, order *models.Order) ([]string, error) {
	orders := Orders()
	list, err := orders.IndexURL(ctx)
	if err != nil {
		return nil, err
	}
	create, err := orders.CreateURL(ctx)
	if err != nil {
		return nil, err
	}
	view, err := orders.ViewURL(ctx, order)
	if err != nil {
		return nil, err
	}
	return []string{list, create, view}, nil
}

```

When someone follows a link, the page checks their [scope and permission](../users/authorization.md). A key outside the scope returns `404`. You may use the same link in a notification:

```go title="admin/order_notifications.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// AboutOrder gives notification a link to order's edit page in orders, the
// panel's resource, in the panel of the request on ctx.
func AboutOrder(ctx context.Context, orders *halogen.Resource[models.Order, models.User], notification *halogen.Notification, order *models.Order) (*halogen.Notification, error) {
	url, err := orders.EditURL(ctx, order)
	if err != nil {
		return nil, err
	}

	return notification.
		Body("Order #" + order.Number).
		Status(schema.StatusInfo).
		Icon(schema.IconShoppingCart).
		Actions(halogen.NewNotificationAction("Open the order").URL(url).MarkAsRead()), nil
}

```

### Choosing a panel

By default, links use the panel of the request. To choose another one, pass it to `IndexURLIn`, `CreateURLIn`, `ViewURLIn` or `EditURLIn`:

```go title="admin/links.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// InTheWarehouse links to order's edit page in the warehouse's panel.
func InTheWarehouse(ctx context.Context, orders *halogen.Resource[models.Order, models.User], warehouse *halogen.Panel[models.User], order *models.Order) (string, error) {
	return orders.EditURLIn(ctx, warehouse, order)
}

func warehouseLinks(ctx context.Context, orders *halogen.Resource[models.Order, models.User], warehouse *halogen.Panel[models.User], order *models.Order) ([]string, error) {
	list, err := orders.IndexURLIn(ctx, warehouse)
	if err != nil {
		return nil, err
	}
	create, err := orders.CreateURLIn(ctx, warehouse)
	if err != nil {
		return nil, err
	}
	view, err := orders.ViewURLIn(ctx, warehouse, order)
	if err != nil {
		return nil, err
	}
	return []string{list, create, view}, nil
}

```

A [tenant](../users/tenancy.md) may change the path or the host. Outside a request, use the panel's `InTenant` to get a context for the tenant. A [nested resource](nested-resources.md#linking-from-elsewhere) also needs its parent: call `Under` with the parent record first, as in `items.Under(order).IndexURL(ctx)`.

A [simple resource](listing-records.md#simple-resources) has no Create or Edit page, so these links open the list with `?create=1` or `?edit={key}`, which opens the modal.

### Opening an action

Use `ActionURL` to open an action's modal. For example, a link in an email may take the user to the shipping action for one order:

```go title="mail/to_ship.go"
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/admin"
	"shop/models"
)

// ShipLink opens the modal that ships order from its row of the orders
// list.
func ShipLink(ctx context.Context, orders *halogen.Resource[models.Order, models.User], order *models.Order) (string, error) {
	return orders.ActionURL[admin.MarkAsShipped](ctx, order)
}

```

If an action needs no input, a notification may run it directly. Build the address with the resource's `RunURL`, and pass it to the button's `RunURL`. The resource must offer the action. For example, your team may ship an order as soon as it's paid:

```go title="payments/payments.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/admin"
	"shop/models"
)

// PaymentCleared tells the user that order is paid, with a button that
// ships it from orders, the panel's orders resource.
func PaymentCleared(ctx context.Context, orders *halogen.Resource[models.Order, models.User], order *models.Order) error {
	ship, err := orders.RunURL[admin.MarkAsShipped](ctx, order)
	if err != nil {
		return err
	}

	return halogen.NewNotification("Order #" + order.Number + " is paid").
		Status(schema.StatusSuccess).
		Actions(halogen.NewNotificationAction("Mark as shipped").Button().RunURL(ship).Close()).
		Send(ctx)
}

```

### Filling in a form from a link

If someone starts an order from a customer's page, you already know which customer to select. You may fill in that field on Create using `CreateURL`:

```go title="admin/links.go"

// NewOrderFor links to the order form, with customer chosen.
func NewOrderFor(ctx context.Context, orders *halogen.Resource[models.Order, models.User], customer *models.Customer) (string, error) {
	return orders.CreateURL(ctx, func(data *form.FormData[models.Order]) {
		data.Set(&data.Record().CustomerID, customer.ID)
	})
}

```

:::warning
Anyone who sees the link can read the values in it. Only add values that you are happy to share.
:::

Halogen validates the form when the user saves, whatever the link filled in.

## Registering routes

Register the panel with your application. Halogen uses `app.Bare` so it can run its own middleware:

```go title="bootstrap/app.go"
import (
	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"

	"halogenhq.dev/halogen/console"

	"shop/admin"
	"shop/database/migrations"
	"shop/database/seeders"
	"shop/models"
)

// Options returns Shop's application: PostgreSQL, MySQL, MariaDB or SQLite,
// as DATABASE_URL says, Halogen's commands for its users, the admin panel at
// /admin, and the tasks that its scheduler runs.
func Options() laravel.Options {
	return laravel.Options{
		Routes:     laravel.Routes{Health: "/up"},
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: migrations.All,
		Seeders:    seeders.All,
		Packages:   []laravel.Package{console.New[models.User](), admin.Panel()},
		Schedule:   Schedule,
	}
}

```

Don't wrap the panel in a second Inertia middleware. The two may disagree on the asset version, and every visit then fails.

To add a middleware of your own, use `Middleware` for all [panel routes](../panels/index.md), or `AuthMiddleware` for the routes behind the login. If guests may read a resource, the second one runs for them too, without a user.

You may set the panel's [language](../panels/languages.md) with `Locale`, or choose one for each request with `LocaleFunc`.

### Keeping links stable

Halogen makes a slug from the model's name, with the plural that Laravel's string helpers give. For example, `OrderItem` gives `order-items` and `HTTPLog` gives `http-logs`. If you rename the model, the address changes with it.

To keep an address, set the slug yourself. Use lowercase ASCII letters and digits joined by single hyphens. Halogen refuses a slug that another resource uses, or one it needs itself, such as `uploads` and `global-search`. To check the slug of a tenant, use `tenancy.IsReservedSlug`.

Set `Slug` on a [page](../panels/custom-pages.md) or cluster to keep its path. Use `URL` or `URLIn` for a schema page or dashboard, and `PageURL` or `PageURLIn` for a custom page. Set `Name` on the action definition and implement `Name` on the widget to keep their identifiers stable.

See the [route catalogue](../shared/routes.md) for account pages, assets, health checks, HTTP methods and throttles. In the [query string](../shared/records-and-queries.md), `page=2` opens the second page of a list. For a table on another page, use `table[page]=2`.

## Available methods

These methods name resources, build links and keep paths stable across the panel.

| Option | Method | Does |
|---|---|---|
| Labels | `ModelLabel`, `PluralModelLabel`, `NavigationLabel`, `Labels` | Name one record, the list and the sidebar item. |
| Path | `Slug` | Set a stable URL segment. |
| Groups | `NavigationGroups`, `NavigationGroup` | Order groups and choose one. |
| Placement | `NavigationParentItem`, `NavigationSort` | Nest or order items. |
| Icons | `NavigationIcon`, `NavigationActiveIcon` | Set the usual and active icons. |
| Visibility | `WithoutNavigation` | Keep the routes and hide the item. |
| Cluster | `Cluster` | Share a path and navigation. |
| Count | `NavigationBadgeFunc`, `ParentNavigationBadgeFunc`, `ScopedQuery` | Count records for the user or parent. |
| Title | `RecordTitleAttribute`, `RecordTitleFunc` | Use a column or compose a title. |
| Scope | `Scope`, `QueryFunc` | Load relationships or restrict a registration. |
| Headings | `PageHeadingFunc`, `RecordHeadingFunc` | Customize the title, heading, subheading and breadcrumb. |
| Configuration | `Clone`, `Table`, `WithoutCreatePage` | Vary the list and creation by registration. |
| Registration | `Resources` | Register the default and the alternative. |
| Registration links | `IndexURL`, `IndexURLIn` | Link to the queue. |
| Page | `IndexURL`, `CreateURL`, `ViewURL`, `EditURL` | Build a link to a resource page. |
| [Related records](record-pages.md#linking-to-the-related-records) | `RelationURL`, `RelationURLIn` | Link to a manager's page of a record. |
| Nested page | `Under` | Name the parent when you link to a nested page. |
| Other panel | `IndexURLIn`, `CreateURLIn`, `ViewURLIn`, `EditURLIn` | Choose the panel explicitly. |
| Action | `ActionURL`, `RunURL` | Open a modal or run an action from a notification. |
| Initial values | `CreateURL` | Fill in a field from the link. |
| Route key | `RouteKeyName` | Choose the value that identifies a record. |
| Tenant paths | `tenancy.IsReservedSlug` | Check whether a tenant may use a path. |
| Middleware | `Middleware`, `AuthMiddleware` | Run middleware on all routes or on those behind the login. |
| Language | `Locale`, `LocaleFunc` | Choose the language for the panel or request. |
| Page and cluster paths | `Slug` | Fix the path of a page or cluster. |
| Page links | `URL`, `URLIn`, `PageURL`, `PageURLIn` | Link to a schema or custom page. |
| Action and widget names | `Name` | Keep the same identifier through a rename. |
