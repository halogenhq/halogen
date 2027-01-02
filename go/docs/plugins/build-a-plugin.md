# Building a Plugin

Put pages, buttons, widgets and settings in one plugin, and let each panel decide where they appear.

## Introduction

A plugin collects parts of a panel that belong together. Write one when more than one panel needs the same feature, or when you want to share it with other people.

A plugin receives the panel and calls the same methods on it as you do. If you know how to add something to your panel, you know how to add it in a plugin. A few settings, mostly about safety, are [left to the application](#changing-the-settings-of-the-panel).

This page builds Stock alerts. It counts the products that are running low, shows the number in the sidebar, and lets an admin download the list.

## Creating the plugin

This command writes a plugin into your application and adds it to your panel:

```shell
laravel make:halogen-plugin StockAlerts --element
```

With `--element`, its component is a [custom element](../customization/custom-elements.md). Leave the option out to write a component for the panel's renderer, in React, Vue or Svelte.

The plugin shows its element at the end of the sidebar. It names its JavaScript file and lists the element in it:

```go title="admin/plugins/stock_alerts.go"
import (
	"embed"
	"io/fs"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//go:embed all:stock_alerts/dist
var stockAlertsDist embed.FS

// stockAlertsBundle is the plugin's asset module and the files it imports,
// which the panel serves at /vendor/stock-alerts/. fs.Sub fails only on a path
// that isn't valid, which this one is.
var stockAlertsBundle, _ = fs.Sub(stockAlertsDist, "stock_alerts/dist")

// StockAlerts is the Stock Alerts plugin, which adds its resources, pages,
// navigation items, render hooks and asset module to a panel under its ID.
// List it with `.Plugins(plugins.StockAlerts{})` on the panel.
type StockAlerts struct{}

// ID returns the plugin's ID, unique among the panel's plugins.
func (StockAlerts) ID() string { return "stock-alerts" }

// Schema returns the version of the schema that the bundle in
// stock_alerts/dist was built for, which its asset module lists too.
func (StockAlerts) Schema() int { return 1 }

// Register adds what the plugin brings to panel with the panel's own
// setters, such as Resources, CustomPages and RenderHooks.
func (StockAlerts) Register(panel *halogen.Panel[models.User]) {
	module := halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-alerts", stockAlertsBundle, "stock-alerts.js").Schema(1)
	panel.
		RenderHooks(halogen.For[models.User]().NewRenderHook(schema.RenderHookSidebarNavEnd, "StockAlertsNotice").Props(StockAlertsNoticeProps{})).
		AssetModules(module.Components("StockAlertsNotice"))
}

// StockAlertsNoticeProps is what the StockAlertsNotice element receives as
// props, which resources/js/halogen/stock-alerts-notice.schema.json describes.
type StockAlertsNoticeProps struct{}

```

Every plugin has these parts:

- `ID` is a name that no other plugin on the panel has. Use lowercase words with hyphens.
- `Schema` is the version of Halogen's data format that your JavaScript was built for. The command fills it in. If Halogen moves to another version, the application doesn't start until you update the plugin.
- `Register` receives the panel and adds your content to it.

## Adding the content

The finished plugin adds a notice, a page to download the list and its own JavaScript. It already counts with `lowOnStock` and lists a second component. Both need a table that you [add below](#keep-a-products-reorder-point), so write that part too before you start the application.

```go title="admin/plugins/stock_alerts.go"
import (
	"context"
	"embed"
	"encoding/csv"
	"fmt"
	"io"
	"io/fs"
	"strconv"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

//go:embed all:stock_alerts/dist
var stockAlertsDist embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var stockAlertsBundle, _ = fs.Sub(stockAlertsDist, "stock_alerts/dist")

// Settings are what the deployment decides of the plugin, which its Install
// reads from the environment.
type Settings struct {
	// Threshold is the number of units that an active product has fewer of
	// in stock when it runs low.
	Threshold int
}

// StockAlerts counts the products that run low on stock, at the end of the
// sidebar unless the panel places it elsewhere, for those who reorder them.
type StockAlerts struct {
	place schema.RenderHook
}

// New returns the plugin, which shows its notice at the end of the
// sidebar's navigation.
func New() *StockAlerts {
	return &StockAlerts{place: schema.RenderHookSidebarNavEnd}
}

// RenderHook shows the notice at place rather than at the end of the
// sidebar's navigation.
func (s *StockAlerts) RenderHook(place schema.RenderHook) *StockAlerts {
	s.place = place

	return s
}

// ID returns the plugin's ID.
func (*StockAlerts) ID() string { return "stock-alerts" }

// Schema returns the schema version that the bundle in stock_alerts/dist
// was built for, which its asset module lists too.
func (*StockAlerts) Schema() int { return 1 }

// Install reads the threshold from STOCK_ALERTS_THRESHOLD, 10 units unless
// the deployment sets it, and refuses to start with one that no product
// could run below.
func (*StockAlerts) Install(app *laravel.Registrar) error {
	threshold := app.Env().Int("STOCK_ALERTS_THRESHOLD", 10)
	if threshold < 1 {
		return fmt.Errorf("STOCK_ALERTS_THRESHOLD is %d, but a product runs low below a number of units, such as 10", threshold)
	}
	app.Services(&Settings{Threshold: threshold})

	return nil
}

// Register adds the notice, its download and the module that draws it.
func (s *StockAlerts) Register(panel *halogen.Panel[models.User]) {
	download := "halogen." + panel.ID() + ".stock-alerts.low-stock"
	panel.
		RenderHooks(halogen.For[models.User]().NewRenderHook(s.place, "StockAlertsNotice").
			PropsFunc(func(ctx context.Context, _ *models.User, _ halogen.HookPage) (any, error) {
				threshold := laravel.ServicesOf[*Settings](ctx).Threshold
				count, err := lowOnStock(threshold).Count(ctx)
				if err != nil {
					return nil, err
				}
				url, err := urls.Route(ctx, download)

				return NoticeProps{Count: count, Threshold: threshold, URL: url}, err
			}).
			VisibleFor(policies.CreateProduct)).
		AuthenticatedRoutes(func(route *routing.Router) {
			route.Get("/stock-alerts/low-stock", lowStock).Name("stock-alerts.low-stock")
		}).
		AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-alerts", stockAlertsBundle, "stock-alerts.js").
			Components("StockAlertsNotice", "StockAlertsReorderPoint").
			Stylesheets("stock-alerts.css").
			Schema(1))
}

// NoticeProps is what the StockAlertsNotice element receives as props,
// which resources/js/halogen/stock-alerts-notice.schema.json describes.
type NoticeProps struct {
	// Count is how many active products run low.
	Count int `json:"count"`
	// Threshold is the number of units that they have fewer of.
	Threshold int `json:"threshold"`
	// URL is where their list downloads, as a CSV file.
	URL string `json:"url"`
}

// GET /admin/stock-alerts/low-stock, for an admin.
func lowStock(r *web.Request) *web.Response {
	if err := auth.Authorize(r, policies.CreateProduct()); err != nil {
		return web.Fail(err)
	}
	products, err := lowOnStock(laravel.ServicesOf[*Settings](r).Threshold).OrderBy("stock").Get(r)
	if err != nil {
		return web.Fail(err)
	}

	rows := [][]string{{"sku", "name", "stock"}}
	for _, product := range products {
		rows = append(rows, []string{product.SKU, product.Name, strconv.Itoa(product.Stock)})
	}

	return web.StreamDownload("low-stock.csv", func(w io.Writer) error {
		return csv.NewWriter(w).WriteAll(rows)
	}).WithHeader("Content-Type", "text/csv; charset=utf-8")
}

```

The [render hook](../customization/render-hooks.md) checks the policy before it shows the notice, and the download checks it again. A user can open the address of the download directly, so hiding the notice isn't enough.

### Drawing the notice

The element that the command wrote only shows a fixed text. Change `stock_alerts/dist/stock-alerts-notice.js` to draw the values that the server sends:

```js {title="stock-alerts-notice.js"}
class StockAlertsNotice extends HTMLElement {
    #props;

    set props(props) {
        this.#props = props;
        this.#render();
    }

    connectedCallback() {
        this.#render();
    }

    #render() {
        if (!this.isConnected || !this.#props) return;
        this.replaceChildren();
        const { count, threshold, url } = this.#props;
        if (count === 0) return;

        const notice = this.appendChild(document.createElement('p'));
        notice.className = 'stock-alerts-notice';
        notice.append(`${count} products have fewer than ${threshold} units. `);
        const link = notice.appendChild(document.createElement('a'));
        link.href = url;
        link.textContent = 'Download the list';
    }
}

customElements.define('stock-alerts-notice', StockAlertsNotice);
```

Describe the same values in the JSON Schema, which your tests check them against:

```json {title="resources/js/halogen/stock-alerts-notice.schema.json"}
{
  "title": "StockAlertsNoticeProps",
  "type": "object",
  "properties": {
    "count": { "type": "integer" },
    "threshold": { "type": "integer" },
    "url": { "type": "string" }
  },
  "required": ["count", "threshold", "url"],
  "additionalProperties": false
}
```

The command doesn't write a stylesheet. Create the one that the plugin lists in the same directory. The application doesn't start without it:

```css {title="stock-alerts.css"}
.stock-alerts-notice {
    padding: 0.5rem 1rem;
    color: var(--muted-foreground);
}
```

### Finding the right method

These are the methods that plugins use most:

| To add | In code |
|---|---|
| [Resources](../resources/index.md) and [pages](../panels/custom-pages.md) | `Resources`, `Pages`, `CustomPages` |
| [Links and groups](../panels/navigation.md) in the sidebar | `NavigationItems`, `NavigationGroups` |
| [Content on existing pages](../customization/render-hooks.md) | `RenderHooks` |
| [JavaScript and CSS](../customization/custom-components.md#registering-the-component) | `AssetModules`, `Stylesheet` |
| [Widgets](#adding-a-widget) on the dashboard | `Widgets` |
| [Columns, filters and actions](../resources/listing-records.md#extend-several-lists) on many lists | `ResourcesFunc` |
| [Routes](../panels/index.md#adding-your-own-routes) | `Routes`, `AuthenticatedRoutes` |
| [Permissions](../users/authorization.md#answering-before-the-policies) | `AuthorizeFunc` |
| [Second factors](../users/multi-factor-authentication.md#writing-your-own-factor) | `MultiFactorAuthenticationProvider` |

The panel calls `Register` as soon as you pass the plugin to `Plugins`, in the order that you list them.

### Adding to the lists of the panel

A plugin may add a column, a filter or an action to resources that it didn't write. Use `ResourcesFunc`, and choose the resources by their slug. This one marks the products that sold out:

```go title="admin/plugins/stock_alerts.go"
import (
	"context"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"

	"shop/models"
)

// StockAlerts marks the products that sold out in their list.
type StockAlerts struct{}

func (StockAlerts) ID() string { return "stock-alerts" }

func (StockAlerts) Schema() int { return 1 }

func (StockAlerts) Register(panel *halogen.Panel[models.User]) {
	panel.ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
		if resource.Labels().Slug != "products" {
			return additions
		}

		return additions.AddColumn(halogen.NewPanelColumn("sold_out", soldOut).Label("Sold out"))
	})
}

// soldOut returns a mark for each listed product without a unit in stock,
// by the slug of its URL.
func soldOut(ctx context.Context, _ string, slugs []string, _ *models.User) (map[string]any, error) {
	products, err := db.Table("products").WhereIn("slug", slugs).WhereEq("stock", 0).Pluck[string](ctx, "slug")
	if err != nil {
		return nil, err
	}
	marks := map[string]any{}
	for _, product := range products {
		marks[product] = "Sold out"
	}

	return marks, nil
}

```

Halogen calls the function once for each resource when the application starts, after every plugin has added its own. The user must still be allowed to open the list.

The second argument has these methods for a plugin. [Extending several resources](../resources/listing-records.md#extend-several-lists) shows each of them:

| To add | In code |
|---|---|
| A column or a filter | `AddColumn`, `AddFilter` |
| A button on each row or above a record | `AddRecordAction`, `AddRecordHeaderAction` |
| A button above the list or for the selection | `AddHeaderAction`, `AddBulkAction` |

Names must be unique on each list. If another plugin may use the same word, start yours with the name of your plugin.

### Offering a resource to AI

The [assistant and AI apps](../ai-and-api/resource-access.md) can't use the resources of your plugin until the application opens them. In the resource's `AI` method, name everything that may be useful to AI, including writes and actions. The application then opens [all of it at once](../ai-and-api/resource-access.md#opening-the-resource-of-a-plugin), so list it in your README. Without the method, the application opens reading.

The application doesn't start if your plugin calls `OpenToAI` itself.

## Letting the panel choose

A plugin may have methods of its own, so that each panel can use it differently. Stock alerts has one for the place of the notice:

```go title="admin/panel.go"
Plugins(plugins.New().RenderHook(schema.RenderHookSidebarNavStart))
```

Give such a setting a default, so that the plugin also works without it. The Catalog links plugin lets each panel choose a sidebar group for its Storefront link:

```go title="admin/plugins/catalog_links.go"
import (
	"context"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Storefront is where the shop's storefront lives, which the deploy sets.
type Storefront struct {
	URL string
}

// CatalogLinks links the panel to the shop's storefront.
type CatalogLinks struct {
	group string
}

// NewCatalogLinks returns the plugin, whose link leads the sidebar.
func NewCatalogLinks() *CatalogLinks {
	return &CatalogLinks{}
}

// NavigationGroup files the Storefront link under the panel's sidebar
// group of label.
func (c *CatalogLinks) NavigationGroup(label string) *CatalogLinks {
	c.group = label

	return c
}

func (*CatalogLinks) ID() string { return "catalog-links" }

func (*CatalogLinks) Schema() int { return 1 }

// Install reads the storefront's URL from STOREFRONT_URL.
func (*CatalogLinks) Install(app *laravel.Registrar) error {
	app.Services(&Storefront{URL: app.Env().String("STOREFRONT_URL", "https://shop.example")})

	return nil
}

func (c *CatalogLinks) Register(panel *halogen.Panel[models.User]) {
	storefront := navigation.NewItem("Storefront").
		URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
			return laravel.ServicesOf[*Storefront](ctx).URL, nil
		}).
		Icon(schema.IconStore).
		OpenURLInNewTab()
	if c.group != "" {
		storefront.Group(c.group)
	}
	panel.NavigationItems(storefront)
}

// Panel files the link under the catalog's group.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Plugins(NewCatalogLinks().NavigationGroup("Catalog"))
}

```

### Placing pages in the sidebar

If your plugin has resources or pages, let the panel put them in a [group or a cluster](../panels/navigation.md#clusters). `Placement` keeps that choice for you:

```go title="admin/plugins/tag_manager.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// TagManager lists the shop's tags where the panel places them.
type TagManager struct {
	placement halogen.Placement
}

// NewTagManager returns the plugin.
func NewTagManager() *TagManager { return &TagManager{} }

// Cluster puts the tags in cluster.
func (t *TagManager) Cluster(cluster *halogen.Cluster) *TagManager {
	t.placement.Cluster(cluster)

	return t
}

// NavigationGroup puts the tags under the sidebar group of label.
func (t *TagManager) NavigationGroup(label string) *TagManager {
	t.placement.NavigationGroup(label)

	return t
}

func (*TagManager) ID() string { return "tag-manager" }

func (*TagManager) Schema() int { return 1 }

func (t *TagManager) Register(panel *halogen.Panel[models.User]) {
	panel.
		Resources(tags().Placement(&t.placement)).
		NavigationItems(navigation.NewItem("Tag guide").
			URL("https://shop.example/tag-guide").
			Group(t.placement.SidebarGroup()))
}

func tags() *halogen.Resource[models.Tag, models.User] {
	return panels.NewResource[models.Tag]().
		Policy(halogen.Policy[models.Tag, models.User]{
			ViewAny: policies.ViewAnyTags,
			Create:  policies.CreateTag,
			Update:  policies.UpdateTag,
			Delete:  policies.DeleteTag,
		}).
		Form(func(t *models.Tag) *form.Form {
			return form.New(
				form.NewTextInput(&t.Name).Required(),
				form.NewTextInput(&t.Slug).Required(),
			)
		}).
		Table(func(t *models.Tag) *table.Table {
			return table.New(table.NewTextColumn(&t.Name))
		})
}

```

Resources, pages and custom pages all have a `Placement` method, which takes a pointer to it.

If the panel sets both, the cluster wins. `SidebarGroup` returns the group for your other links, or an empty `i18n.Label` when there isn't one. For a cluster, it returns the group that the cluster is in.

If your plugin builds on another one, `panel.HasPlugin[*plugins.StockAlerts]()` tells you in `Register` whether the panel already added it. `panel.PluginIDs()` returns the IDs of all of them.

### Reading the plugin during a request

Your routes and pages may need the settings of the open panel. Read the plugin with `halogen.PluginOf`:

```go title="admin/plugins/catalog_links.go"
import (
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	"shop/models"
)

// CatalogLinks files the panel's Storefront link under its group.
type CatalogLinks struct {
	Group string
}

func (*CatalogLinks) ID() string { return "catalog-links" }

func (*CatalogLinks) Schema() int { return 1 }

func (*CatalogLinks) Register(panel *halogen.Panel[models.User]) {
	panel.AuthenticatedRoutes(func(route *routing.Router) {
		route.Get("/catalog-links/group", group)
	})
}

// group is GET /admin/catalog-links/group: the sidebar group of this
// panel's Storefront link.
func group(r *web.Request) *web.Response {
	links, err := halogen.PluginOf[*CatalogLinks](r)
	if err != nil {
		return web.Fail(err)
	}

	return web.Text(links.Group)
}

```

These functions tell you more about the request:

- `halogen.UserNameOf` returns the name of a user, as the panel shows it.
- `halogen.RecordLinks` returns the title and the page of records that the user may see, from the type and the keys of a polymorphic relation. Show the record that a file or a comment belongs to with it.
- `i18n.Locale` returns the language of the page.
- `tenancy.ID` returns a text that names the open [tenant](../users/tenancy.md), such as `Store:3`.
- `tenancy.Key[int64](ctx)` returns its key alone, for a query. You don't need to know the model of the tenant.

### Reading records as the user

If your plugin shows records of a resource that it didn't write, don't query the table yourself. Ask the panel for the records that the user may see:

```go title="admin/pending_orders.go"
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/models"
)

// PendingOrders returns the keys of the pending orders that user may see.
func PendingOrders(ctx context.Context, panel *halogen.Panel[models.User], user *models.User) ([]string, error) {
	orders, err := panel.Records(ctx, user, "orders")
	if err != nil {
		return nil, err
	}
	page, err := orders.List(ctx, halogen.ListQuery{Tab: "pending"})
	if err != nil {
		return nil, err
	}
	keys := make([]string, len(page.Records))
	for i, order := range page.Records {
		keys[i] = order.Key
	}

	return keys, nil
}

```

`halogen.For[models.User]().CurrentPanel(ctx)` returns the open panel. `Records` takes a user and the slug of a resource. It follows the policy of the resource, and only returns records of the open tenant.

### Changing records as the user

To change a record for the user, read it first and pass its version to `Update`:

```go title="admin/plugins/stock_alerts.go"
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/models"
)

// Archive archives a product that its supplier stopped making.
func Archive(ctx context.Context, panel *halogen.Panel[models.User], user *models.User, key string) error {
	products, err := panel.Records(ctx, user, "products")
	if err != nil {
		return err
	}
	product, err := products.Read(ctx, key)
	if err != nil {
		return err
	}
	_, err = products.Update(ctx, key, product.Version, map[string]any{"status": "archived"})

	return err
}

```

This does what a save on the edit page does. The policy decides, the form's rules check the values, the [hooks](../resources/lifecycle-hooks.md) run and the [activity log](../resources/activity-log.md) names the user. Give only the fields that you change, by their names in the form. The others stay as they are.

If somebody saved the record after you read it, the update is refused with a `*halogen.StaleRecordError`. Without a version, it replaces what they wrote.

`Create` and `Delete` work the same way, and `Run` runs one of the resource's actions. To find out whether a call would be allowed without changing anything, use `CheckCreate`, `CheckUpdate`, `CheckDelete` or `CheckRun`. Show your button only if the answer is yes. These calls can't upload a file, and can't run an action that asks for a password.

## Adding settings

Some settings belong to the application and not to one panel, such as the number of units at which stock is low. Read those from the environment:

```go title="admin/plugins/stock_alerts.go"
import (
	"fmt"

	laravel "go.laravel.com"
)

// Settings are what the deployment decides of the plugin.
type Settings struct {
	// Threshold is the number of units that an active product has fewer of
	// in stock when it runs low.
	Threshold int
}

// Install reads the threshold from STOCK_ALERTS_THRESHOLD, 10 units unless
// the deployment sets it.
func (*StockAlerts) Install(app *laravel.Registrar) error {
	threshold := app.Env().Int("STOCK_ALERTS_THRESHOLD", 10)
	if threshold < 1 {
		return fmt.Errorf("STOCK_ALERTS_THRESHOLD is %d, but a product runs low below a number of units, such as 10", threshold)
	}
	app.Services(&Settings{Threshold: threshold})

	return nil
}

```

`Install` is optional. The application calls it once, even if several panels use the plugin. Read the settings later with `laravel.ServicesOf`.

### Registering migrations and services

A plugin in a module of its own may also bring migrations, listeners and commands. Register them in `Install`:

```go title="go/plugin.go"
import (
	"context"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
)

// Config is the banner's message, which the deploy sets.
type Config struct {
	Message string
}

// migrations are the banner's tables, which migrate runs with the
// application's own, in the order of their names.
var migrations = []db.Migration{
	{Name: "2026_12_01_090000_create_maintenance_windows_table", Run: createMaintenanceWindowsTable},
}

// Plugin is the maintenance banner of the panels whose users are U.
type Plugin[U auth.Authenticatable] struct{}

// New returns the plugin, which a panel lists with Plugins.
func New[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{}
}

func (*Plugin[U]) ID() string { return "maintenance-banner" }

func (*Plugin[U]) Schema() int { return 1 }

// Install reads the message and adds the banner's migrations, once for the
// application, whichever of its panels list the plugin.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Services(&Config{Message: app.Env().String("MAINTENANCE_BANNER_MESSAGE", "")})
	app.Migrations(migrations...)

	return nil
}

func (*Plugin[U]) Register(*halogen.Panel[U]) {}

func createMaintenanceWindowsTable(ctx context.Context) error {
	return schema.Create(ctx, "maintenance_windows", func(table *schema.Blueprint) {
		table.ID()
		table.Timestamp("starts_at")
		table.Timestamp("ends_at")
		table.Timestamps()
	})
}

```

### Deleting old rows

If your plugin writes a row each time something happens, its table grows until somebody deletes the old ones. Delete them in the panel's [cleanup](../production/queues-and-files.md#schedule-halogenprune) using the `OnPrune` method. Say that Stock alerts keeps a row for each email that it sent:

```go title="admin/plugins/stock_alerts.go"
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen"

	"shop/models"
)

// StockAlerts keeps the emails that it sent for 30 days.
type StockAlerts struct{}

func (StockAlerts) ID() string { return "stock-alerts" }

func (StockAlerts) Schema() int { return 1 }

func (StockAlerts) Register(panel *halogen.Panel[models.User]) {
	panel.OnPrune("stock alert emails", func(ctx context.Context) (int64, error) {
		return db.Table("stock_alert_emails").WhereLt("sent_at", date.Now(ctx).AddDate(0, 0, -30)).Delete(ctx)
	})
}

```

The function returns how many rows it deleted, and `halogen:prune` prints that number with your name for them, such as "Deleted 12 stock alert emails". The panel's own hourly cleanup runs the function too. If the function fails, the command reports the error and goes on with the rest.

The function runs once for each panel that has the plugin. If two panels keep the rows for a different time, the shorter one decides.

### Calling an address that a user typed

If an admin may type the address of another service in your settings, such as where to send a notice, check that it is on the public internet. Otherwise a typed address could reach a server inside your own network. Check it when the admin saves it, and again before each request:

```go title="admin/plugins/stock_alerts.go"
import (
	"context"

	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/publicnetwork"
)

var transport = publicnetwork.Transport()

// Notify tells the address in the settings that a product runs low.
func Notify(ctx context.Context, url, sku string) error {
	if err := publicnetwork.Check(url); err != nil {
		return err
	}
	response, err := httpclient.Transport(transport).
		CheckRedirect(publicnetwork.NoRedirect).
		JSON(map[string]string{"low_stock": sku}).
		Post(ctx, url)
	if err != nil {
		return err
	}

	return response.EnsureSuccessful()
}

```

`publicnetwork.Check` returns an error that tells you what is wrong, so that you can show it below the field:

| Error | The address |
|---|---|
| `ErrNotURL` | Isn't a URL with a host. |
| `ErrNotHTTPS` | Doesn't start with `https`. |
| `ErrNotPublic` | Is a private, local or reserved IP address, or writes its host as a number. |
| `ErrUserInfo` | Holds a user name or a password. |

`publicnetwork.Transport` makes the connections. Keep it in a variable, so that your requests share them. It looks up the host, refuses it if one of its addresses isn't public, and connects to the address that it looked up. It uses no proxy, and the answer to a redirect is the redirect itself because of `NoRedirect`.

For a service inside your network, let the application name its host. Both functions take the allowed hosts as their last arguments. An allowed host may be private and may use `http`.

### Checking the settings at startup

The `Boot` method runs when the application starts. Return an error to stop it, for example when a setting makes no sense or the plugin can't work with the panel:

```go title="admin/plugins/stock_alerts.go"
import (
	"fmt"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"

	"shop/models"
)

// StockAlerts counts every store's products, so it serves no panel whose
// products belong to stores.
type StockAlerts struct{}

func (StockAlerts) ID() string { return "stock-alerts" }

func (StockAlerts) Schema() int { return 1 }

func (StockAlerts) Register(*halogen.Panel[models.User]) {}

// Boot refuses a panel with tenants, and a threshold below one unit.
func (StockAlerts) Boot(app *laravel.Registrar, panel halogen.PanelInfo) error {
	if panel.HasTenancy() {
		return fmt.Errorf("the panel %s has tenants, and Stock alerts counts every store's products", panel.ID)
	}
	if threshold := app.Env().Int("STOCK_ALERTS_THRESHOLD", 10); threshold < 1 {
		return fmt.Errorf("STOCK_ALERTS_THRESHOLD is %d, but a product runs low below a number of units, such as 10", threshold)
	}

	return nil
}

```

If you only want to check the values that the panel set on the plugin, write a `CheckSettings` method that returns an error. It needs neither the application nor the panel.

The `PanelInfo` value describes the finished panel. You may use it to check that the panel has a resource which yours needs, or that another plugin is there. It holds these values:

| To read | In code |
|---|---|
| Its name and address | `ID`, `Path`, `Domain`, `BrandName` |
| What draws it | `Renderer` |

| Its languages | `Locale`, `Locales` |
| The languages of its records | `ContentLocales` |
| Its tenants | `HasTenancy`, `TenantModel` |
| Its resources | `Resources`, `HasResource` |

| Its plugins | `Plugins`, `HasPlugin` |

`panel.Info()` returns the same value outside `Boot`. In `Register`, it only has what was added so far.

The application may check its own panel in the same way, using [`OnBoot`](../panels/index.md#running-code-when-the-panel-starts). That function runs after the plugins have started.

## Adding JavaScript to the plugin

Many plugins need none. If yours stores a value for each record, first try a field of the panel, such as a [tags input](../forms/tags-input.md#store-related-values) or a [checkbox list](../forms/checkbox-list.md#store-related-values), with a [related value](../customization/custom-components.md#storing-a-value-in-another-table) that loads and saves it. The field looks and works like every other one, in every renderer. If no field fits, write a [custom element](../customization/custom-elements.md).

A plugin carries its built files inside the module, so the application has nothing to copy to `public`. Embed the directory, and name the file that registers your components:

```go title="admin/plugins/stock_alerts.go"
import (
	"embed"
	"io/fs"

	"halogenhq.dev/halogen"
)

//go:embed all:stock_alerts/dist
var dist embed.FS

// bundle is the module and the files it imports, which the panel serves at
// /vendor/stock-alerts/.
var bundle, _ = fs.Sub(dist, "stock_alerts/dist")

// module is the Stock alerts notice, as a custom element.
func module() *halogen.AssetModule {
	return halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-alerts", bundle, "stock-alerts.js").
		Components("StockAlertsNotice").
		Stylesheets("stock-alerts.css").
		Schema(1)
}

```

The second value is the directory in the address, so these files are at `/vendor/stock-alerts/`. Use your plugin's ID, so that no other module has the same name. The directory can't be `halogen` or start with `halogen-`.

In a plugin, `Schema` is required. Give it the same number as the plugin. The panel loads the file on the pages that use one of its components. If the module lists none, the panel loads it on every page.

### Bundling a library

An element in plain JavaScript needs no build. If yours imports a library, such as [Lit](../customization/custom-elements.md#using-a-library) or one that draws maps, build it into your module. Install the library and Vite in the directory of your sources:

```shell
npm install --save-dev lit vite
```

Then name the file that registers your elements, and leave out the two packages that the panel shares:

```ts {title="ui/vite.config.ts"}
import { defineConfig, esmExternalRequirePlugin } from 'vite';

export default defineConfig({
    plugins: [esmExternalRequirePlugin({ external: ['@halogenhq/core', '@halogenhq/core/registry'] })],
    define: { 'process.env.NODE_ENV': '"production"' },
    build: {
        manifest: 'manifest.json',
        license: { fileName: 'licenses.md' },
        lib: {
            entry: 'src/stock-alerts.js',
            formats: ['es'],
            fileName: () => 'stock-alerts.js',
            cssFileName: 'style',
        },
    },
});
```

`define` is for libraries that read `process.env.NODE_ENV`, which a browser doesn't have. If you import CSS, it goes to `style.css`, which you [load with the JavaScript](#styling-the-plugin). The build needs Vite 8 or later.

`npx vite build` writes the module to `dist`, with a file of its own for each element that you import when a page needs it. Ship the whole directory. `licenses.md` holds the licenses of the packages in it, which most of them ask you to include. The [element contract](../shared/element-contract.md#building-with-vite) explains the other settings.

### Styling the plugin

To load CSS files together with the JavaScript, list them with `Stylesheets`. If you use Tailwind classes, import this file, which has the panel's colors and sizes but none of its styles:

```css {title="ui/plugin.css"}
@import '@halogenhq/core/plugin.css';
@source './src';
```

Compile it and put the result beside your JavaScript. If a file that you list is missing, the application doesn't start.

### Supporting more than one renderer

A custom element works in every panel. If you also have a component for one renderer, such as one that uses its [panel controls](../customization/panel-controls.md), add both. Give each module the ID of its renderer, which is `react`, `vue` or `svelte`, and the panel loads the ones that are made for it. Here, the notice has a component for React and a custom element:

```go title="admin/plugins/stock_alerts.go"
import (
	"embed"
	"io/fs"

	"halogenhq.dev/halogen"

	"shop/models"
)

//go:embed all:stock_alerts/dist
var dist embed.FS

// bundle is the plugin's modules, which the panel serves at
// /vendor/stock-alerts/.
var bundle, _ = fs.Sub(dist, "stock_alerts/dist")

// react is the notice as a React component, which a React panel loads.
func react() *halogen.AssetModule {
	return halogen.NewEmbeddedAssetModule(halogen.RendererID("react"), "stock-alerts", bundle, "react/stock-alerts.js").
		Components("StockAlertsNotice").
		Schema(1)
}

// elements is the notice as a custom element, which a panel of any other
// renderer loads.
func elements() *halogen.AssetModule {
	return halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-alerts", bundle, "stock-alerts.js").
		Components("StockAlertsNotice").
		Stylesheets("stock-alerts.css").
		Schema(1)
}

// StockAlerts ships its notice both ways.
type StockAlerts struct{}

// ID returns the plugin's ID.
func (StockAlerts) ID() string { return "stock-alerts" }

// Schema returns the schema version that its modules were built for.
func (StockAlerts) Schema() int { return 1 }

// Register adds both modules.
func (StockAlerts) Register(panel *halogen.Panel[models.User]) {
	panel.AssetModules(react(), elements())
}

```

A panel that uses Vue or Svelte loads the custom element. To give it a component too, write one in that framework, build it into a file of its own and add a module with its ID.

If the plugin has a module for the panel's renderer, the panel skips all of the plugin's custom elements. The modules for that renderer must then list every component that the plugin shows.

## Storing data for a record

Your team may want a different limit for some products. The products table belongs to the application, so the plugin keeps the number in a table of its own:

```go title="database/migrations/stock_alert_reorder_points.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// The Stock alerts plugin's own table: the reorder point of each product that has one.
var stockAlertReorderPoints = db.Migration{
	Name: "2026_12_17_100000_create_stock_alert_reorder_points_table",
	Run: func(ctx context.Context) error {
		return schema.Create(ctx, "stock_alert_reorder_points", func(table *schema.Blueprint) {
			table.ForeignID("product_id").Constrained().CascadeOnDelete()
			table.Integer("reorder_below")

			table.Primary("product_id")
		})
	},
}

```

Add the migration to `All` in `database/migrations/migrations.go`. Then create the table:

```shell
laravel migrate
```

A related value loads and saves that number with the product. [Custom Components](../customization/custom-components.md#storing-a-value-in-another-table) shows its code and the form field. The field has a component of its own, `StockAlertsReorderPoint`. Register it in the JavaScript file, and list it in the plugin's asset module:

```go title="admin/plugins/stock_alerts.go"
AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-alerts", stockAlertsBundle, "stock-alerts.js").
	Components("StockAlertsNotice", "StockAlertsReorderPoint").
	Stylesheets("stock-alerts.css").
	Schema(1))
```

The count then uses the limit of the product, or the setting if the product has none:

```go title="admin/plugins/stock_alerts.go"

// The active products with fewer units in stock than their reorder point, or
// than threshold for those without one.
func lowOnStock(threshold int) *model.Builder[models.Product] {
	return model.Query[models.Product]().
		WhereEq("status", models.ProductStatusActive).
		WhereRaw("stock < coalesce((select reorder_below from stock_alert_reorder_points where product_id = products.id), ?)", threshold)
}

```

## Adding a widget

A widget that you add in `Register` appears on the dashboard of the panel:

```go title="admin/plugins/stock_alerts.go" preview="A stat card labelled Out of stock showing 3."
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OutOfStock counts the products without a unit in stock.
type OutOfStock struct{}

func (OutOfStock) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	soldOut := c.Scope(model.Query[models.Product]()).WhereEq("stock", 0)
	stat, err := widgets.NewStatAggregate(soldOut).Label("Out of stock").Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(stat), nil
}

// StockAlerts brings the widget to the panel's home dashboard.
type StockAlerts struct{}

func (StockAlerts) ID() string { return "stock-alerts" }

func (StockAlerts) Schema() int { return 1 }

func (StockAlerts) Register(panel *halogen.Panel[models.User]) {
	panel.Widgets(widgets.New(OutOfStock{}))
}

```

Options such as `VisibleFor` belong to the value that `widgets.New` returns.

If a dashboard already shows the same figures, it may leave your widget out using `WithoutPanelWidgets`:

```go title="admin/dashboard.go"
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page: how the shop did over the last
// month, without the plugin's count of the products that sold out.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		).
		WithoutPanelWidgets("out-of-stock")
}

```

## Adding a public page

Use `AuthenticatedRoutes` for a route that needs a user. For a route that anyone may open, use `Routes`:

```go title="admin/panel.go"
import (
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

func status(*web.Request) *web.Response {
	return web.Text("ok")
}

// Panel answers /admin/stock-alerts/status for guests and members.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Routes(func(route *routing.Router) {
		route.Get("/stock-alerts/status", status)
	})
}

```

Guests can read everything that such a route returns, so it must not depend on who is logged in.

## Supporting any user model

The plugins above only work with the `User` of one application. If yours doesn't read anything from the user, accept every type:

```go title="go/plugin.go"
import (
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// Plugin links each panel that lists it to the shop's status page.
type Plugin[U auth.Authenticatable] struct{}

// New returns the plugin for the panels whose users are U.
func New[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{}
}

func (*Plugin[U]) ID() string { return "status-link" }

func (*Plugin[U]) Schema() int { return 1 }

func (*Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.NavigationItems(navigation.NewItem("Status").
		URL("https://status.shop.example").
		Icon(schema.IconActivity).
		OpenURLInNewTab())
}

```

[Publishing a Plugin](publish-a-plugin.md#make-it-generic-over-the-applications-user) shows what to do when you need to ask the user something.

## Changing the settings of the panel

Some settings of a panel add up. Every plugin may add links, groups and addresses for the [content security policy](../production/security.md#csp):

```go title="admin/plugins/supplier_catalog.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// SupplierCatalog links the catalog to the supplier's, whose product photos
// the team pastes into descriptions.
type SupplierCatalog struct{}

func (SupplierCatalog) ID() string { return "supplier-catalog" }

func (SupplierCatalog) Schema() int { return 1 }

func (SupplierCatalog) Register(panel *halogen.Panel[models.User]) {
	panel.
		NavigationGroups(navigation.NewGroup("Catalog").Icon(schema.IconPackage)).
		NavigationItems(navigation.NewItem("Supplier catalog").
			URL("https://supplier.example/catalog").
			Icon(schema.IconTruck).
			Group("Catalog").
			OpenURLInNewTab()).
		ContentSecurityPolicy(halogen.DirectiveImgSrc, "https://images.supplier.example")
}

```

If your plugin shows text, write it in English and ship its translations as [language files](../panels/languages.md#translating-your-own-texts) in a `lang` directory. The application may add a language that you don't have, and change your wording. Users see the English text where theirs is missing.

Give your plugin an `Install(app *laravel.Registrar) error` method and register the embedded files with `app.Translations(files)`.

Give a text with a number or a name to Halogen as `LabelCount` or `LabelWith`, so that each user reads it in their own language.

Other settings have one value. A plugin may set one if nobody else does, such as these:

- the look: `Density`, `Colors`, `ThemeColor` and `WithoutThemeSwitcher`
- the menu: `NavigationFunc` and `WithoutUI`
- the language: `LocaleFunc`, `OnLocaleChanged` and `TranslationDriver`
- the user's name and picture: `UserNameFunc` and `UserAvatarFunc`
- forms and logins: `FormDefaults`, `Timebox` and `WorkbookImports`

The order matters here. The panel may change a setting after `Plugins`, and its value then wins. If the panel set it before `Plugins`, or another plugin set it, the application doesn't start.

`Timebox` is the [least time that a login takes](../users/login.md#make-every-attempt-take-as-long). Set it only if your plugin makes checking a password slower. `FormDefaults` changes [every form of the panel](../forms/fields.md#setting-panel-defaults), and not only the forms of your plugin.

Decisions about safety belong to the application. The application doesn't start if a plugin calls `GuestAccess`, `AllowPublicFilesDisk`, `WithoutHistoryEncryption`, `WithoutSessionLock`, `Assistant` or `ContentSecurityPolicyReportOnly`.

## Reacting to changes

A plugin may listen for the [events](../reference/events.md) that the panel sends when a record changes. By default, a listener runs once the change is saved. If your code must be saved together with the record, use `laravel.ListenAtDispatch`. If it fails, the record isn't saved either.

If your plugin lists the background jobs of the application, leave [imports](../resources/importing.md) to Halogen. `imports.IsRun` tells you whether a workflow is an import. Don't offer to retry or cancel one, because the panel has its own **Try again** button.

If an action of your plugin changes your own tables, the activity log can't see it. Report the change with `action.Changed` and `action.NewChange`, which take a name, a label and the values before and after. This only works while the action runs on a record. [Activity Log](../resources/activity-log.md#record-an-actions-own-changes) has an example.

To follow the actions that run in the background, listen for `QueuedActionStarted` and `QueuedActionEnded`. Both hold the [run's ID, its tenant and its user](../reference/events.md#queued-action-events). The jobs themselves have names that begin with `halogen.actions.`, so a list of the application's jobs can leave them out.

If an action calls another service, use `WithoutDatabaseTransactions` on its definition. The database then doesn't stay locked while you wait for an answer. [Actions](../actions/index.md#call-a-service) shows how.

## Testing the plugin

`halogentest.AssertPluginConforms` checks what the application checks at startup. It also compares the fixed data of each component with its JSON Schema.

Data that you load in a function is only known during a request, so check it with `halogentest.AssertRenderHookProps`. Then test your own code, such as who may download the list:

```go title="admin/plugins/stock_alerts_test.go"
import (
	"os"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

const lowStock = "/admin/stock-alerts/low-stock"

// TestStockAlertsConforms boots the panel with the plugin and checks what
// it registers against the contract and its components' schemas.
func TestStockAlertsConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, admin.Panel(), "stock-alerts", os.DirFS("../../resources/js/halogen"))
}

// TestAdminsDownloadTheProductsThatRunLow downloads the active products
// with fewer than 10 units, fewest first: the seed's studio headphones and
// a product with 3, which only an admin may list.
func TestAdminsDownloadTheProductsThatRunLow(t *testing.T) {
	client := tests.New(t)
	low := client.Create(factories.Product, func(product *models.Product) {
		product.Status = models.ProductStatusActive
		product.Stock = 3
	})

	client.Client.WithoutRedirects().Get(lowStock).AssertRedirect("/admin/login")
	staff := client.Create(factories.User.State(factories.Staff))
	client.ActingAs(&staff).Get(lowStock).AssertForbidden()
	admin := client.Create(factories.User)
	download := client.ActingAs(&admin).Get(lowStock).AssertOK().
		AssertHeader("Content-Type", "text/csv; charset=utf-8").
		AssertDownload("low-stock.csv")
	if want := "sku,name,stock\n" + low.SKU + "," + low.Name + ",3\nAUD-1003,Studio Monitor Headphones,8\n"; download.Body != want {
		t.Fatalf("the download is %q, want %q", download.Body, want)
	}
}

// TestTheNoticeCountsTheProductsThatRunLow reads the notice's props on the
// dashboard, as its schema describes them.
func TestTheNoticeCountsTheProductsThatRunLow(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	schema, err := os.ReadFile("../../resources/js/halogen/stock-alerts-notice.schema.json")
	if err != nil {
		t.Fatal(err)
	}

	page := client.ActingAs(&admin).Get("/admin").AssertOK()
	props := halogentest.AssertRenderHookProps(t, page, "StockAlertsNotice", schema).(map[string]any)
	if props["count"] != 1.0 || props["threshold"] != 10.0 || props["url"] != "http://example.com/admin/stock-alerts/low-stock" {
		t.Fatalf("the notice's props are %v", props)
	}
}

```

The test takes any panel that has the plugin, so you may add tenants or resources first. Its last argument is the directory with the JSON Schemas. The test fails if a component with fixed data has no schema there.

[Testing Plugins & APIs](../testing/plugins-and-apis.md) shows how to test a plugin on a panel of its own.

## Available methods

These belong to the plugin:

| Option | Method | Does |
|---|---|---|
| Name | `ID` | Name the plugin. |
| Format | `Schema` | Say which version of Halogen's data format it was built for. |
| Content | `Register` | Add the content to the panel. |
| Settings | `Install` | Read settings of the application. |
| Services | `Install` | Register migrations, listeners and commands. |
| Startup | `Boot` | Stop the application if something is wrong. |
| Own settings | `CheckSettings` | Check the values that the panel set. |
| Old rows | `OnPrune` | Delete them when the panel cleans up. |

| Schemas | An argument of the test | Say where the JSON Schemas are, for the test. |

These help you write one:

| Option | Method | Does |
|---|---|---|
| Place | `Placement`, with `Cluster` and `NavigationGroup` | Let the panel place your pages. |
| Group | `Placement.SidebarGroup` | Put other links in the same group. |
| Other plugins | `HasPlugin`, `PluginIDs` | Check for a plugin that yours builds on. |
| Lists | `ResourcesFunc` | Add columns, filters and actions to other resources. |
| Configured resource | `Placement` | Add a resource with a setting. |
| Panel | `Info` | Read what the panel has. |
| Records | `Records` | Read and change records as the user, with the resource's policy. |
| Typed address | `publicnetwork` | Call an address that a user typed, on the public internet alone. |
| Current plugin | `halogen.PluginOf` | Read the settings of the open panel. |
| Current panel | `CurrentPanel` | Know which panel is open. |
| Files | `NewEmbeddedAssetModule` | Load JavaScript from the plugin. |
| Styles | `Stylesheets` | Load CSS with the JavaScript. |
| File format | `Schema` | Say which version the JavaScript was built for. |
| Renderer | `RendererID` | Load a file only in the panels of one renderer. |
| Test | `halogentest.AssertPluginConforms` | Check the plugin. |
