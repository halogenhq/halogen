# Panels

Create a panel, choose who may open it, and add pages, middleware and routes to it.

## Introduction

A panel is the admin area of your application. It has an address, a login page and a sidebar, and it holds the pages your team works with. This is the smallest one you can write:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets the team in, and React draws its pages.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New())
}

```

A panel needs two things:

- The first is a rule that decides who may open it, which is usually a method of a [policy](../users/authorization.md).
- The second is a [renderer](../getting-started/installation.md#choosing-a-renderer), which draws the pages in the browser with React, Vue or Svelte. Your server delivers its files, so you don't need Node.

To make the panel available, register it with your application:

List `admin.Panel()` in `laravel.Options.Packages` in `bootstrap/app.go`. The panel's address is its ID, so a panel called `admin` is at `/admin`.

If you run `laravel halogen:install`, it does all of this for you. The [installation guide](../getting-started/installation.md) explains each step.

## Adding pages to a panel

A panel starts empty. You add what your team needs, one line at a time:

```go title="admin/panel.go"
Dashboards(ShopDashboard()).
Resources(Orders()).
Pages(SettingsPage())
```

- A [resource](../resources/index.md) manages the records of a model, such as orders. Register it with `Resources`.
- A [page](custom-pages.md) holds anything else, such as settings. Register it with `Pages`, or with `CustomPages` if you draw it yourself.
- A [dashboard](../widgets/dashboards.md) shows numbers and charts. Register it with `Dashboards`.
- A [plugin](../plugins/index.md) adds features that someone else wrote. Register it with `Plugins`.

When your application starts, Halogen checks everything you registered. For example, if a link points to a resource that the panel doesn't have, the application stops with a message that tells you what to fix.

This is the panel of our example store, with its logo, its sidebar groups and its resources:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/savedviews"
	"halogenhq.dev/halogen/schema"

	"shop/admin/plugins"
	"shop/models"
	"shop/policies"
)

// panels declares what this package's panel shows its users.
var panels = halogen.For[models.User]()

type (
	// Resource is a resource of the records M in this package's panel.
	Resource[M any] = halogen.Resource[M, models.User]
	// Policy is what the panel's users may do with the records M.
	Policy[M any] = halogen.Policy[M, models.User]
)

// Panel returns the admin panel at /admin, which the whole team enters: its
// home is how the shop did over the last month, with the orders and the
// customers under Sales, the catalog's products, categories and tags under
// Catalog, the orders' lines, which the team reaches under their order, and
// the store's settings, which an admin changes. It wears the shop's logo,
// favicon and blue from the public directory. A member resets a forgotten
// password from the login page, keeps their name and password on their
// profile, where they turn on a second factor, codes from an authenticator
// app with recovery codes, codes by email or a passkey, and finds what waits
// for them, such as a product that runs low, behind the bell. Its pickers
// leave out the seconds, since orders are placed and shipped to the minute.
// Their AI clients read the shop through its MCP server, with a token from
// the profile or their consent.
// The Stock alerts plugin tells the admins at the end of the sidebar how
// many products run low, and downloads their list.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		BrandName("Shop").
		Renderer(react.New()).
		BrandLogo("/logo.svg").
		DarkModeBrandLogo("/logo-dark.svg").
		BrandLogoHeight("1.75rem").
		Favicon("/favicon.svg").
		NavigationGroups(
			navigation.NewGroup(sales).Icon(schema.IconShoppingCart),
			navigation.NewGroup(catalog).Icon(schema.IconStore),
		).
		PasswordReset().
		Profile(ProfilePage()).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
			App(accounts.NewAppAuthentication().Recoverable()).
			Email(accounts.NewEmailAuthentication()).
			Passkeys(accounts.NewPasskeyAuthentication())).
		FormDefaults(halogen.NewFormDefaults().WithoutSeconds()).
		// The store sells in English and Vietnamese, whatever language the team reads.
		ContentLocale("en", "English").
		ContentLocale("vi", "Vietnamese").
		TranslationDriver(translations{}).
		DatabaseNotifications(Notifications).
		SavedViews(savedviews.New("saved_views")).
		AccessTokens(AccessTokens).
		OAuth(OAuth).
		MCP(mcp.New()).
		// The team asks about the orders and the catalog in its own words, from
		// every page, once the environment names a provider.
		Conversations(Conversations).
		Screens(Screens).
		Assistant(assistant.New()).
		Dashboards(ShopDashboard()).
		Resources(Orders(), Customers(), Products(), Categories(), OrderItems(), Tags()).
		Pages(SettingsPage().Cluster(halogen.NewCluster("Store").NavigationIcon(schema.IconSettings))).
		Plugins(plugins.New())
}

```

## Changing the address

You may serve the panel at another path using the `Path` method:

```go title="admin/panel.go"
Path("/staff")
```

To serve it on a host of its own, use `Domain`. The panel then answers on that host only, so its path may be `/`:

```go title="warehouse/panel.go"
return halogen.NewPanel("warehouse", policies.ViewPanel).
	Domain("warehouse.example.com").
	Path("/").
	Renderer(react.New())
```

If the host is outside your `APP_URL`, add it to the application's `TrustHosts` middleware too.

## Choosing who may open the panel

The rule you pass to `NewPanel` runs for every logged-in user. If it refuses, the user sees a page that says they may not enter. If someone isn't logged in, they go to the login page first.

Each resource and page then has a rule of its own. You may read more about both on the [users page](../users/index.md).

## Choosing the first page

By default, the panel's address shows its home dashboard. If your team starts the day somewhere else, you may send them there instead.

For a page of the panel, pass a function to `HomeURLFunc`, as the [warehouse panel](#multiple-panels) below does to open on its orders. For any other address, use the `HomeURL` method:

```go title="admin/panel.go"
HomeURL("https://shop.example.com")
```

The logo leads to the same address. A panel can't have both a home URL and a home dashboard, and the application doesn't start if you set them together.

## Having more than one panel

One panel is enough for most teams. If admins and staff share their work, let [policies](../users/policies.md) decide what each of them may do. A second panel makes sense if a group needs its own address, its own first page or its own rule for who may enter.

If each of your customers needs the same pages with their own records, you don't need more panels. Use [tenancy](../users/tenancy.md) instead.

To create a second panel, run this command:

```bash tab="React" tab-group="renderer"
laravel make:halogen-panel Warehouse --renderer react
```

```bash tab="Svelte" tab-group="renderer"
laravel make:halogen-panel Warehouse --renderer svelte
```

```bash tab="Vue" tab-group="renderer"
laravel make:halogen-panel Warehouse --renderer vue
```

In our store, the warehouse team packs orders in a panel of their own. It opens on the list of orders and has its menu at the top:

```go title="warehouse/panel.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel returns the warehouse's panel at /warehouse, where the whole team
// packs and ships the orders, and which opens on their list.
func Panel() *halogen.Panel[models.User] {
	orders := admin.Orders()

	return halogen.NewPanel("warehouse", policies.ViewPanel).
		Renderer(react.New()).
		TopNavigation().
		HomeURLFunc(func(ctx context.Context, _ *models.User) (string, error) {
			return orders.IndexURL(ctx)
		}).
		Resources(orders, admin.Customers())
}

```

The first argument of `NewPanel` is the panel's ID. It is also the address, unless you set another one with `Path`.

Two panels can't share the same host and path.

### Linking to another panel

To link to a page of another panel, use `IndexURLIn` with that panel. The link stays correct when you change the panel's path or host:

```go title="admin/panel.go"

// Panel links its Sales group to the orders' list in the warehouse's panel.
func Panel() *halogen.Panel[models.User] {
	orders, packing := Orders(), warehouse.Panel()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(orders).
		NavigationItems(navigation.NewItem("Packing table").
			URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
				return orders.IndexURLIn(ctx, packing)
			}).
			Icon(schema.IconPackage).
			Group(sales))
}

```

A resource also has `CreateURLIn`, `EditURLIn` and `ViewURLIn`. Pages and dashboards have `URLIn`, and `URL` links within the same panel. For a custom page, use `halogen.PageURLIn` or `halogen.PageURL`.

### Sharing a page between panels

You may register the same page in two panels and give it another address and name in each. The page keeps its form and its access rule:

```go title="warehouse/panel.go"
Pages(admin.SettingsPage().Slug("rates").NavigationLabel("Rates"))
```

Each panel gets a page value of its own, so you may call any of the page's methods on it.

### Knowing which panel is open

If your code runs in more than one panel, it may ask which one it is in using `CurrentPanel`. In this example, the packer reads where the parcel goes, and the office reads its number:

```go title="admin/mark_as_shipped.go"
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"

	"shop/models"
)

// shippedMessage tells the packer where the parcel goes, and the office its
// number.
func shippedMessage(ctx context.Context, order *models.Order) string {
	panel := halogen.For[models.User]().CurrentPanel(ctx)
	if panel != nil && panel.ID() == "warehouse" {
		return fmt.Sprintf("Order #%s is on its way to %s.", order.Number, order.ShippingCountry)
	}

	return fmt.Sprintf("Order #%s shipped.", order.Number)
}

```

This also works in a job that you dispatch from the panel.

Outside a panel, such as in a command, `CurrentPanel` returns `nil`.

## Middleware

You may run your own code on every request to the panel. In this example, a middleware measures how long the server takes to answer:

```go title="metrics/timing.go"
import (
	"fmt"
	"time"

	"go.laravel.com/web"
)

// Timing reports how long the rest of the request took in the
// Server-Timing header.
type Timing struct{}

func (Timing) Handle(r *web.Request, next web.Next) *web.Response {
	started := time.Now()
	res := next(r)
	res.Header.Set("Server-Timing", fmt.Sprintf("app;dur=%d", time.Since(started).Milliseconds()))

	return res
}

```

Add it to the panel using the `Middleware` method:

```go title="admin/panel.go"
Middleware(metrics.Timing{})
```

It runs on every page, including the login page. The session and the user's language are already loaded by then.

:::warning
Halogen brings its own session, CSRF and Inertia middleware. Don't put the panel inside your application's web middleware group. Inertia would run twice, and every visit could fail with a `409` response.
:::

### Running after login

If your middleware needs a user who may open the panel, add it with `AuthMiddleware` instead. Here, the browser never stores the pages that only the team may see:

```go title="admin/panel.go"
Middleware(middleware.CacheHeaders{Private: true, NoCache: true}).
AuthMiddleware(middleware.CacheHeaders{Private: true, NoStore: true})
```

It runs before Halogen asks the user to verify their email or enter a second factor. If your panel lets [guests read some pages](../users/authorization.md), there may be no user on those requests, so check first.

In a panel with [tenants](../users/tenancy.md), use `TenantMiddleware` for code that needs the tenant. It runs once Halogen has checked that the user belongs to it.

:::warning
None of these run for the [HTTP API](../ai-and-api/http-api.md) or the [MCP server](../ai-and-api/mcp-server.md). Put a rule that they share in a [policy](../users/authorization.md).
:::

### Writing to the session

The page itself sends some requests, such as the ones that refresh a list. They only read the session, and anything you write there is lost. Ask `IsSessionReadOnly` before you write:

```go title="middleware/last_page.go"
import (
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
)

// RememberLastPage keeps the page that the user opened last.
type RememberLastPage struct{}

func (RememberLastPage) Handle(r *web.Request, next web.Next) *web.Response {
	if !halogen.IsSessionReadOnly(r) {
		r.Session().Put("last_page", r.FullURL())
	}

	return next(r)
}

```

## Adding your own routes

You may add routes under the panel's address using `AuthenticatedRoutes`. Only users who may open the panel can reach them. Guests go to the login page, and other users get a `403` response:

```go title="admin/panel.go"
import (
	"strconv"

	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// pendingOrders is GET /admin/pending-orders: how many orders wait for their
// payment.
func pendingOrders(r *web.Request) *web.Response {
	pending, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusPending).Count(r)
	if err != nil {
		return web.Fail(err)
	}

	return web.Text(strconv.Itoa(int(pending)))
}

func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		AuthenticatedRoutes(func(route *routing.Router) {
			route.Get("/pending-orders", pendingOrders)
		})
}

```

:::warning
Halogen checks that the user may open the panel, and nothing else. If your route reads a record, check in the handler that the user may see it.
:::

For a route that anyone may call, such as a status page, use `Routes` in the same way.

Your routes come before the resources, so avoid paths that a resource already uses. In a panel with tenants, they stay directly under the panel's address, without the tenant.

If a form validates against your route while the user types, add `.Precognitive()` to the route.

## Handling failed requests

If something fails during a save, the user sees a short message and keeps what they typed. You may change that message for a given status using the `ErrorNotification` method:

```go title="admin/panel.go"
ErrorNotification(
	http.StatusRequestEntityTooLarge,
	"Too large to save",
	"Each product photo must be under 8 MB. Resize it and try again.",
)
```

Pass a status that means an error. You can't change `422`, because validation errors appear on the fields themselves. If an error already carries a message for the user, such as a policy's refusal, they see that message instead.

If the session has expired, the message includes a **Log in** button. The user may log in and save again. If no answer comes, such as while your application restarts behind a proxy, a message says so and the user may try again.

If you prefer a full error page when a save fails, use `WithoutErrorNotifications`:

```go title="admin/panel.go"
WithoutErrorNotifications()
```

### Finding a failure in your logs

If the server itself fails, with a status of `500` or more, the message and the error page end with the ID of the request. Every line that the request writes to your log has the same ID, so a user can send it to you and you can search for it:

```text
level=ERROR msg="the disk is full" method=PATCH path=/admin/products/7 request_id=4bf92f3577b34da6a3ce929d0e0e4736
```

The response has the ID too, in its `X-Request-Id` header. If your load balancer sends that header with a request, the panel keeps its ID, as long as it has at most 128 letters, digits and `-`, `_`, `.` or `:`.

An error that the user can solve, such as a missing record or a refusal, shows no ID.

### Changing the refusal page

A user who opens a page they may not see gets an error page. You may use it to tell them whom to ask. This text appears when the refusal has no message of its own, and `APP_DEBUG` is off:

```go title="admin/panel.go"
Translations("en", []byte(`{
	"errors.descriptions.forbidden": "Ask an admin for access to this page."
}`))
```

The [languages page](languages.md) explains how to change any other text of the panel.

## Running code when the panel starts

To run something once when your application starts, use the `OnBoot` method. It runs after Halogen has checked the panel and started its plugins:

```go title="admin/panel.go"
OnBoot(func(panel halogen.PanelInfo) error {
	fmt.Println("The panel is ready at", panel.Path)

	return nil
})
```

If your function returns an error, the application doesn't start.

## Serving a panel without pages

If only scripts and AI clients use the panel, you may turn off its pages using `WithoutUI`. Turn on its [HTTP API](../ai-and-api/http-api.md), its [MCP server](../ai-and-api/mcp-server.md) or both:

```go title="admin/integrations.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/api"

	"shop/models"
	"shop/policies"
)

// Integrations serves the orders and the products to scripts alone, at
// /integrations/api, with no page, login or asset.
func Integrations() *halogen.Panel[models.User] {
	return halogen.NewPanel("integrations", policies.ViewPanel).
		WithoutUI().
		AccessTokens(AccessTokens).
		API(api.New()).
		DatabaseNotifications(Notifications).
		Resources(orders(), Customers(), OrderItems(), products(), Categories())
}

```

Such a panel can't have a renderer, pages, widgets or navigation. The application doesn't start if you add any.

## Where to go next

- Arrange the sidebar on the [navigation page](navigation.md), and set your logo and colors on the [appearance page](appearance.md).
- Build a [settings page or a page of your own](custom-pages.md).
- Send [notifications](notifications.md), and let your team search from the [command palette](command-palette.md).
- Show the panel in [another language or time zone](languages.md).
- Let open pages [follow each other's changes](realtime.md), or [write and discuss together](collaboration.md).

## Available methods

These are the methods on this page. The [panel methods page](../reference/panel-methods.md) lists every method of a panel.

| Option | Method | Does |
|---|---|---|
| Panel | `NewPanel` | Create a panel with its access rule and ID. |
| Renderer | `Renderer`, `WithoutUI` | Draw the pages, or serve only the API and MCP. |
| Address | `Path`, `Domain` | Set the path and the host. |
| Contents | `Resources`, `Pages`, `CustomPages`, `Dashboards`, `Plugins` | Register what the panel holds. |
| Options per panel | the methods of each value | Change a page or plugin in one panel. |
| First page | `HomeURL`, `HomeURLFunc` | Replace the home dashboard with an address. |
| Links | `IndexURLIn`, `CreateURLIn`, `EditURLIn`, `ViewURLIn`, `URL`, `URLIn`, `PageURL`, `PageURLIn` | Link to a page of this panel or another. |
| Current panel | `CurrentPanel` | Tell which panel is open. |
| Middleware | `Middleware`, `AuthMiddleware`, `TenantMiddleware` | Run code on every request, after login or under a tenant. |
| Session | `IsSessionReadOnly` | Tell whether a session write would be lost. |
| Routes | `Routes`, `AuthenticatedRoutes` | Add routes for everyone or for the panel's users. |
| Errors | `ErrorNotification`, `WithoutErrorNotifications` | Change the messages of failed requests or turn them off. |
| Start | `OnBoot` | Run code when the application starts. |
