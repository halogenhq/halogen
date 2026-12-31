# Actions

Write an action, choose where its button goes, customize how it looks and decide who may run it.

## Introduction

An action is a button that does one job, such as cancelling an order. You define how the action looks, who may run it and what it does.

For example, this action cancels an order after your team confirms:

```go title="admin/cancel_order.go" preview="A Cancel order confirmation for order 10265, a line on what cancelling does, and a red Cancel order button beside Cancel."
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// CancelOrder calls off an order that hasn't left the warehouse.
type CancelOrder struct{}

// Definition shows the action in red on the open orders, and asks the user
// to confirm.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconCircleX).
		Color(schema.ColorDanger).
		RequiresConfirmation().
		ModalDescription("The customer gets no parcel, and the order leaves the open tabs.").
		VisibleFunc(func(order *models.Order) bool { return order.Status.IsOpen() })
}

// Authorize lets those who may change the order cancel it.
func (CancelOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle cancels order.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " cancelled."), nil
}

```

It has three parts:

- `Definition` describes the button and its modal.
- `Authorize` asks your [policy](../users/authorization.md) whether the user may cancel this order.
- `Handle` changes the record and returns the message to show.

You may put the same action in a row and in a page's header. The same checks run in both places.

Halogen also comes with actions for [editing, deleting, copying and more](built-in-actions.md).

## Writing an action

You may [generate the action](../reference/commands.md) and its test:

```shell
laravel make:halogen-action CancelOrder --model Order
```

By default, the file goes in the `admin` package. Use `--dir` to choose another directory.

Add `--input` if the action has [fields to fill in](modals.md), or `--bulk` if it runs on [selected records](bulk-actions.md). For an action on a page, use `--page Reports` instead of `--model Order`.

An action without fields takes `struct{}` as its input.

### Adding the action to a resource

To show the action on every row, pass it to `RecordActions` on your resource. Use `action.NewRecordAction` for each action of your own and `action.NewActionGroup` for a menu:

```go title="admin/orders.go" preview="An order row with a truck button and an open menu offering Cancel order, Edit and Delete."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	"shop/models"
)

// Orders ships an order from its row, and cancels, edits or deletes it from
// the row's menu.
func Orders() *halogen.Resource[models.Order, models.User] {
	return orders().RecordActions(
		action.NewRecordAction(MarkAsShipped{}),
		action.NewActionGroup(
			action.NewRecordAction(CancelOrder{}), // [!code ++]
			action.NewEditAction(),
			action.NewDeleteAction(),
		),
	)
}

```

By default, a row has a menu with **Edit** and **Delete**. Your list replaces that menu, so add both again if you want to keep them.

## Choosing what an action runs on

Most actions run on one record. If yours doesn't, implement another interface:

| Runs on | In code | Button goes in |
|---|---|---|
| One record | `action.Record` | A row or the header of a record's page |
| Each selected record | `action.Bulk` | The [selection bar](bulk-actions.md) |
| All selected records at once | `action.BulkCollection` | The [selection bar](bulk-actions.md) |
| The resource as a whole | `action.Resource` | A list's header or toolbar |
| A page or dashboard | `action.Page` | The page's header |
| The signed-in user | `action.Panel` | The user menu |
| Values in an unsaved form | `action.Form` | [A form](../forms/form-actions.md) |

A form action runs on the server and changes the values on the page. If you only need to copy a value or fill one field from another, use `action.NewSetClientAction` or `action.NewCopyClientAction`, which runs in the browser. In both cases, your team still has to save the form. See [Form actions](../forms/form-actions.md) for examples.

### Running an action without a record

Some actions aren't about a single record. For example, an admin may cancel every order that waited too long for payment. Use a resource action for this:

```go title="admin/cancel_stale_orders.go" preview="A Cancel stale orders confirmation over the orders list, saying that pending orders placed more than 30 days ago are cancelled."
import (
	"context"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// CancelStaleOrders cancels the orders whose payment hasn't cleared in 30
// days.
type CancelStaleOrders struct{}

// Definition asks the admin to confirm what is cancelled.
func (CancelStaleOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Icon(schema.IconClock).
		RequiresConfirmation().
		ModalDescription("Pending orders placed more than 30 days ago are cancelled.")
}

// Authorize keeps the cleanup to admins.
func (CancelStaleOrders) Authorize(_ context.Context, user *models.User) error {
	if user.Role != models.RoleAdmin {
		return auth.Deny("Only an admin cancels orders in bulk.")
	}

	return nil
}

// Handle cancels every pending order older than the cutoff.
func (CancelStaleOrders) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	cutoff := date.Now(ctx).AddDate(0, 0, -30)
	count, err := model.Query[models.Order]().
		WhereEq("status", models.OrderStatusPending).
		WhereLt("placed_at", cutoff).
		Update(ctx, db.Values{"status": models.OrderStatusCancelled})
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("Cancelled %d stale orders.", count)), nil
}

```

Put it in the list's header or toolbar with `action.NewResourceAction`.

Halogen checks access once, before the action runs. If a user may only change some of the orders, narrow the query or check each order yourself.

### Adding an action to a page

You may add actions to the header of a [dashboard or page](../panels/custom-pages.md). Implement `action.Page` and pass it to `HeaderActions` with `action.NewPageAction`:

```go title="admin/dashboard.go"
import (
	"context"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ArchiveSoldOut takes the active products that sold out off the store.
type ArchiveSoldOut struct{}

// Definition asks the admin to confirm before the products leave the store.
func (ArchiveSoldOut) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Archive sold-out products").
		Icon(schema.IconArchive).
		RequiresConfirmation()
}

// Authorize keeps the catalog to admins.
func (ArchiveSoldOut) Authorize(_ context.Context, user *models.User) error {
	if user.Role != models.RoleAdmin {
		return auth.Deny("Only an admin changes the catalog.")
	}

	return nil
}

// Handle archives the active products with no units left.
func (ArchiveSoldOut) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	count, err := model.Query[models.Product]().
		WhereEq("status", models.ProductStatusActive).
		WhereEq("stock", 0).
		Update(ctx, db.Values{"status": models.ProductStatusArchived})
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("Archived %d products.", count)), nil
}

// ShopDashboard is the panel's home page, whose header archives the
// products that sold out.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		HeaderActions(action.NewPageAction(ArchiveSoldOut{})).
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

```

The user needs access to both the page and the action.

### Adding an action to the user menu

An action in the [user menu](../panels/navigation.md) runs for the person who is signed in. For example, you may let your team change their own name:

```go title="admin/change_my_name.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ChangeMyName changes the name of the logged-in user.
type ChangeMyName struct{}

// ChangeMyNameInput is what the action's modal collects.
type ChangeMyNameInput struct {
	Name string `json:"name"`
}

// Definition asks for the name in a modal.
func (ChangeMyName) Definition(d *action.Definition[struct{}, ChangeMyNameInput]) *action.Definition[struct{}, ChangeMyNameInput] {
	return d.Icon(schema.IconUserPen).
		Schema(func(input *ChangeMyNameInput) []form.Component {
			return []form.Component{form.NewTextInput(&input.Name).Required().MaxLength(255)}
		})
}

// Authorize lets every user change their own name.
func (ChangeMyName) Authorize(context.Context, *models.User) error {
	return nil
}

// Handle writes the name on user.
func (ChangeMyName) Handle(ctx context.Context, user *models.User, input ChangeMyNameInput) (*action.Result, error) {
	if err := model.Update(ctx, user, db.Values{"name": input.Name}); err != nil {
		return nil, err
	}

	return action.Success("Your name is changed."), nil
}

```

Then add `navigation.NewActionMenuItem(action.NewPanelAction(ChangeMyName{}))` to the panel's `UserMenuItems`.

## Placing actions

Each place on a resource has its own method. Calling one replaces the default list:

| Place | In code | By default |
|---|---|---|
| Each row | `RecordActions` | A menu with **Edit** and **Delete** |
| Toolbar and selection bar | `ToolbarActions` | **Delete** for the selection |
| Above the list | `IndexHeaderActions` | **Import** and **Export**, if you set them up and the toolbar doesn't have them |
| Create page | `CreateHeaderActions` | Nothing |
| Edit page | `EditHeaderActions` | **View** and **Delete**. **View** stays out if the record's [tabs](../resources/record-pages.md) lead there |
| View page | `ViewHeaderActions` | **Edit**, unless the record's tabs lead there |
| Dashboard or page | `HeaderActions` | Nothing |

The panel checks at startup that each action fits its place. If you call `WithoutEditPage`, the default row menu leaves out **Edit**.

You may list an action once in each place, counting the groups inside it. A [relation manager](../resources/managing-relationships.md) has lists of its own.

### Adding actions to a header

Four pages of a resource have a header. The list and the create page have no record, so their headers take resource actions and [links without a record](#list-header-links). The edit and view pages take actions that run on the open record:

```go title="admin/orders.go" preview="The page of order 10265 with a Mark as shipped button and a three-dot button in its header."

// OrdersWithHeaders gives each page of the orders the actions its header
// shows.
func OrdersWithHeaders() *halogen.Resource[models.Order, models.User] {
	return orders().
		IndexHeaderActions(action.NewResourceAction(CancelStaleOrders{})).
		CreateHeaderActions(ShippingRates()).
		EditHeaderActions(EditHeader()...).
		ViewHeaderActions(action.NewRecordAction(MarkAsShipped{}), action.NewEditAction())
}

// ShippingRates opens the carrier's prices.
func ShippingRates() *action.ResourceURLAction {
	return action.NewResourceURLAction("Shipping rates").
		Icon(schema.IconTruck).
		URLFunc(func(context.Context, *models.User) (string, error) {
			return "https://carrier.example/rates", nil
		})
}

// EditHeader ships or deletes the order whose edit page is open.
func EditHeader() []action.Item {
	return []action.Item{action.NewRecordAction(MarkAsShipped{}), action.NewDeleteAction()}
}

```

In a header, **Delete** is always in the menu behind the three dots.

### Grouping actions in a menu

If a row has many buttons, you may put the less common ones in a menu using an `action.NewActionGroup`. A group inside another becomes a section with its own label:

```go title="admin/orders.go" preview="An order row with a truck button and an open menu holding a Customer section with Open customer, then Edit and Delete."
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Orders ships an order from its row, beside a menu that opens its customer
// in customers, the panel's customers resource, and edits or deletes it.
func Orders(customers *halogen.Resource[models.Customer, models.User]) *halogen.Resource[models.Order, models.User] {
	openCustomer := action.NewURLAction[models.Order]("Open customer").
		Icon(schema.IconUser).
		URLFunc(func(ctx context.Context, order *models.Order) (string, error) {
			return customers.EditURL(ctx, &models.Customer{ID: order.CustomerID})
		})

	return orders().RecordActions(
		action.NewRecordAction(MarkAsShipped{}),
		action.NewActionGroup(
			action.NewActionGroup(openCustomer).Label("Customer"),
			action.NewEditAction(),
			action.NewDeleteAction(),
		),
	)
}

```

The same group works in a row, a toolbar and a page header.

By default, a menu opens from a button with three dots. You may give the group a `Label`, an `Icon` and a style such as `Button`:

```go title="admin/orders.go" preview="An order row with a Documents button and its open menu holding Packing slip and Resend confirmation."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrderDocuments gathers the order's documents under a button of their own.
func OrderDocuments() *halogen.Resource[models.Order, models.User] {
	return orders().RecordActions(
		action.NewActionGroup(
			action.NewRecordAction(DownloadPackingSlip{}),
			action.NewRecordAction(ResendConfirmation{}),
		).
			Label("Documents").
			Icon(schema.IconFiles).
			Button(),
	)
}

```

The menu opens below the button, aligned with its trailing edge. You may open it somewhere else using `DropdownPlacement`. If the menu is long, set its height in pixels using `MaxHeight` to make it scroll:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrderMenu opens a menu from the start of its button.
func OrderMenu() *halogen.Resource[models.Order, models.User] {
	return orders().RecordActions(
		action.NewActionGroup(
			action.NewRecordAction(DownloadPackingSlip{}),
			action.NewRecordAction(ResendConfirmation{}),
		).
			DropdownPlacement(schema.DropdownPlacementBottomStart).
			MaxHeight(240),
	)
}

```

The same methods work on a page. This dashboard has a **Catalog** menu with a **Stock** section:

```go title="admin/dashboard.go"

// ShopDashboard gathers the catalog's upkeep in one menu of its header.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		HeaderActions(
			action.NewActionGroup(
				action.NewPageAction(ArchiveSoldOut{}),
				action.NewActionGroup(action.NewPageAction(ReorderLowStock{})).Label("Stock"),
			).
				Label("Catalog").
				Icon(schema.IconStore).
				Button().
				Outlined().
				DropdownPlacement(schema.DropdownPlacementBottomStart),
		)
}

```

### Joining buttons together

If two buttons belong together, you may join them using `ButtonGroup`. A group inside it becomes a menu at the end:

```go title="admin/orders.go" preview="A Ship button joined to a three-dot button, whose open menu holds Packing slip and Resend confirmation."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	"shop/models"
)

// JoinedOrders joins the shipping button and the documents' menu.
func JoinedOrders() *halogen.Resource[models.Order, models.User] {
	return orders().RecordActions(
		action.NewActionGroup(
			action.NewRecordAction(MarkAsShipped{}).Label("Ship"),
			action.NewActionGroup(
				action.NewRecordAction(DownloadPackingSlip{}),
				action.NewRecordAction(ResendConfirmation{}),
			),
		).ButtonGroup(),
	)
}

```

### Showing different actions in each panel

If two panels show the same resource, they may need different actions. For example, the warehouse edits orders but shouldn't delete them. Register a separate resource value in the warehouse panel:

```go title="warehouse/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel is the warehouse's, whose packers ship and edit the orders, but don't
// delete them.
func Panel() *halogen.Panel[models.User] {
	orders := admin.Orders().RecordActions(
		action.NewRecordAction(admin.MarkAsShipped{}),
		action.NewEditAction(),
	)

	return halogen.NewPanel("warehouse", policies.ViewPanel).
		Renderer(react.New()).
		Resources(orders, admin.Customers())
}

```

:::warning
Leaving out a button doesn't protect the record. Your [policy](../users/authorization.md) decides who may edit or delete it.
:::

## Customizing the button

By default, an action's label comes from its name, so `CancelOrder` becomes "Cancel order". You may change the text using `Label`, the icon using `Icon` and the color using `Color`:

```go title="admin/orders.go" preview="Order 10265 with a solid green Ship button that has a parcel icon."
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
)

// Ship ships an order from a green button.
func Ship() action.Item {
	return action.NewRecordAction(MarkAsShipped{}).
		Label("Ship").
		Icon(schema.IconPackageCheck).
		Color(schema.ColorSuccess)
}

```

If you call these methods in the action's definition, they apply everywhere. Call them on the listed action to change one place.

A page's header fills one button with color, so your team sees the main action first. It's the first action that has a color and isn't outlined, and it takes the panel's primary color. The others there stay neutral, except that `danger` stays red. This action is last on every page of a record. On the create and edit pages it has an outline, since **Save** is the filled button there. In a row, a toolbar or a modal, each button has the color you chose.

### Naming what it did

When someone runs this action, the [activity log](../resources/activity-log.md) says "Ran Cancel order". You may give it better words, such as "Cancelled the order", using `PastLabel` in the definition.

### Choosing a style

An action may look like a `Button`, a `Link`, an `IconButton` or a `Badge`. An icon button shows its label when someone points at it. You may show something more helpful using `Tooltip`:

```go title="admin/orders.go" preview="Order 10265 with a Ship button, a Resend link, a download icon and an Open customer badge."
import "halogenhq.dev/halogen/action"

// HeaderActions shows each action of the order's View page in its own style.
func HeaderActions() []action.Item {
	return []action.Item{
		action.NewRecordAction(MarkAsShipped{}).Label("Ship").Button(),
		action.NewRecordAction(ResendConfirmation{}).Label("Resend").Link(),
		action.NewRecordAction(DownloadPackingSlip{}).
			IconButton().
			Tooltip("Download the packing slip as CSV"),
		OpenCustomer().Badge(),
	}
}

```

If the header has no room for all of its actions, the rest go into a menu. On a phone, a list keeps its main action beside the title. A record's actions move to a bar at the bottom of the screen, with the main one as a button and the rest in a menu. On the edit page, that menu is beside **Save**.

### Changing the size and icon position

By default, a button is medium in a header or toolbar, and small in a row or the selection bar. You may change this using `Size`, and draw a border using `Outlined`. To move the icon after the label, use `IconPosition`:

```go title="admin/orders.go" preview="Order 10265 with a very small outlined Mark as shipped button whose truck comes after the label."
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
)

// CompactShip ships an order from a small outlined button.
func CompactShip() action.Item {
	return action.NewRecordAction(MarkAsShipped{}).
		Button().
		Outlined().
		Size(schema.ActionSizeXS).
		IconPosition(schema.IconPositionAfter)
}

```

### Hiding the label on a narrow list

On a narrow list, an action with an icon hides its label to save room. By default, this happens below the width `4xl`. You may choose another width using `LabeledFrom`:

```go title="admin/orders.go" preview="A Mark as shipped button with its label in an order row."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// NarrowOrders shows the truck alone where the label has no room.
func NarrowOrders() *halogen.Resource[models.Order, models.User] {
	return orders().RecordActions(
		action.NewRecordAction(MarkAsShipped{}).
			Button().
			LabeledFrom(schema.ContainerSizeMD),
	)
}

```

An action without an icon keeps its label. But if the table would scroll sideways, rows show icons alone, and an action without one moves into the row's menu.

### Adding a badge

You may show a short note or a number inside the button using `CountBadge`:

```go title="admin/orders.go" preview="Order 10265 with a Mark as shipped button that carries a blue Beta badge."
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
)

// BetaShip marks the action as a beta.
func BetaShip() action.Item {
	return action.NewRecordAction(MarkAsShipped{}).
		CountBadge(schema.NavigationBadge{Label: "Beta", Color: schema.ColorInfo})
}

```

If an action has no record, its badge may count something. Use `CountBadgeFunc`, which runs after the page loads, so a slow query doesn't hold the page up. This link shows how many products are still drafts:

```go title="admin/products.go"
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
	"shop/policies"
)

// Drafts opens products, the panel's products resource, filtered to the
// drafts, with how many there are.
func Drafts(products *halogen.Resource[models.Product, models.User]) *action.ResourceURLAction {
	return action.NewResourceURLAction("Drafts").
		Icon(schema.IconPencil).
		Badge().
		Color(schema.ColorGray).
		URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
			return widgets.NewListURL(products).
				Filter(func(p *models.Product) *models.ProductStatus { return &p.Status }, "draft").
				URL(ctx)
		}).
		VisibleFor(policies.CreateProduct).
		CountBadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
			query, err := products.ScopedQuery(ctx)
			if err != nil {
				return nil, err
			}
			drafts, err := query.Where("status", "=", models.ProductStatusDraft).Count(ctx)
			if err != nil || drafts == 0 {
				return nil, err
			}
			return &schema.NavigationBadge{Label: strconv.Itoa(drafts)}, nil
		})
}

// WithDrafts gives products the drafts' link in its list's header.
func WithDrafts(products *halogen.Resource[models.Product, models.User]) *halogen.Resource[models.Product, models.User] {
	return products.IndexHeaderActions(Drafts(products))
}

```

Return `nil` to show the fixed badge, or none if there isn't one. Start the count with `ScopedQuery` so it only includes products the user can reach. If the function fails, the button shows the same as without a count, and Laravel reports the error.

The function receives the user, so its user type must be the one your resource or page has. The panel won't start with another type. An action you [add to every resource from the panel](../resources/listing-records.md#extend-several-lists) can't count this way. Give it a fixed `CountBadge` instead.

### Changing the button for each record

An action on a record may read it to choose how the button looks. For example, the button may say **Feature** or **Unfeature** depending on the product. Use `LabelFunc`, `IconFunc` and `ColorFunc`, and `BadgeFunc` for a badge:

```go title="admin/toggle_featured.go"

// Definition says what the action does to each product.
func (ToggleFeatured) Definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.
		LabelFunc(func(_ context.Context, product *models.Product) string {
			if product.Featured {
				return "Unfeature"
			}
			return "Feature"
		}).
		IconFunc(func(product *models.Product) schema.Icon {
			if product.Featured {
				return schema.IconStarOff
			}
			return schema.IconStar
		}).
		ColorFunc(func(product *models.Product) schema.Color {
			if product.Featured {
				return schema.ColorGray
			}
			return schema.ColorWarning
		}).
		BadgeFunc(func(_ context.Context, product *models.Product) *schema.NavigationBadge {
			if product.Stock > 0 {
				return nil
			}
			return &schema.NavigationBadge{Label: "Sold out"}
		})
}

```

If the badge function returns `nil`, the button shows its fixed badge, or none if there isn't one.

## Adding a keyboard shortcut

If your team runs an action all day, you may give it a shortcut using `KeyBindings`. This one ships the order with `Ctrl+Shift+S`, or `⌘⇧S` on a Mac:

```go title="admin/mark_as_shipped.go"

// Definition ships the order when the user presses Ctrl+Shift+S, or ⌘⇧S.
func (MarkAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).
		KeyBindings(action.NewKeyBinding(action.KeyS).Primary().Shift())
}

```

The shortcut works in a page's header and on the focused row of a list, but not on selected records. See [the command palette](../panels/command-palette.md#key-bindings) for the keys you may use and the ones Halogen keeps.

## Hiding and disabling an action

To show an action only when it makes sense, use `VisibleFunc`, as **Cancel order** does for open orders. To keep the button in view but stop anyone from pressing it, use `DisabledFunc`. Here an archived product can't receive stock, and the tooltip says why:

```go title="admin/restock.go"

// Restock receives a carton of ten units.
type Restock struct{}

// Definition explains why a product cannot receive stock.
func (Restock) Definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.Label("Receive ten units").Icon(schema.IconPackagePlus).AuthorizationTooltip().
		DisabledFunc(func(p *models.Product) bool { return p.Status == models.ProductStatusArchived }).
		Tooltip("An archived product takes no stock.")
}

// Authorize returns the catalog policy's denial to the trigger.
func (Restock) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

```

The server checks both again when the action runs. An action without a record passes `*struct{}` to these functions.

### Explaining who may run it

By default, an action disappears when `Authorize` denies it. You may explain the denial instead:

- `AuthorizationTooltip` disables the button and shows the reason in a tooltip.
- `AuthorizationNotification` keeps the button and shows the reason in a toast when someone presses it.

Both show the message that your policy returns. If it returns none, the action stays hidden unless you set `AuthorizationMessage`. The check in this example only answers yes or no, so the action brings its own message:

```go title="admin/archive_order.go"

// Definition tells a user who may not archive the order whom to ask.
func (ArchiveOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.AuthorizationNotification().
		AuthorizationMessage("Ask an admin to archive this order.")
}

// Authorize refuses without a message of its own.
func (ArchiveOrder) Authorize(_ context.Context, user *models.User, _ *models.Order) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

```

## Linking to another page

If a button only opens a page, you don't need a handler. Give a `action.NewURLAction` a label, and build its address from the record using `URLFunc`. Add it to a row, a menu or a record's header like any other action:

```go title="admin/customers.go" preview="A customer row with an envelope button and an open menu offering New order, Edit and Delete."
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Email writes to the customer.
func Email() *action.URLAction[models.Customer] {
	return action.NewURLAction[models.Customer]("Email").
		Icon(schema.IconMail).
		URLFunc(func(_ context.Context, customer *models.Customer) (string, error) {
			return "mailto:" + customer.Email, nil
		})
}

// NewOrder starts an order for the customer in orders, the panel's orders
// resource, shipping to the customer's country.
func NewOrder(orders *halogen.Resource[models.Order, models.User]) *action.URLAction[models.Customer] {
	return action.NewURLAction[models.Customer]("New order").
		Icon(schema.IconShoppingCart).
		URLFunc(func(ctx context.Context, customer *models.Customer) (string, error) {
			return orders.CreateURL(ctx, func(data *form.FormData[models.Order]) {
				data.Set(&data.Record().CustomerID, customer.ID)
				data.Set(&data.Record().ShippingCountry, customer.Country)
			})
		})
}

// Customers offers each customer's email beside the menu that starts their
// next order, edits or deletes them.
func Customers(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.Customer, models.User] {
	return customers().RecordActions(
		Email(),
		action.NewActionGroup(NewOrder(orders), action.NewEditAction(), action.NewDeleteAction()),
	)
}

```

You may link to a relative path or an address that starts with `http`, `https`, `mailto` or `tel`. If you return an empty string or any other scheme, the link hides. The panel won't start if you forget `URLFunc`.

See [resource links](../resources/labels-and-urls.md#linking) for the address of a list, a record or a [form that's already filled in](../resources/labels-and-urls.md#prefill).

### Opening the link in a tab

To keep the panel open, use `OpenURLInNewTab`. You may also show the link for some records only using `VisibleFunc`:

```go title="admin/orders.go"
import (
	"context"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TrackParcel opens the carrier's page for a shipped order.
func TrackParcel() *action.URLAction[models.Order] {
	return action.NewURLAction[models.Order]("Track parcel").
		Icon(schema.IconMapPin).
		URLFunc(func(_ context.Context, order *models.Order) (string, error) {
			return "https://carrier.example/track/" + order.Number, nil
		}).
		VisibleFunc(func(order *models.Order) bool { return order.Status == models.OrderStatusShipped }).
		OpenURLInNewTab()
}

```

### Checking a policy before showing a link

Halogen doesn't check where a link leads. The page it opens does that. If you want to hide the link from someone who can't open that page, pass the policy's check to `VisibleFor`:

```go title="admin/categories.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// AddProduct starts a product on the category in products, the panel's
// products resource, for the users who may create one.
func AddProduct(products *halogen.Resource[models.Product, models.User]) *action.URLAction[models.Category] {
	return action.NewURLAction[models.Category]("Add product").
		Icon(schema.IconPlus).
		URLFunc(func(ctx context.Context, category *models.Category) (string, error) {
			return products.CreateURL(ctx, func(data *form.FormData[models.Product]) {
				data.Set(&data.Record().CategoryID, category.ID)
			})
		}).
		VisibleFor(policies.CreateProduct)
}

```

### Linking from a list's header

The header of a list or a create page has no record, so use `action.NewResourceURLAction`. The **Drafts** link in [Adding a badge](#adding-a-badge) does this to open the products list with a filter already set.

### Adding a link beside a value

You may also put a link at the end of a value on a View page using `SuffixURLAction`:

```go title="admin/customers.go"
return entries.NewTextEntry(&c.Email).SuffixURLAction(Email())
```

## Sharing an action between resources

If two resources share the same model and user type, both may list the same action:

```go title="admin/cancel_order.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// CancelOrder calls off an order that hasn't left the warehouse, from any
// resource of the orders.
type CancelOrder struct{}

// Definition shows the action on the open orders.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.VisibleFunc(func(order *models.Order) bool { return order.Status.IsOpen() })
}

// Authorize lets those who may change the order cancel it.
func (CancelOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle cancels order.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}

	return action.Success("Order cancelled."), nil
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

If you turn on `DatabaseTransactions` for the panel, Halogen also locks the record and checks access once more before your handler. Return an error to undo everything the handler wrote.

### Calling another service

A call to a payment provider or carrier can take seconds. Inside a transaction, the record stays locked all that time, and a rollback can't undo what the service did.

Use `WithoutDatabaseTransactions` to run the handler outside a transaction:

```go title="admin/book_pickup.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// BookPickup asks the carrier to collect an order.
type BookPickup struct{}

// Definition keeps the carrier's call out of a database transaction.
func (BookPickup) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.WithoutDatabaseTransactions()
}

// Authorize lets the team book a pickup for an open order.
func (BookPickup) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle writes the carrier's reference on the order.
func (BookPickup) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	// The carrier may take seconds to answer.
	reference, err := bookPickup(ctx, order)
	if err != nil {
		return nil, err
	}
	if err := model.Update(ctx, order, db.Values{
		"status": models.OrderStatusProcessing,
		"notes":  "Pickup " + reference,
	}); err != nil {
		return nil, err
	}

	return action.Success("Pickup booked."), nil
}

```

The record isn't locked, before or while the handler runs. If several writes belong together, wrap those in `db.Transaction`.

You can't use this method with [atomic bulk actions](bulk-actions.md), form actions, resource actions without a record or the built-in actions.

## Keeping an action's address

Each action has an ID that appears in its address. By default, `MarkAsShipped` becomes `mark-as-shipped`. If you rename the type, that address changes too. To keep the old ID, pass it to `Name` in the definition:

```go title="admin/ship_order.go"

// ShipOrder hands an open order to the carrier, under the ID mark-as-shipped
// in place of the ship-order that its type's name gives.
type ShipOrder struct{}

// Definition names the action.
func (ShipOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Name("mark-as-shipped").Icon(schema.IconTruck)
}

```

Use lowercase letters, digits and hyphens. The panel won't start with an invalid ID. A link takes its ID from its label.

## Testing an action

You may run an action in a test as one of your users. This test ships an order and checks the message:

```go title="tests/mark_as_shipped_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestStaffShipAnOpenOrder(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)

	halogentest.CallAction(client.ActingAs(&staff).From("/admin/orders").Client, "/admin/orders/"+order.Number, "mark-as-shipped", nil).
		AssertFlash("toasts.0.title", "Order #"+order.Number+" shipped.").
		AssertFlash("toasts.0.status", "success")
}

```

See [Testing actions](../testing/actions-and-accounts.md) for input, denials and selections.

## Available methods

This table lists the methods on this page. An action also has methods for its [modal](modals.md), its [result](results-and-undo.md), a [selection](bulk-actions.md) and the [queue](queued-actions.md).

| Option | Method | Does |
|---|---|---|
| Text and color | `Label`, `Icon`, `Color` | Name the button and set its icon and color. |
| Activity | `PastLabel` | Say in the activity log what a run did. |
| Per record | `LabelFunc`, `IconFunc`, `ColorFunc`, `BadgeFunc` | Read the text, icon, color or badge from the record. |
| Style | `Button`, `Link`, `IconButton`, `Badge` | Choose how the action looks. |
| Border and size | `Outlined`, `Size` | Draw a border or change the size. |
| Icon position | `IconPosition` | Put the icon before or after the label. |
| Narrow lists | `LabeledFrom` | Choose the width from which the label shows. |
| Badge | `CountBadge`, `CountBadgeFunc` | Show a fixed badge, or load one after the page. |
| Hint | `Tooltip` | Explain the button when someone points at it. |
| Shortcut | `KeyBindings` | Run the action from the keyboard. |
| Visibility | `VisibleFunc`, `DisabledFunc` | Hide or disable the action. |
| Denials | `AuthorizationTooltip`, `AuthorizationNotification`, `AuthorizationMessage` | Explain why the user may not run it. |
| Transactions | `WithoutDatabaseTransactions` | Run the handler outside a transaction. |
| ID | `Name` | Keep the action's address when you rename the type. |
| Adding | `NewRecordAction`, `NewResourceAction`, `NewPageAction`, `NewPanelAction` | List an action in one place. |

| Group | `NewActionGroup` | Put actions in a menu or a section. |
| Joined buttons | `ButtonGroup` | Join a group's buttons. |
| Menu | `DropdownPlacement`, `MaxHeight` | Choose where a menu opens and how tall it is. |
| Record link | `NewURLAction`, `URLFunc` | Open an address built from the record. |
| List link | `NewResourceURLAction` | Open an address from a list's header. |
| Link options | `VisibleFor`, `OpenURLInNewTab` | Check a policy first or open another tab. |
| Link beside a value | `SuffixURLAction` | Put a link at the end of an entry. |
