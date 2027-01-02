# Custom Pages

Build a settings page from fields, tables and widgets, or draw a page of your own.

## Introduction

Not every page is a list of records. A page may hold a form, a table or a report, such as the settings of a store. You build it from the same fields, tables and widgets as a resource, so you don't write any frontend code.

This command creates a page with a form:

```bash
laravel make:halogen-page Settings --form
```

If the page only shows values, use `--read-only` instead of `--form`. To create it in another panel, add `--dir warehouse`.

In our store, everyone on the team may read the settings, and admins may change them:

```go title="admin/settings.go" preview="A settings form with a Store section holding a store name and a support email, and a Shipping section holding a dollar amount."
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// StoreSettings is what the Settings page edits of the store's settings.
type StoreSettings struct {
	StoreName             string           `json:"store_name"`
	SupportEmail          string           `json:"support_email"`
	FreeShippingThreshold *numeric.Decimal `json:"free_shipping_threshold"`
}

// SettingsPage is the store's settings, which the whole team reads and an
// admin changes.
func SettingsPage() *halogen.Page[StoreSettings, models.User] {
	return halogen.NewPage[StoreSettings]("Settings", policies.ViewPanel).
		NavigationIcon(schema.IconSettings).
		Form(func(s *StoreSettings) *form.Form {
			return form.New(
				form.NewSection("Store").Aside().Schema(
					form.NewTextInput(&s.StoreName).Required().MaxLength(100),
					form.NewTextInput(&s.SupportEmail).Email().Required(),
				),
				form.NewSection("Shipping").Aside().Schema(
					form.NewTextInput(&s.FreeShippingThreshold).
						Label("Free shipping from").
						Prefix("$").
						MinValue(0).
						HelperText("Leave it empty when shipping is never free."),
				),
			)
		}).
		MountFunc(func(ctx context.Context, _ *models.User) (*StoreSettings, error) {
			setting, err := models.CurrentSetting(ctx)
			if err != nil {
				return nil, err
			}

			return &StoreSettings{
				StoreName:             setting.StoreName,
				SupportEmail:          setting.SupportEmail,
				FreeShippingThreshold: setting.FreeShippingThreshold,
			}, nil
		}).
		SubmitFor(policies.UpdateSettings).
		SubmitFunc(func(ctx context.Context, _ *models.User, settings StoreSettings) (*halogen.Notification, error) {
			setting, err := models.CurrentSetting(ctx)
			if err != nil {
				return nil, err
			}

			return nil, model.Update(ctx, setting, db.Values{
				"store_name":              settings.StoreName,
				"support_email":           settings.SupportEmail,
				"free_shipping_threshold": settings.FreeShippingThreshold,
			})
		})
}

```

Register the page on the panel with `Pages`. It gets an address and an item in the sidebar, both named after the page.

For settings that your code reads in one call, use the [Settings plugin](https://halogenhq.dev/plugins/settings). It saves them in one table, and your team edits each group on a page.

To scan a barcode into a field, or to open a record by its code, use the [Barcodes plugin](https://halogenhq.dev/plugins/barcodes). It also prints labels.

If you need something that fields can't do, such as shipping an order with one scan, you may [draw the page yourself](#custom-pages).

## Building the form

The form belongs to a struct of your own, with one member for each field. The page works in three steps:

1. `Form` lists the fields. You may use every [field and layout](../forms/index.md) that a resource has.
2. `MountFunc` returns the values that the form starts with. Without it, the fields start with their defaults.
3. `SubmitFunc` receives the values once they are valid, and saves them.

Without `SubmitFunc`, the form is read-only and has no button.

After a save, the user sees "Saved" and stays on the page. You may show another message by returning a [notification](notifications.md). If you return an error that is meant for the user, such as a `409` with a message, they see that message and keep what they typed.

### Leading to another page after a save

You may send the user to another page once they have saved. Return its address from `RedirectFunc`, which receives the user and the submitted values. In this example, they go to the list of products:

```go title="admin/receive_stock.go"
RedirectFunc(func(ctx context.Context, _ *models.User, _ Arrival) (string, error) {
	return products.IndexURL(ctx)
})
```

### Choosing related records and checking unique values

A page isn't tied to a model, so Halogen can't tell which table a field belongs to. For a value that must be unique, name the column using `UniqueIn`. For a [relationship select](../forms/relationship-select.md), name the relationship and the column to show:

```go title="admin/receive_stock.go"
import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/numeric"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Arrival is a product that arrives at the warehouse.
type Arrival struct {
	Name       string          `json:"name"`
	SKU        string          `json:"sku" db:"sku"`
	CategoryID int64           `json:"category_id"`
	Price      numeric.Decimal `json:"price"`

	Category *models.Category `json:"category,omitzero" model:"belongs_to"`
}

// ReceiveStockPage enters an arrival in the catalog.
func ReceiveStockPage() *halogen.Page[Arrival, models.User] {
	return halogen.NewPage[Arrival]("Receive stock", policies.CreateProduct).
		NavigationIcon(schema.IconPackagePlus).
		Form(func(a *Arrival) *form.Form {
			return form.New(
				form.NewTextInput(&a.Name).Required().MaxLength(255),
				form.NewTextInput(&a.SKU).
					Label("SKU").
					Required().
					MaxLength(32).
					UniqueIn(func(p *models.Product) *string { return &p.SKU }),
				form.NewSelect(&a.CategoryID).Relationship(&a.Category, &a.Category.Name).Required(),
				form.NewTextInput(&a.Price).Prefix("$").Required().MinValue(0),
			)
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, arrival Arrival) (*halogen.Notification, error) {
			product := models.Product{
				CategoryID: arrival.CategoryID,
				Name:       arrival.Name,
				Slug:       str.Slug(arrival.Name),
				SKU:        arrival.SKU,
				Price:      arrival.Price,
			}
			if err := model.Create(ctx, &product); err != nil {
				return nil, err
			}

			return halogen.NewNotification("Product received.").Status(schema.StatusSuccess), nil
		})
}

```

The panel must have a resource for the related records, categories in this case. If only some rows count for the unique check, use `UniqueInWhere`.

You may search in such a select. You can't create or edit an option from it, or choose from a table, because `CreateOptionForm`, `EditOptionForm` and `TableSelect` don't work on a page.

## Choosing who may open and save

The access rule you pass to `NewPage` decides who may open the page. Users it refuses don't see the item in the sidebar, and get a `403` response if they open the address.

By default, everyone who may open the page may also save it. To limit that, use `SubmitFor`, as the settings page above does. Other users then see the values without being able to change them, with your message above the form. Halogen checks the rule again when the form is sent.

Halogen names the access rule after your function when it [lists the panel's abilities](../users/authorization.md). You may give it another name with `AccessAbility`.

## Saving safely

### Noticing changes by someone else

Two admins may have the settings open at the same time. By default, the last one to save wins. To avoid that, return a value that changes with every save from `VersionFunc`, such as the time of the last update:

```go title="admin/settings.go"
VersionFunc(func(ctx context.Context, _ *models.User) (string, error) {
	setting, err := model.Query[models.Setting]().LockForUpdate().First(ctx)
	if db.IsNotFound(err) {
		return "", nil
	}
	if err != nil {
		return "", err
	}

	return setting.UpdatedAt.UTC().Format(time.RFC3339Nano), nil
})
```

If someone else saved in the meantime, Halogen writes nothing. The form takes over the other person's changes and asks the user to choose where both changed the same field.

Halogen reads the version again inside a database transaction. Lock the row there, as this example does, so that a second save waits for the first.

If you want every save on the panel to run in a transaction, turn on [database transactions](../reference/panel-methods.md).

### Keeping loading and saving together

If a page has a lot of code for loading and saving, you may move that code into a store. The page then only says what users see.

Our store takes payments with a secret key, so the database keeps it encrypted:

```go title="models/setting.go"

// Setting is the store's settings: the one row that the Settings page edits.
type Setting struct {
	model.Model

	ID                    int64            `json:"id"`
	StoreName             string           `json:"store_name"`
	SupportEmail          string           `json:"support_email"`
	FreeShippingThreshold *numeric.Decimal `json:"free_shipping_threshold"`
	// PaymentGatewayKey is the key that the store takes payments with, which
	// the database stores encrypted.
	PaymentGatewayKey *crypt.Encrypted[string] `json:"-"`
	CreatedAt         time.Time                `json:"created_at"`
	UpdatedAt         time.Time                `json:"updated_at"`
}

```

A store is a `halogen.PageStore` with three methods:

- `Mount` returns the values that the form starts with, or `nil` for the defaults.
- `Version` returns a value that changes with every save. Return an empty text if the last save may win.
- `Save` receives the valid values and writes them.

The page uses the store with `Store`:

```go title="admin/settings.go"

// StoreSettings is what the Settings page edits of the store's settings.
type StoreSettings struct {
	StoreName         string       `json:"store_name"`
	SupportEmail      string       `json:"support_email"`
	PaymentGatewayKey *form.Secret `json:"payment_gateway_key"`
}

// SettingsStore is where the Settings page reads the store's settings and
// saves them.
type SettingsStore struct{}

// Mount reads the settings, with the gateway's key decrypted.
func (SettingsStore) Mount(ctx context.Context, _ *models.User) (*StoreSettings, error) {
	setting, err := models.CurrentSetting(ctx)
	if err != nil {
		return nil, err
	}
	settings := &StoreSettings{StoreName: setting.StoreName, SupportEmail: setting.SupportEmail}
	if setting.PaymentGatewayKey != nil {
		settings.PaymentGatewayKey = new(form.NewSecret(setting.PaymentGatewayKey.Value))
	}

	return settings, nil
}

// Version reads the time of the settings' last change, with their row
// locked.
func (SettingsStore) Version(ctx context.Context, _ *models.User) (string, error) {
	setting, err := model.Query[models.Setting]().LockForUpdate().First(ctx)
	if db.IsNotFound(err) {
		return "", nil
	}
	if err != nil {
		return "", err
	}

	return setting.UpdatedAt.UTC().Format(time.RFC3339Nano), nil
}

// Save writes the settings, whose key the model's column encrypts.
func (SettingsStore) Save(ctx context.Context, _ *models.User, settings StoreSettings) error {
	setting, err := models.CurrentSetting(ctx)
	if err != nil {
		return err
	}
	values := db.Values{"store_name": settings.StoreName, "support_email": settings.SupportEmail}
	if settings.PaymentGatewayKey != nil {
		values["payment_gateway_key"] = settings.PaymentGatewayKey.Expose()
	}

	return model.Update(ctx, setting, values)
}

// SettingsPage is the store's settings, which the whole team reads and an
// admin changes, through SettingsStore.
func SettingsPage() *halogen.Page[StoreSettings, models.User] {
	return halogen.NewPage[StoreSettings]("Settings", policies.ViewPanel).
		NavigationIcon(schema.IconSettings).
		Form(func(s *StoreSettings) *form.Form {
			return form.New(
				form.NewTextInput(&s.StoreName).Required().MaxLength(100),
				form.NewTextInput(&s.SupportEmail).Email().Required(),
				form.NewTextInput(&s.PaymentGatewayKey).
					Label("Payment gateway key").
					HelperText("Leave it blank to keep the current key."),
			)
		}).
		SubmitFor(policies.UpdateSettings).
		Store(SettingsStore{})
}

```

A `form.Secret` is never sent to the browser. The field is empty when the form opens, and leaving it empty keeps the current key. Call `Expose` only where you write the value.

A page with a store can't have its own `MountFunc`, `VersionFunc` or `SubmitFunc`.

## Adding a table

A page may show a list below its form. In this example, the page has no form at all, and lists the products that are running out:

```go title="admin/low_stock.go"
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
	"shop/policies"
)

// LowStock is the products with fewer than ten units left, the lowest
// first.
type LowStock struct{}

// Heading returns the table's heading.
func (LowStock) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Products to reorder"
}

// Content returns the products' table.
func (LowStock) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.TableWidget[models.Product], error) {
	return widgets.NewTableWidget[models.Product]().
		Columns(func(p *models.Product) []any { return []any{&p.Name, &p.Stock} }).
		Scope(func(products *model.Builder[models.Product]) *model.Builder[models.Product] {
			return products.WhereLt("stock", 10)
		}).
		DefaultSort(func(p *models.Product) *int { return &p.Stock }, table.SortDirectionAsc), nil
}

// LowStockPage is the report of what to reorder.
func LowStockPage() *halogen.Page[struct{}, models.User] {
	return halogen.NewPage[struct{}]("Low stock", policies.ViewAnyProducts).
		NavigationIcon(schema.IconPackageMinus).
		NavigationGroup("Catalog").
		FooterWidgets(widgets.New(LowStock{}))
}

```

The page shows the table of the product resource as a widget below the form. You may choose the `Columns`, narrow the records with `Scope` and set a `DefaultSort`. The rows have no actions unless you turn them on with `RecordActions`. Users who may not list products don't see it.

If your rows come from another service, pass a [custom data source](../tables/custom-data.md) to the page's `Table` method.

## Adding widgets

You may show [widgets](../widgets/index.md) above and below the content using `HeaderWidgets` and `FooterWidgets`:

```go title="admin/settings.go"
HeaderWidgets(widgets.New(shopwidgets.ShopOverview{})).
FooterWidgets(widgets.New(shopwidgets.OrdersByStatus{}))
```

## Adding buttons to the header

You may put [actions](../actions/index.md) beside the title using `HeaderActions`. An action has its own access rule. Here, only admins may clear the cache, and they confirm it first:

```go title="admin/settings.go"
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/cache"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// StoreSettings is what the Settings page shows of the store's settings.
type StoreSettings struct {
	StoreName string `json:"store_name"`
}

// SettingsPage is the store's settings, whose header clears the cache.
func SettingsPage() *halogen.Page[StoreSettings, models.User] {
	return halogen.NewPage[StoreSettings]("Settings", policies.ViewPanel).
		NavigationIcon(schema.IconSettings).
		Form(func(s *StoreSettings) *form.Form {
			return form.New(
				form.NewSection("Store").Schema(form.NewTextInput(&s.StoreName).Required()),
			)
		}).
		HeaderActions(action.NewPageAction(ClearCache{}))
}

// ClearCache clears every value in the store's cache, so that the next
// requests read afresh.
type ClearCache struct{}

// Definition asks the admin to confirm before the cache is cleared.
func (ClearCache) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Clear the cache").
		Icon(schema.IconRefreshCw).
		RequiresConfirmation()
}

// Authorize keeps the cache to admins.
func (ClearCache) Authorize(_ context.Context, user *models.User) error {
	if user.Role != models.RoleAdmin {
		return auth.Deny("Only an admin clears the cache.")
	}

	return nil
}

// Handle clears the cache.
func (ClearCache) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := cache.Flush(ctx); err != nil {
		return nil, err
	}

	return action.Success("The cache was cleared."), nil
}

```

## Changing the texts

Three texts of the page may depend on the user and on the loaded values:

- `HeadingFunc` replaces the title at the top of the page, which is otherwise the page's title.
- `SubheadingFunc` adds a line below it.
- `SubmitLabelFunc` changes the button, which otherwise says "Save changes".

In this example, the title has the name of the store, and staff see whom to ask:

```go title="admin/settings.go"
HeadingFunc(func(_ context.Context, _ *models.User, settings *shop.StoreSettings) string {
	if settings == nil {
		return "Settings"
	}

	return settings.StoreName + " settings"
}).
SubheadingFunc(func(_ context.Context, user *models.User, _ *shop.StoreSettings) string {
	if user.Role == models.RoleAdmin {
		return ""
	}

	return "Ask an admin to change these."
}).
SubmitLabelFunc(func(context.Context, *models.User, *shop.StoreSettings) string {
	return "Save the settings"
})
```

If a text is always the same, use `Subheading` and `SubmitLabel` instead.

## Changing the address, item and width

You may set the address of the page, how its sidebar item looks and how wide it is:

```go title="admin/settings.go"
Slug("store").
MaxContentWidth(schema.Width3XL).
NavigationLabel("Store").
NavigationIcon(schema.IconStore).
NavigationGroup("Catalog").
NavigationSort(9).
WithoutActivityLog()
```

These options work as they do for a resource. The [navigation page](navigation.md) explains groups, [clusters](navigation.md#clusters), counts and hiding an item. The [appearance page](appearance.md#layout) explains widths.

A count on the item comes from `NavigationBadgeFunc`. If the page belongs to a plugin, `Placement` puts it where the application chose.

If your panel keeps an [activity log](../resources/activity-log.md), it records each save that changes a field. To leave the page out, use `WithoutActivityLog`.

If your panel is for paying tenants, you may keep the page for those with a [subscription](../users/tenant-domains-and-billing.md). Use `RequiresTenantSubscription`. Use `WithoutTenantSubscription` to open a page to everyone in a panel that requires one.

Your team may also [discuss a page](collaboration.md#discussions).

## Drawing the page yourself

If fields aren't enough, you may write the page as a component of your own, in the framework of [your panel's renderer](../getting-started/installation.md#choosing-a-renderer). The server still decides who may open it and what data it receives. This command creates both parts:

```bash
laravel make:halogen-page ScanToShip --custom
```

With `--element`, you get a [custom element](../customization/custom-elements.md) instead of a component for the panel's renderer.

In this example, a packer scans a parcel and the page ships the order:

```go title="admin/scan_to_ship.go"

// ScanToShipProps is what the ScanToShip component receives as props.
type ScanToShipProps struct {
	// Shipped are the orders shipped in the last 12 hours, the latest first.
	Shipped []ShippedOrder `json:"shipped"`
	// ShipURL is where the component posts each number that the scanner
	// reads.
	ShipURL string `json:"shipUrl"`
}

type ShippedOrder struct {
	Number          string `json:"number"`
	ShippingCountry string `json:"shippingCountry"`
}

// ScanToShip is the station where a packer scans each packing slip.
type ScanToShip struct{}

func (ScanToShip) Component() string { return "ScanToShip" }

func (ScanToShip) Slug() string { return "scan-to-ship" }

func (ScanToShip) Title(context.Context) string { return "Scan to ship" }

func (ScanToShip) Authorize(ctx context.Context, user *models.User) error {
	return policies.ViewAnyOrders()(ctx, user)
}

func (s ScanToShip) Props(ctx context.Context, _ *models.User, _ struct{}) (ScanToShipProps, error) {
	scoped, err := Orders().ScopedQuery(ctx)
	if err != nil {
		return ScanToShipProps{}, err
	}
	orders, err := scoped.WhereEq("status", models.OrderStatusShipped).
		WhereGe("shipped_at", date.Now(ctx).Add(-12*time.Hour)).
		OrderByDesc("shipped_at").
		Get(ctx)
	if err != nil {
		return ScanToShipProps{}, err
	}
	shipURL, err := halogen.HandlerURL(ctx, s, ShipScanned{})
	if err != nil {
		return ScanToShipProps{}, err
	}
	props := ScanToShipProps{Shipped: []ShippedOrder{}, ShipURL: shipURL}
	for _, order := range orders {
		props.Shipped = append(props.Shipped, ShippedOrder{Number: order.Number, ShippingCountry: order.ShippingCountry})
	}

	return props, nil
}

// ScanInput is the order number that the scanner reads off a packing slip.
type ScanInput struct {
	Number string `json:"number"`
}

// Rules requires the number.
func (in *ScanInput) Rules() validation.Rules {
	return validation.For(in, rule.Field(&in.Number, rule.Required))
}

// Shipped is what the station tells the packer once the order shipped.
type Shipped struct {
	Message string `json:"message"`
}

// ShipScanned ships the order whose number the scanner read.
type ShipScanned struct{}

func (ShipScanned) Name() string { return "ship" }

func (ShipScanned) Handle(ctx context.Context, user *models.User, input ScanInput) (Shipped, error) {
	scoped, err := Orders().ScopedQuery(ctx)
	if err != nil {
		return Shipped{}, err
	}
	order, err := scoped.WhereEq("number", input.Number).First(ctx)
	if err != nil {
		return Shipped{}, web.Errorf(http.StatusNotFound, "No order #%s.", input.Number)
	}
	if err := policies.ShipOrder(&order)(ctx, user); err != nil {
		return Shipped{}, err
	}
	if err := model.Update(ctx, &order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx)}); err != nil {
		return Shipped{}, err
	}

	return Shipped{Message: fmt.Sprintf("Order #%s shipped.", order.Number)}, nil
}

// ScanToShipPage registers the station under Sales.
func ScanToShipPage() *halogen.CustomPage[models.User] {
	return halogen.NewCustomPage(ScanToShip{}).
		NavigationIcon(schema.IconScanBarcode).
		NavigationGroup("Sales").
		Handler(ShipScanned{})
}

```

The definition gives the address, the title, the name of the component, the access rule and `Props`, the data that the component receives. Pass it to `NewCustomPage` and register the result with `CustomPages`.

The sidebar options are the ones above.

You set them on the value that `NewCustomPage` returns, which also has `Title`, `Cluster`, `Placement`, `MaxContentWidth` and `HeaderActions`. For a page that needs a paying tenant, use `RequiresTenantSubscription`, or `WithoutTenantSubscription` for an exception.

### Answering the component

A handler answers what the component sends. In the example above, `ShipScanned` is one.

Its `Handle` method receives the user and the input, and what it returns goes back to the component as JSON. You add it to the page with `Handler`.

The handler's name is part of its address, so this one is at `/admin/scan-to-ship/ship`. Write the name in lowercase, with hyphens between words, and use it once on the page. You can't use `actions`, because the header actions have that address.

Halogen checks that the user may open the page before the handler runs. If the input isn't valid, it answers with a `422`. A handler may also have an `Authorize` method, for users who may open the page but not run this handler.

:::warning
Halogen doesn't know which record your handler changes. Find the record within the user's scope and check the policy before you write, as this example does.
:::

Send the handler's address to the component as part of its data. You get it from `halogen.HandlerURL`.

### Reading the address

You may read values from the query string, such as a period to report on. Declare them as a type:

```go title="admin/scan_to_ship.go"

// ScanQuery is how far back the list of shipped orders goes, 12 hours
// unless the address says.
type ScanQuery struct {
	Hours int `json:"hours"`
}

```

Then receive it in `Props`. Keep the values within limits, since anyone can edit an address:

```go title="admin/scan_to_ship.go"

func (s ScanToShip) Props(ctx context.Context, _ *models.User, query ScanQuery) (ScanToShipProps, error) {
	hours := min(max(query.Hours, 1), 72)
	if query.Hours == 0 {
		hours = 12
	}
	scoped, err := Orders().ScopedQuery(ctx)
	if err != nil {
		return ScanToShipProps{}, err
	}
	orders, err := scoped.WhereEq("status", models.OrderStatusShipped).
		WhereGe("shipped_at", date.Now(ctx).Add(-time.Duration(hours)*time.Hour)).
		OrderByDesc("shipped_at").
		Get(ctx)
	if err != nil {
		return ScanToShipProps{}, err
	}
	shipURL, err := halogen.HandlerURL(ctx, s, ShipScanned{})
	if err != nil {
		return ScanToShipProps{}, err
	}
	props := ScanToShipProps{Shipped: []ShippedOrder{}, ShipURL: shipURL}
	for _, order := range orders {
		props.Shipped = append(props.Shipped, ShippedOrder{Number: order.Number, ShippingCountry: order.ShippingCountry})
	}

	return props, nil
}

```

### Writing the component

Register the component under the name that the page gives. Don't start the name with `Halogen/`, which is for Halogen's own pages. You write this in the [frontend module](../customization/custom-components.md) of your application:

```ts title="resources/js/halogen-extensions.ts" tab="React" tab-group="renderer"
import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('ScanToShip', () => import('./halogen/pages/scan-to-ship'));
```

```ts title="resources/js/halogen-extensions.ts" tab="Svelte" tab-group="renderer"
import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('ScanToShip', () => import('./halogen/pages/scan-to-ship.svelte'));
```

```ts title="resources/js/halogen-extensions.ts" tab="Vue" tab-group="renderer"
import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('ScanToShip', () => import('./halogen/pages/scan-to-ship.vue'));
```

The panel also has to know which file holds the component. Name it once, using the `Pages` method of an asset module:

```go title="admin/panel.go"
CustomPages(ScanToShipPage()).
AssetModules(
	halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").
		Pages("ScanToShip"),
)
```

If no asset module names the component, the application doesn't start.

The component finds your data under `props`, whose type comes from [the JSON Schema beside it](../customization/custom-components.md#draw). This one lists the orders that were shipped. To ship another, it would send the number to `props.shipUrl`:

```tsx title="resources/js/halogen/pages/scan-to-ship.tsx" tab="React" tab-group="renderer"
import type { CustomPage } from '@halogenhq/react';
import type { ScanToShipProps } from '../scan-to-ship.schema';

const ScanToShip: CustomPage<ScanToShipProps> = ({ props }) => (
    <ul>
        {props.shipped.map((order) => (
            <li key={order.number}>{order.number}</li>
        ))}
    </ul>
);

ScanToShip.layout = ({ title, maxContentWidth }) => ({
    title,
    maxContentWidth,
    breadcrumbs: [{ title }],
});

export default ScanToShip;
```

```svelte title="resources/js/halogen/pages/scan-to-ship.svelte" tab="Svelte" tab-group="renderer"
<script module lang="ts">
    import type { CustomPageProps } from '@halogenhq/core';
    import type { ScanToShipProps } from '../scan-to-ship.schema';

    export const layout = ({ title, maxContentWidth }: CustomPageProps<ScanToShipProps>) => ({
        title,
        maxContentWidth,
        breadcrumbs: [{ title }],
    });
</script>

<script lang="ts">
    let { props }: CustomPageProps<ScanToShipProps> = $props();
</script>

<ul>
    {#each props.shipped as order (order.number)}
        <li>{order.number}</li>
    {/each}
</ul>
```

```vue title="resources/js/halogen/pages/scan-to-ship.vue" tab="Vue" tab-group="renderer"
<script setup lang="ts">
import type { CustomPageProps } from '@halogenhq/core';
import type { ScanToShipProps } from '../scan-to-ship.schema';

defineOptions({
    layout: ({ title, maxContentWidth }: CustomPageProps<ScanToShipProps>) => ({
        title,
        maxContentWidth,
        breadcrumbs: [{ title }],
    }),
});

defineProps<CustomPageProps<ScanToShipProps>>();
</script>

<template>
    <ul>
        <li v-for="order in props.shipped" :key="order.number">{{ order.number }}</li>
    </ul>
</template>
```

Then build the module:

```bash
npm run build:halogen
```

The panel shows the sidebar, the title and the header actions around your component. To change this frame, you may give the page a `layout` function. It receives the props of the page and returns the title. It may also return the breadcrumbs, the heading, the description, or buttons that go before the server's actions.

Each framework has its own place for the function:

- In React, it is a property of the component.
- In Vue, you set it with `defineOptions`.
- In Svelte, you export it from the `<script module>` block.
- A custom element sends a `halogen-layout` event instead, to change its breadcrumbs.

## Opening a page of plain HTML

You may already have a page that needs nothing of the panel, such as a board for the screen in the warehouse. To show it inside the panel, write a [custom element](../customization/custom-elements.md), which needs no build. To keep it as it is, serve it from a route of your application:

```go title="handlers/packing_board.go"
import (
	_ "embed"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"shop/policies"
)

//go:embed packing-board.html
var packingBoard string

// Web registers the board for the users who are logged in.
func Web(route *routing.Router, _ *config.Config) {
	route.Middleware(auth.Authenticate{}).Group(func(route *routing.Router) {
		route.Get("/packing-board", PackingBoard)
	})
}

// PackingBoard shows the board to everyone who may open the panel.
func PackingBoard(r *web.Request) *web.Response {
	if err := auth.Authorize(r, policies.ViewPanel()); err != nil {
		return web.Fail(err)
	}

	return web.HTML(packingBoard)
}

```

Your panel shares its users and sessions with your application, so someone who logged in to the panel opens this page without another login. The route asks for a login and then for the rule that opens the panel.

Keep the address outside the panel's path, as in `/packing-board` and not `/admin/packing-board`. Unless a link opens in a new tab, the panel opens an address below its path as one of its own pages. Then [add a link](navigation.md#adding-your-own-links) to the sidebar.

Pass the function to `Web` in your application's `Routes`. The [session middleware](https://laravel.com/go/docs/0.x/authentication#the-session-middleware) has to run on those routes, as in every new application. A guest goes to the route named `login`. If only the panel has a login page, they get a `401` response.

:::warning
This page has neither the panel's sidebar nor its [content security policy](../production/security.md#csp). A [second factor](../users/multi-factor-authentication.md) that the panel requires, a [verified email address](../users/registration.md#email-verification) and the [limit on idle users](../users/login.md#idle-timeout) don't protect it either.
:::

If the page needs them, add its route to [the panel's own routes](index.md#adding-your-own-routes) instead. Then its address is below the panel's path, so open its link with `OpenURLInNewTab`. The panel's policy applies to this page too, so an inline script or a `<style>` element needs [the nonce](../production/security.md#adding-a-script-or-style-of-your-own).

A page of your own may also send its content bit by bit, for a long report for example. Laravel calls this a [streamed response](https://laravel.com/go/docs/0.x/responses#streamed-responses).

## Available methods

These belong to a page made of fields, tables and widgets:

| Option | Method | Does |
|---|---|---|
| Page | `NewPage`, `AccessAbility` | Declare the page and who may open it. |
| Form | `Form` | List the fields. |
| Loading | `MountFunc` | Return the values to start with. |
| Saving | `SubmitFunc`, `SubmitFor` | Save the values, and decide who may. |
| After a save | `RedirectFunc` | Lead to another page. |
| Conflicts | `VersionFunc` | Notice a save by someone else. |
| Store | `Store` | Load, check and save in one place. |
| Table | `Table`, or a table widget in `FooterWidgets` | Show rows below the form. |
| Widgets | `HeaderWidgets`, `FooterWidgets` | Show widgets around the content. |
| Actions | `HeaderActions` | Add buttons beside the title. |
| Texts | `HeadingFunc`, `Subheading`, `SubheadingFunc`, `SubmitLabel`, `SubmitLabelFunc` | Change the title, the line below it and the button. |
| Address | `Slug`, `Cluster` | Set the path and the name. |
| Item | `NavigationLabel`, `NavigationIcon`, `NavigationGroup`, `NavigationSort`, `NavigationBadgeFunc`, `WithoutNavigation`, `Placement` | Arrange the [sidebar item](navigation.md). |
| Width | `MaxContentWidth` | Limit the width of the content. |
| Activity log | `WithoutActivityLog` | Leave the page out. |
| Subscription | `RequiresTenantSubscription`, `WithoutTenantSubscription` | Require one, or make an exception. |
| Discussion | `Discussions`, `ModerateDiscussionFor` | Let users [discuss the page](collaboration.md#discussions). |
| Links | `URL`, `URLIn` | Link to the page. |

These belong to a page you draw yourself:

| Option | Method | Does |
|---|---|---|
| Component | `Component` | Name the component to draw. |
| Access | `Authorize` | Decide who may open the page. |
| Data | `Props` | Return the component's data. |
| Handlers | `Handler`, `Handle` | Answer the component's requests. |
| Handler links | `HandlerURL` | Return a handler's address. |
| Header and width | `HeaderActions`, `MaxContentWidth` | Add buttons beside the title and limit the width. |
| Subscription | `RequiresTenantSubscription`, `WithoutTenantSubscription` | Require one, or make an exception. |
| Asset module | `Pages` | Name the components that a file holds. |
