# Tenancy

Keep the records of each store, team or company apart in one panel, and let users switch between them.

## Introduction

One panel may serve several groups that must not see each other's records. Our shop may have several stores, for example, each with its own team and its own coupons. In Halogen, each of these groups is a tenant.

You tell the panel which model is the tenant using the `Tenant` method:

```go title="admin/panel.go"
Tenant[models.Store]()
```

Every page then belongs to one store, and has the store in its address, such as `/shops/audio/orders`. A menu lets the user switch to another store.

All stores share one database. Halogen tells their records apart by the [store that owns each one](#ownership), and doesn't give a store a database of its own.

## Setting up the models

Give the store a name and a logo with two methods. Then add two methods to the user, which say which stores they may open. This example keeps the members of each store in a `store_user` table:

```go title="models/store.go"
import (
	"context"
	"time"

	"go.laravel.com/model"
)

// Store is a shop with its own team.
type Store struct {
	model.Model

	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Slug      string    `json:"slug"`
	Logo      *string   `json:"logo"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
	Users     []User    `json:"users,omitzero" model:"belongs_to_many"`
}

// RouteKeyName gives the store its address.
func (Store) RouteKeyName() string { return "slug" }

// TenantName labels the store in the switcher.
func (s Store) TenantName() string { return s.Name }

// TenantAvatarURL supplies the store's logo when it has one.
func (s Store) TenantAvatarURL() *string { return s.Logo }

func (u *User) stores() *model.Builder[Store] {
	stores := model.Query[Store]()
	if u.Role == RoleAdmin {
		return stores
	}
	return stores.WhereRelationEq("users", "users.id", u.ID)
}

// Tenants lists the shops this team member can enter.
func (u *User) Tenants(ctx context.Context) ([]Store, error) {
	return u.stores().OrderBy("name").OrderBy("id").Get(ctx)
}

// CanAccessTenant checks membership even on a direct visit.
func (u *User) CanAccessTenant(ctx context.Context, store *Store) (bool, error) {
	return u.stores().WhereEq("id", store.ID).Exists(ctx)
}

```

- `TenantName` and `TenantAvatarURL` are what the menu shows. The logo is optional.
- `Tenants` lists the user's stores, in the order of the menu.
- `CanAccessTenant` says whether the user may open one store. Halogen asks on every request, so a bookmark stops working once a user leaves the store.

In this example, an admin may open every store without being a member.

The store's address comes from the model's route key, which is its slug here. Give the slug a unique index.

### Choosing the first store

After login, the panel opens the first store of the list. You may open another one with a `DefaultTenant` method on the user, beside the ones above. This example opens the oldest store:

```go title="models/store.go"

// DefaultTenant opens the panel on the oldest of the user's stores.
func (u *User) DefaultTenant(ctx context.Context) (*Store, error) {
	stores, err := u.stores().OrderBy("created_at").OrderBy("id").Limit(1).Get(ctx)
	if err != nil || len(stores) == 0 {
		return nil, err
	}

	return &stores[0], nil
}

```

If you return `nil`, the panel opens the first store of the list.

A user without any store goes to the page that [opens a store](tenant-domains-and-billing.md#register-a-store), if your panel has it and they may use it. Otherwise they get a `403`.

### Choosing the first page

Inside a store, the user first sees the [dashboard](../widgets/dashboards.md). To send them to another page, such as the orders of that store, pass a function to the panel's `HomeURLFunc` method. [Panels](../panels/index.md) shows an example.

### Changing the address

If your model's route key is its ID, the address shows the ID. You may choose another column using `TenantSlugAttribute`, such as the slug.

To put a word in front of the store, use `TenantRoutePrefix`. With this example, the address becomes `/shops/store/audio`:

```go title="admin/panel.go"
Tenant[models.Store]().
TenantSlugAttribute(func(s *models.Store) *string { return &s.Slug }).
TenantRoutePrefix("store")
```

The prefix is a single word of letters, digits, dashes and underscores.

The login page, the page that [opens a store](tenant-domains-and-billing.md#register-a-store) and the [routes you add yourself](../panels/index.md) stay outside the store's address. The user's [profile](profile.md) is inside it, like the other pages.

You may also give each store [its own domain](tenant-domains-and-billing.md#domains).

## Reading the current store

Your own code often needs the store that the user is working in. You may load it from its key:

```go title="models/current_store.go"
import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/tenancy"
)

// CurrentStore loads the store selected by the request.
func CurrentStore(ctx context.Context) (Store, error) {
	id, ok := tenancy.Key[int64](ctx)
	if !ok {
		return Store{}, web.Errorf(404, "Store not found")
	}
	return model.Find[Store](ctx, id)
}

```

`tenancy.Key` returns `false` outside a store's page, or if the key has another type. Check it before you load the store.

To get the address of a store in the panel, use `tenancy.URL`. If you only need a text that identifies the store, such as in a log, use `tenancy.ID`.

If you write a [plugin](../plugins/build-a-plugin.md), you may not know whether the panel has tenants. Ask its `Info()`, which has a `HasTenancy` method and a `TenantModel` field with the type of the model.

A store that doesn't exist and a store that the user may not open both answer with a `404`.

### Running code on each request

You may run a middleware once the store is known, using the `TenantMiddleware` method. This one adds the store to every line of the log:

```go title="admin/panel.go"
import (
	"go.laravel.com/log"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/tenancy"

	"shop/models"
	"shop/policies"
)

// LogStore names the store on each line that the request logs.
func LogStore(r *web.Request, next web.Next) *web.Response {
	if store, ok := tenancy.ID(r); ok {
		return next(r.WithContext(log.With(r, "store", store)))
	}

	return next(r)
}

// LoggedPanel logs which store each request is for.
func LoggedPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Store]().
		TenantMiddleware(web.MiddlewareFunc(LogStore))
}

```

It runs after Halogen has checked that the user may open the store. The [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md) don't run it, so don't use it to decide who may do what.

## Saying who owns the records

Each resource with a model must say how its records belong to a store. If one doesn't, the panel fails to boot, so you can't forget it.

A user never reaches a record of another store. This is true for lists, searches, selects and saves. Your [own queries](#working-outside-a-request) are the exception. A list of records that the stores share shows, counts and totals the related records of the current store alone.

### By a column

The simplest way is a column with the store's key, such as `store_id`. Pass it to the resource as its `TenantOwnershipRelationship`:

```go title="admin/coupons.go"

func everyone(context.Context, *models.User) error { return nil }

func admins(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

// Coupons are the selected store's discount codes, which its admins write.
func Coupons() *halogen.Resource[models.Coupon, models.User] {
	return panels.NewResource[models.Coupon]().
		Policy(halogen.Policy[models.Coupon, models.User]{
			ViewAny: func() auth.Ability[models.User] { return everyone },
			Create:  func() auth.Ability[models.User] { return admins },
			Update:  func(*models.Coupon) auth.Ability[models.User] { return admins },
			Delete:  func(*models.Coupon) auth.Ability[models.User] { return admins },
		}).
		TenantOwnershipRelationship(func(c *models.Coupon) *int64 { return &c.StoreID }).
		RecordTitleAttribute(func(c *models.Coupon) *string { return &c.Code }).
		Form(func(c *models.Coupon) *form.Form {
			return form.New(
				form.NewTextInput(&c.Code).Required().MaxLength(32).Unique(),
				form.NewTextInput(&c.PercentOff).Integer().Required().MinValue(1).MaxValue(100),
			)
		}).
		Table(func(c *models.Coupon) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Code).Searchable(),
				table.NewTextColumn(&c.PercentOff).Suffix("%"),
			)
		})
}

```

Halogen fills the column when a user creates a coupon. The user can't choose it, so the panel fails to boot if a form field, a filter, or a searchable or editable column uses it.

### Through a parent

Some records have no column of their own. When a customer uses a coupon, that use belongs to the coupon, and the coupon belongs to the store. In this case, pass the relationship to the parent:

```go title="admin/redemptions.go"

// Redemptions are the coupons that the store's customers used.
func Redemptions() *halogen.Resource[models.Redemption, models.User] {
	return panels.NewResource[models.Redemption]().
		Policy(redemptionPolicy).
		TenantOwnershipRelationship(func(r *models.Redemption) **models.Coupon { return &r.Coupon }).
		Form(func(r *models.Redemption) *form.Form {
			return form.New(
				form.NewSelect(&r.CouponID).Relationship(&r.Coupon, &r.Coupon.Code).Required(),
				form.NewTextInput(&r.CustomerEmail).Email().Required(),
			)
		}).
		Table(func(r *models.Redemption) *table.Table {
			return table.New(table.NewTextColumn(&r.CustomerEmail))
		})
}

```

The parent needs a resource in the same panel, which says who owns it.

### By several stores

A supplier may deliver to two of your stores, but not to the third. If a join table links the records to the stores, pass that relationship:

```go title="admin/suppliers.go"

func everyone(context.Context, *models.User) error { return nil }

func admins(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

// Suppliers are the suppliers linked to the selected store.
func Suppliers() *halogen.Resource[models.Supplier, models.User] {
	return panels.NewResource[models.Supplier]().
		Policy(halogen.Policy[models.Supplier, models.User]{
			ViewAny: func() auth.Ability[models.User] { return everyone },
			Create:  func() auth.Ability[models.User] { return admins },
			Update:  func(*models.Supplier) auth.Ability[models.User] { return admins },
			Delete:  func(*models.Supplier) auth.Ability[models.User] { return admins },
		}).
		TenantOwnershipRelationship(func(s *models.Supplier) *[]models.Store { return &s.Stores }).
		RecordTitleAttribute(func(s *models.Supplier) *string { return &s.Name }).
		Form(func(s *models.Supplier) *form.Form {
			return form.New(
				form.NewTextInput(&s.Name).Required().MaxLength(255),
				form.NewTextInput(&s.Email).Email().Required(),
			)
		}).
		Table(func(s *models.Supplier) *table.Table {
			return table.New(
				table.NewTextColumn(&s.Name).Searchable(),
				table.NewTextColumn(&s.Email),
			)
		})
}

```

Halogen links a supplier that a user creates to the current store. If your own `CreateRecordFunc` already linked it, Halogen doesn't do it again.

### By every store

If all stores share the same records, such as the categories, say so using `WithoutTenantScope`:

```go title="admin/categories.go"
import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// Categories shares the shelves between every store.
func Categories() *halogen.Resource[models.Category, models.User] {
	return shopCategories().
		WithoutTenantScope() // [!code ++]
}

```

:::warning
Every store then sees and changes the same records. The resource's policy and query still apply.
:::

### From another service

A resource that [reads from another service](../resources/custom-data-sources.md) has no query for Halogen to limit. Read the current store's key in your code, and only return its records.

## Checking unique values

Two stores may both have a coupon named `WELCOME10`. The `Unique` rule of a field only looks at the current store, also in the form of a [relation manager](../resources/managing-relationships.md). Match it in your database, with a unique index on `store_id` and `code` together.

The rule also works for records that belong to several stores. It then looks at the records of the current store.

It doesn't work for records that belong to a store through a parent, and the panel fails to boot. Use `UniqueWhere` with your own conditions, or add a column for the store.

## Working outside a request

A queued action, an import or an export remembers the store it was started from. So does a job that your own code dispatches from a page.

A command or a scheduled task has no store. Enter each store using the panel's `InTenant` method, and pass on the context that it returns:

```go title="admin/coupon_counts.go"

// CouponCounts counts the coupons of each store, by the store's slug. The
// panel is the one that registers the resource.
func CouponCounts(ctx context.Context, panel *halogen.Panel[models.User], coupons *halogen.Resource[models.Coupon, models.User]) (map[string]int, error) {
	stores, err := model.Query[models.Store]().Get(ctx)
	if err != nil {
		return nil, err
	}
	counts := map[string]int{}
	for _, store := range stores {
		inStore, err := panel.InTenant(ctx, &store)
		if err != nil {
			return nil, err
		}
		query, err := coupons.ScopedQuery(inStore)
		if err != nil {
			return nil, err
		}
		if counts[store.Slug], err = query.Count(inStore); err != nil {
			return nil, err
		}
	}

	return counts, nil
}

```

:::warning
A query on your model isn't limited to the current store, also inside the panel. Start from the resource's [scoped query](authorization.md#reuse-the-scope-in-your-own-code) instead.
:::

[Testing Actions & Accounts](../testing/actions-and-accounts.md) shows how to check that one store can't reach the records of another.

A panel with tenants can't be [open to guests](authorization.md#guest-access), as a guest belongs to no store.

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Tenant | `Tenant` | Choose the model that the panel is split by. |
| Address | `TenantSlugAttribute`, `TenantRoutePrefix` | Choose the column and the word in the address. |
| Ask | `Info` | Tell whether a panel has tenants, and of which model. |
| Middleware | `TenantMiddleware` | Run code once the tenant is known. |
| Outside a request | `InTenant` | Enter a tenant from a command. |

These belong to your models:

| Option | Method | Does |
|---|---|---|
| Name and logo | `TenantName`, `TenantAvatarURL` | Show the tenant in the menu. |
| Membership | `Tenants`, `CanAccessTenant` | List a user's tenants, and check one. |
| First tenant | `DefaultTenant` | Choose the tenant that opens after login. |

These belong to a resource:

| Option | Method | Does |
|---|---|---|
| Owner | `TenantOwnershipRelationship` | Say how a record belongs to a tenant. |
| Shared | `WithoutTenantScope` | Share the records between all tenants. |

And these you may call in your own code:

| Option | Method | Does |
|---|---|---|
| Key | `tenancy.Key` | Read the current tenant's key. |
| Identity | `tenancy.ID` | Read a text that identifies the tenant. |
| Address | `tenancy.URL` | Get a tenant's address in the panel. |
