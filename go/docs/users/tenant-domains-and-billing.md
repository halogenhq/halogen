# Tenant Domains & Billing

Let users open and edit their stores, give each store its own domain, and ask it to subscribe.

## Introduction

Once your panel has [tenants](tenancy.md), such as the stores of our shop, a menu shows the current store and lets users switch to another. You may add your own links to it using the `TenantMenuItems` method. Create each link with `navigation.NewMenuItem`:

```go title="admin/panel.go"
Tenant[models.Store]().
TenantMenuItems(navigation.NewMenuItem("Storefront").
	URL("https://shop.example.com").
	OpenURLInNewTab().
	Icon(schema.IconStore))
```

You may also add a page to open a store, a page to edit it, a domain for each store, and a subscription.

## The tenant menu

When a user switches to another store, they stay on the same page. If they were looking at a single record, they go to its list instead, because the record belongs to the first store.

### Running an action from the menu

An item may also run a [panel action](../actions/index.md), such as one that refreshes the storefront. Create it with `navigation.NewActionMenuItem`:

```go title="admin/panel.go"
Tenant[models.Store]().
TenantMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(RefreshStorefront{})))
```

Users who may not run the action don't see it. Two actions in this menu can't have the same name, and a link always needs an address.

To show your own component around the menu, use the [render hooks](../customization/render-hooks.md) `schema.RenderHookTenantMenuBefore` and `schema.RenderHookTenantMenuAfter`. To show it inside, use `schema.RenderHookTenantMenuItemsBefore` and `schema.RenderHookTenantMenuItemsAfter`.

### Labelling the current store

You may show a short line above the store's name by adding a `CurrentTenantLabel` method to your store:

```go title="models/store.go"

// CurrentTenantLabel is the line above the store's name in the menu.
func (Store) CurrentTenantLabel(context.Context) string { return "Current store" }

```

### Hiding the other stores

If your users shouldn't switch from this menu, use `WithoutTenantSwitcher`. The menu keeps the current store and your own items:

```go title="admin/panel.go"
Tenant[models.Store]().
WithoutTenantSwitcher()
```

To remove the whole menu, use `WithoutTenantMenu`:

```go title="admin/panel.go"
Tenant[models.Store]().
WithoutTenantMenu()
```

Neither method takes access away. A user may still open their other stores by address.

## Opening a new store

You may let users open a store themselves. Create the page with this command:

```sh
laravel make:halogen-page RegisterStore --tenant-registration
```

If Halogen can't tell the model from the page's name, add `--model=Store`. Then write the form, and save the store:

```go title="admin/register_store.go" preview="A form with a Name field and a Slug field, both required."
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/tenancy"

	"shop/models"
)

// NewStore is what a new store starts with.
type NewStore struct {
	Name string `json:"name"`
	// Slug is the store's address in the panel, as /shops/{slug}.
	Slug string `json:"slug"`
}

// createStore lets the shop's admins open a store.
func createStore() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// RegisterStorePage returns the page that opens a store, at /shops/new.
func RegisterStorePage() *halogen.Page[NewStore, models.User] {
	return halogen.NewPage[NewStore]("Open a store", createStore).
		Slug("new").
		Form(func(p *NewStore) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).
					Required().
					Regex(`^[a-z0-9]+(?:-[a-z0-9]+)*$`).
					MaxLength(255).
					UniqueIn(func(s *models.Store) *string { return &s.Slug }),
			)
		}).
		SubmitFunc(func(ctx context.Context, user *models.User, data NewStore) (*halogen.Notification, error) {
			if tenancy.IsReservedSlug(data.Slug) {
				var invalid validation.Errors
				invalid.Add("slug", "This address is taken. Choose another.")
				return nil, &web.InputError{Fields: invalid}
			}
			store := models.Store{Name: data.Name, Slug: data.Slug}
			if err := model.Create(ctx, &store); err != nil {
				return nil, err
			}

			return nil, model.Attach(ctx, &store, user)
		}).
		RedirectFunc(func(ctx context.Context, _ *models.User, data NewStore) (string, error) {
			return tenancy.URL(ctx, &models.Store{Slug: data.Slug})
		})
}

```

This page is outside any store, at `/shops/new` in this example. When you write yours, take care of these:

- The slug becomes part of the address, so it must be unique. This form only accepts small letters, digits and dashes.
- The panel uses some words for addresses of its own, such as `new` and `login`. `tenancy.IsReservedSlug` tells you whether a slug is one of them. It doesn't know the slug of this page if you choose another than `new`, or the routes that you add yourself.

- Add the user to the store before you send them there with `tenancy.URL`. Otherwise they get a `404`.

## Editing the current store

The page that edits a store works the same way. Create it with `--tenant-profile`, and load the store that the user is working in:

```go title="admin/edit_store_profile.go"
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// StoreProfile is what the profile edits of the current store.
type StoreProfile struct {
	Name string `json:"name"`
}

// editStore lets the shop's admins edit the store of the request's URL.
func editStore() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// EditStoreProfilePage returns the current store's profile, at
// /shops/{store}/store.
func EditStoreProfilePage() *halogen.Page[StoreProfile, models.User] {
	return halogen.NewPage[StoreProfile]("Store profile", editStore).
		Slug("store").
		Form(func(p *StoreProfile) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		MountFunc(func(ctx context.Context, _ *models.User) (*StoreProfile, error) {
			store, err := models.CurrentStore(ctx)
			if err != nil {
				return nil, err
			}
			return &StoreProfile{Name: store.Name}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, profile StoreProfile) (*halogen.Notification, error) {
			store, err := models.CurrentStore(ctx)
			if err != nil {
				return nil, err
			}
			if err := model.Update(ctx, &store, db.Values{"name": profile.Name}); err != nil {
				return nil, err
			}
			return halogen.NewNotification("Saved").Status(schema.StatusSuccess), nil
		})
}

```

### Adding both pages to the panel

Register the pages using `TenantRegistration` and `TenantProfile`:

```go title="admin/panel.go"
Tenant[models.Store]().
TenantRegistration(RegisterStorePage()).
TenantProfile(EditStoreProfilePage())
```

The tenant menu links to each page for the users who may open it. The pages don't appear in the sidebar. Give the store's page another slug than the user's [profile](profile.md).

## Giving each store a domain

You may give each store its own address, such as `audio.shop.example.com`, instead of putting it in the path. Pass the pattern to `TenantDomain`:

```go title="admin/panel.go"
Tenant[models.Store]().
TenantDomain("{tenant}.shop.example.com")
```

The pattern is a host with at least two parts, without `https://` or a port. One whole part must be `{tenant}`, so `shop-{tenant}.example.com` doesn't work. Halogen replaces it with the store's route key, so you can't also use `TenantSlugAttribute` or `TenantRoutePrefix`.

Write each store's route key in lowercase letters, digits and hyphens, since it becomes part of a host.

You then need to prepare your server:

- Point the DNS of every store to your application, and serve them over TLS.
- Set `APP_URL` to the main address, such as `https://shop.example.com`. The login page and the page that opens a store stay there.
- Set `SESSION_DOMAIN` to `.shop.example.com`, so a user stays logged in on every store.

Your application also refuses hosts that it doesn't know. The main host isn't part of the wildcard, so list both of them:

```go title="bootstrap/hosts.go"
import (
	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/middleware"
)

// Hosts admits the application host and its stores.
func Hosts(m *laravel.Middleware, _ *config.Config) {
	m.Replace(middleware.TrustHosts{Hosts: []string{"shop.example.com", "*.shop.example.com"}})
}

```

Pass this function to your application as the `Middleware` of `laravel.Options`.

:::warning
Only share the session cookie between hosts that you control.
:::

## Asking for a subscription

### Adding a billing page

If your stores pay to use the panel, write a billing provider. It sends users to your payment service, and says whether their store has an active subscription:

```go title="billing/subscriptions.go"

// Subscriptions is the stores' billing: their subscriptions, and the payment
// service's portal.
type Subscriptions struct{}

func (Subscriptions) Billing(_ *web.Request, store *models.Store) *web.Response {
	return web.Redirect("https://billing.example.com/portal/" + store.Slug)
}

func (Subscriptions) IsSubscribed(ctx context.Context, store *models.Store) (bool, error) {
	return model.Query[models.Subscription]().
		WhereEq("store_id", store.ID).
		Where("ends_at", ">", time.Now()).
		Exists(ctx)
}

```

Halogen calls the `Billing` method when a user opens the billing page. It calls `IsSubscribed` before it opens a page that needs a subscription.

Pass the provider to the panel using `TenantBillingProvider`:

```go title="admin/panel.go"
Tenant[models.Store]().
TenantBillingProvider(billing.Subscriptions{})
```

The tenant menu then has a **Billing** item. The page is at `billing` under the store's address, and you may change that using `TenantBillingRouteSlug`:

```go title="admin/panel.go"
Tenant[models.Store]().
TenantBillingProvider(billing.Subscriptions{}).
TenantBillingRouteSlug("subscription")
```

Use a single word of letters, digits, dashes and underscores that no page or resource uses yet.

### Closing the panel until a store pays

By default, a store may use the panel without a subscription. To change that, use `RequiresTenantSubscription`:

```go title="admin/panel.go"
Tenant[models.Store]().
TenantBillingProvider(billing.Subscriptions{}).
RequiresTenantSubscription()
```

If a store hasn't paid, its users can't open a page, save or run an action. Halogen sends them to the billing page with a `303` redirect and a message that says why. A JSON request gets a `402`. So does a request to the [HTTP API](../ai-and-api/http-api.md). A tool of the [MCP server](../ai-and-api/mcp-server.md) or the assistant gives the error `subscription_required`.

The billing page, logout, both profiles and the actions of the tenant menu stay open.

### Choosing which pages need it

A resource or a page may decide for itself. In this example, `WithoutTenantSubscription` keeps the categories open to every store:

```go title="admin/categories.go"
import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// Categories shares the shelves between every store, and stays open to a
// store that hasn't subscribed.
func Categories() *halogen.Resource[models.Category, models.User] {
	return shopCategories().
		WithoutTenantScope().
		WithoutTenantSubscription() // [!code ++]
}

```

To sell only some pages, leave the panel open and call `RequiresTenantSubscription` on those. A resource, a page with a form and a page with your own component all have both methods.

As soon as one of them says yes or no, the panel needs a billing provider.

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Menu items | `TenantMenuItems` | Add links and actions to the tenant menu. |
| Menu | `WithoutTenantSwitcher`, `WithoutTenantMenu` | Hide the other tenants, or the whole menu. |
| Pages | `TenantRegistration`, `TenantProfile` | Let users open a tenant and edit it. |
| Domain | `TenantDomain` | Give each tenant its own host. |
| Billing page | `TenantBillingProvider`, `TenantBillingRouteSlug` | Add the page and choose its address. |
| Subscription | `RequiresTenantSubscription` | Close the panel until a tenant pays. |

These belong to your own code:

| Option | Method | Does |
|---|---|---|
| Label | `CurrentTenantLabel` | Show a line above the tenant's name. |
| Billing | `Billing`, `IsSubscribed` | Answer the billing page, and say who has paid. |
| Reserved words | `tenancy.IsReservedSlug` | Check a slug against the words that the panel uses. |
| One page | `RequiresTenantSubscription`, `WithoutTenantSubscription` | Decide for one resource or page. |
