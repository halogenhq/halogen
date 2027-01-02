# Authorization

Decide what each user may do, which records they may reach, and which fields they may see or change.

## Introduction

Once a user is in your panel, you decide what they may do there. Each resource has a policy, with one method for each operation. In this example, everyone may list the products, and only an admin may change them:

```go title="policies/products.go"
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewAnyProducts lets the whole team list the products.
func ViewAnyProducts() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

// CreateProduct lets an admin add a product.
func CreateProduct() auth.Ability[models.User] {
	return keepsCatalog
}

// UpdateProduct lets an admin change a product.
func UpdateProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

// DeleteProduct lets an admin delete a product.
func DeleteProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

// keepsCatalog allows the admins, who keep the catalog.
func keepsCatalog(_ context.Context, user *models.User) error {
	if user.Role == models.RoleAdmin {
		return nil
	}

	return auth.Deny("Only an admin changes the catalog.")
}

```

You pass the policy to the resource, with the `Policy` method. Halogen then hides the buttons that a user may not press. It asks the policy again on the server, so sending the request by hand is refused too.

The answer may change while a user is working. If they lose the right to edit while a form is open, the save fails.

A policy is one of three tools, and you may use them together:

- A **policy** decides what a user may do with a record.
- A **scope** decides which records exist for them at all.
- A **field rule** decides which values they see, and which they may change.

To choose who may open the panel in the first place, read about [panel access](index.md). For every question that a policy may answer, read the [policies page](policies.md).

## Writing a policy

### Checking the record

Some answers depend on the record. For example, an order may only ship while it is still open. The policy receives the order, so you may look at it:

```go title="admin/orders.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// ShipOrder checks whether an order can still ship.
func ShipOrder(order *models.Order) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if order.Status.IsOpen() {
			return nil
		}
		return auth.Deny("Only a pending or processing order ships.")
	}
}

// OrderPolicy lets the team take and edit orders and reserves deletion for admins.
func OrderPolicy() halogen.Policy[models.Order, models.User] {
	return halogen.Policy[models.Order, models.User]{
		ViewAny: policies.ViewAnyOrders,
		Create:  policies.CreateOrder,
		Update:  policies.UpdateOrder,
		Delete: func(*models.Order) auth.Ability[models.User] {
			return func(_ context.Context, user *models.User) error {
				if user.Role == models.RoleAdmin {
					return nil
				}
				return auth.Deny("Only an admin deletes an order.")
			}
		},
	}
}

```

`ShipOrder` isn't part of the policy, as Halogen doesn't know it. You call it from the `Authorize` method of the [action](../actions/index.md) that ships the order.

When a user selects several records, such as ten orders to delete, Halogen checks each one. If your policy queries the database, it does so once for each record.

### Explaining a refusal

You may answer with a plain yes or no. To tell the user why, answer with `auth.Deny` and a sentence, as in the examples above. The user reads it when they try.

How the answer looks depends on the request:

| The user | Gets |
|---|---|
| Opens a page | An error page with your sentence and the status `403`. |
| Saves a create or an edit form | A redirect back to the form, with your sentence in a toast. They keep what they typed. |
| Runs an action, such as **Delete** | An error page with your sentence and the status `403`. If the action [changes the row right away](../actions/results-and-undo.md#optimistic), the page stays open, the row goes back and a toast shows your sentence. |
| Sends a request to the [HTTP API](../ai-and-api/http-api.md) | A `403` with your sentence in `detail`. |

So a test of a refused save checks for a redirect, and that nothing changed in the database. To get the error page for a save too, [turn the toasts off](../panels/index.md#errors).

If the user shouldn't know that the record exists, use `auth.DenyAsNotFound`. A `404` then takes the place of the `403`, and a refused save says that the record is gone. Nobody reads your sentence.

While `APP_DEBUG` is on, the error page of a resource also names the method to check, such as `OrderPolicy::view_any`. A rule of the whole panel may have refused before the method ran. With `APP_DEBUG=false`, the browser gets no name.

An ability returns `nil` to allow. For a plain yes or no, use `auth.Allow` with a condition. If a query fails, return its error.

## Limiting the records a user reaches

### Changing the query

Sometimes a user shouldn't see a record at all. You may narrow the resource's query using the `QueryFunc` method. In this example, archived products only exist for the admins:

```go title="admin/products.go"
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose archived products are the admins' to see:
// to the staff they don't exist.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Product], user *models.User) (*model.Builder[models.Product], error) {
			if user.Role == models.RoleAdmin {
				return query, nil
			}
			return query.Where("status", "!=", models.ProductStatusArchived), nil
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

```

A function that needs the query alone goes to `Scope`, as in `Scope(models.Published)`. If you use both, both apply. When `QueryFunc` returns an error, the request fails with it.

The list, the search, every page of a record and every save start from this query. If a user opens the address of a record outside it, they get a `404`.

A filter or a tab isn't a scope. It only helps a user find records, and they may remove it.

The scope also applies to selects. If another form picks a product, it only offers the products that the user may reach. Halogen checks this again on save, so sending the ID of another product is refused. For this to work, register the product resource in the same panel.

### Using the scope in your own code

If you count or report on records yourself, start from the resource's `ScopedQuery` method. A query on the model would also count the records that the user can't see:

```go title="admin/stock.go"
import "context"

// RunningOut counts the products that the user on ctx sees that are running
// out.
func RunningOut(ctx context.Context) (int, error) {
	query, err := Products().ScopedQuery(ctx)
	if err != nil {
		return 0, err
	}

	return query.Where("stock", "<", 10).Count(ctx)
}

```

If the resource belongs to a [tenant](tenancy.md), call this method inside the tenant's pages. It then only returns that tenant's records.

This query ignores what the user searched or filtered on the list. In a widget, you may use `Context.Scope` for the scope and `TableQuery` for the list's filters, as the [widgets page](../widgets/index.md) shows.

## Limiting the fields

### Hiding a field

A user may read a customer without seeing their phone number. You may hide a field from some users using the `VisibleFor` method:

```go title="admin/customers.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// The staff ship to a customer's address; only an admin calls them.
var viewPhone = ability.New("ContactDetailsPolicy", "view_phone", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
})

// ContactForm shows the customer's phone number to admins.
func ContactForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required().MaxLength(255),
		form.NewTextInput(&c.Phone).Tel().MaxLength(32).VisibleFor(viewPhone),
	)
}

```

The value never leaves the server, so the user can't find it in the page's source either. If the phone number is also a column of the table or an entry of the View page, call the same method there.

:::warning
Other ways of hiding a field only change how the page looks. A column that disappears on a phone, or a field that depends on [another field](../forms/conditional-fields.md), still sends its value.
:::

### Making a field read-only

If a user may see a value but not change it, use the `EditableFor` method. In this example, the staff see the status, and don't see the shipping date:

```go title="admin/orders.go" preview="An order form as the staff see it: a Number field, a locked Status field, and no shipping date."
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

func setsStatus() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// StatusForm lets the admins alone set the status and the shipping date.
func StatusForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Required().MaxLength(20),
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).EditableFor(setsStatus),
		form.NewDateTimePicker(&o.ShippedAt).VisibleFor(setsStatus),
	)
}

```

If a request changes a field that the user may not change, Halogen ignores that value. It isn't validated or saved, and on the Create page the field's default isn't saved either. This stays so if you call `DehydratedWhenHidden` on the field.

### Hiding several fields

You may put the fields in a section, and call `VisibleFor` once on the section:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ShipmentForm shows the whole section to the admins alone.
func ShipmentForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSection("Shipment").VisibleFor(setsStatus).Schema(
			form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
			form.NewDateTimePicker(&o.ShippedAt),
		),
	)
}

```

### Setting a value on the server

Some values shouldn't come from the browser, such as the time an order was placed. The `FillOnCreateFunc` method of a hidden field sets the value as the record is created:

```go title="admin/orders.go"
import (
	"context"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// PlacementForm dates the order on the server as it is created.
func PlacementForm(o *models.Order) *form.Form {
	return form.New(
		form.NewHidden(&o.PlacedAt).FillOnCreateFunc(func(ctx context.Context) (time.Time, error) {
			return date.Now(ctx).UTC(), nil
		}),
	)
}

```

### Locking a whole form or table

To stop edits to some records, such as delivered orders, use the resource's `FormLockedFunc` method. It returns the reason, or an empty string to leave the form open. The page on [editing records](../resources/editing-records.md) shows an example. Saving a locked record gets a `409`. Your policy still decides who may delete it or run its actions.

To let some users read a table without its actions, use the table's `ReadOnlyFor` method. The rows then have no checkboxes or buttons, and running one of the actions gets a `403`. An action that the View or Edit page also offers still runs. The [table layout page](../tables/layout.md) shows an example.

## Validating by user

A user may be allowed to edit an order, but not to choose every status. You may add rules that depend on the user with the resource's `RulesFunc` method. In this example, only an admin may cancel an order:

```go title="admin/orders.go" preview="A Status select with Cancelled chosen, and an error below it saying that the selected status is invalid."
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lets the whole team set an order's status, but only an admin
// cancels one.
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
			return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).Required())
		}).
		RulesFunc(func(o *models.Order) *models.OrderStatus { return &o.Status }, cancelledByAdmins).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// cancelledByAdmins keeps the staff from cancelling an order.
func cancelledByAdmins(ctx context.Context, _ *models.Order) ([]validation.Rule, error) {
	if auth.User[models.User](ctx).Role == models.RoleAdmin {
		return nil, nil
	}

	return []validation.Rule{rule.NotIn(models.OrderStatusCancelled)}, nil
}

```

These rules run after the field's own rules. The method also receives the saved order, or `nil` on the Create page. If a rule names a field that isn't in the form, the panel fails to boot.

## Reading and granting abilities

You may let an admin choose what each role may do, instead of writing it in the code. For this, each check has a name, such as `ProductPolicy::update`. You save the names that a role has, and answer from them.

### Naming a check

The checks of a policy already have names. A check of your own needs one too, such as who may see a cost. Name it with `ability.New`. If it needs the record, use `ability.NewRecord`, and pass it where a record is known, such as the `VisibleFor` method of a [record page](../resources/record-pages.md):

```go title="admin/products.go"

// ViewCost lets an admin see what the shop pays for a product.
var ViewCost = ability.New("ProductPolicy", "view_cost", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
})

// ViewSupplier lets the staff see who delivers a product that is on sale.
var ViewSupplier = ability.NewRecord("ProductPolicy", "view_supplier", func(_ context.Context, user *models.User, product *models.Product) error {
	return auth.Allow(user.Role == models.RoleAdmin || product.Status == models.ProductStatusActive)
})

// Products shows a product's cost to the users whom ViewCost allows.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required(),
				form.NewTextInput(&p.Cost).Prefix("$").MinValue(0).VisibleFor(ViewCost),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

```

A name has two parts, `Owner::method`. The owner starts with a letter and has only letters, digits and underscores. The method is in snake case. If a name breaks these rules, the panel fails to boot.

A plain function has no name, so a role can't grant it. A policy's owner is the model's name followed by `Policy`, and you may set another with the `Owner` field. A page with a form takes the name of the ability that you pass to it. If you pass a plain function, or want another name, call `AccessAbility` on the page. An action already has a name, such as `MarkAsShipped::authorize`. Actions of one generic type share that name, so give each its own with `AbilityOwner` in its definition.

Two different checks can't share a name. If they do, the panel fails to boot. The message says which ones.

### Listing the names

To build the page where an admin edits a role, you need every name. The panel's `Abilities` method lists them, and `Allows` says what a user may do. This example writes one line for each:

```go title="admin/access.go"
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"

	"shop/models"
)

// AccessReport gives one line for each ability that the panel checks, with
// what it allows member.
func AccessReport(ctx context.Context, panel *halogen.Panel[models.User], member *models.User) ([]string, error) {
	var lines []string
	for _, ability := range panel.Abilities(ctx) {
		allowed, err := panel.Allows(ctx, member, ability)
		if err != nil {
			return nil, err
		}
		answer := "depends on the record"
		switch {
		case allowed == nil:
		case *allowed:
			answer = "allowed"
		default:
			answer = "denied"
		}
		lines = append(lines, fmt.Sprintf("%s: %s %s", ability.Label, ability.Name, answer))
	}

	return lines, nil
}

```

If a check needs a record, `Allows` can't answer it and returns `nil`. It does the same for a check that this panel doesn't know.

Each item also says where it belongs: the panel, a resource or a page. Use `Subject` and `Slug` to find what it protects, and `Label` to show its translated label. `Name` is the name to save, and `TakesRecord` says whether the check needs a record.

Save the name, not the label. A label changes with the user's language.

### Answering before the policies

To answer from the roles that you saved, use the panel's `AuthorizeFunc` method. Your function runs before the policy. In this example, a user with an unverified email address may not change the products:

```go title="admin/panel.go"
import (
	"context"
	"slices"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel keeps a team member whose email address isn't verified from
// changing the products.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		AuthorizeFunc(VerifiedCatalog).
		Resources(Products())
}

// VerifiedCatalog denies the changes to the products to a team member whose
// email address isn't verified, and lets the policies decide the rest.
func VerifiedCatalog(_ context.Context, user *models.User, ability halogen.PolicyAbility) (*bool, error) {
	changes := []string{"ProductPolicy::create", "ProductPolicy::update", "ProductPolicy::delete"}
	if slices.Contains(changes, ability.Name) && user.EmailVerifiedAt == nil {
		return new(false), nil
	}

	return nil, nil
}

```

Return a pointer to `true` to allow, a pointer to `false` to refuse, and `nil` to leave the answer to the policy. You may add several functions. They run in order, and the first one that answers wins.

:::warning
Your function doesn't receive the record. If you allow an operation here, the policy can't refuse it for one record. Leave the answer to the policy when the record matters.
:::

Your function doesn't run everywhere:

- It doesn't change which records a user reaches.
- It doesn't run for guests, for a table's `ReadOnlyFor`, or for [required second factors](multi-factor-authentication.md).
- In a panel with tenants, it may run before a tenant is chosen, so check `tenancy.ID` first.

If you write this as a plugin, you may add a button that edits a user's role to the application's users resource, using `ResourcesFunc`. It runs for every resource, so find the right one by the slug in its `Labels()`. The [plugins page](../plugins/build-a-plugin.md) shows how.

## Using Spatie's roles and permissions

The [Permissions plugin](https://halogenhq.dev/plugins/permissions) saves roles in the tables of Spatie's laravel-permission. It adds a page where an admin chooses the abilities of each role, and gives a user their roles on your users resource.

## Opening pages to guests

By default, a visitor has to log in. You may let anyone read some resources using the panel's `GuestAccess` method:

```go title="admin/panel.go"
GuestAccess().
Resources(Catalog())
```

This opens nothing yet. Each resource stays closed until its policy accepts a user who may be missing:

```go title="admin/catalog.go"
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

func isAdmin(user *models.User) bool {
	return user != nil && user.Role == models.RoleAdmin
}

// Catalog is what anyone may read of the catalog: the active products,
// logged in or not, and every product for an admin.
func Catalog() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Slug("catalog").
		Policy(halogen.Policy[models.Product, models.User]{
			Owner: "CatalogPolicy",
			GuestViewAny: func() auth.GuestAbility[models.User] {
				return func(context.Context, *models.User) error { return nil }
			},
			GuestView: func(product *models.Product) auth.GuestAbility[models.User] {
				return func(_ context.Context, user *models.User) error {
					return auth.Allow(isAdmin(user) || product.Status == models.ProductStatusActive)
				}
			},
			Create: policies.CreateProduct,
			Update: policies.UpdateProduct,
			Delete: policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		// Guests and the staff read the active products; admins see every
		// product.
		QueryFunc(func(_ context.Context, query *model.Builder[models.Product], user *models.User) (*model.Builder[models.Product], error) {
			if isAdmin(user) {
				return query, nil
			}
			return query.WhereEq("status", models.ProductStatusActive), nil
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Infolist(func(p *models.Product) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&p.Name),
				entries.NewTextEntry(&p.Category.Name).Label("Category"),
				entries.NewTextEntry(&p.Price).Money("USD"),
				entries.NewTextEntry(&p.Description).HTML(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable().Sortable(),
				table.NewTextColumn(&p.Category.Name).Label("Category"),
				table.NewTextColumn(&p.Price).Money("USD").Sortable(),
			)
		})
}

```

Use `GuestViewAny` and `GuestView`, with an `auth.GuestAbility`. A plain `auth.Ability` refuses a guest. The ability and `QueryFunc` both receive a `nil` user for a guest.

A guest may only open the list and the View page. If the resource has no infolist, the View page shows its form, so check every field in it. Guests don't get actions, saved views, widgets, or filters on a relationship. The dashboard and every change still need a login.

Except on a resource, a `QueryFunc` needs a user, so on a tab, a filter or a select it leaves a guest no records. A select then shows a guest no label for the chosen record. Use `Scope` for what everyone may see.

A panel with [tenants](tenancy.md) can't have guests, as a guest belongs to no tenant.

Test what a guest may open, and that the other pages stay closed:

```go title="tests/catalog_test.go"

// start returns Shop with a panel whose catalog guests read, beside the
// orders, which they don't.
func start(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = shop.ForProducts(catalog.Panel()).
			DatabaseNotifications(shop.Notifications).
			Resources(shop.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
	}))
}

func TestGuestsReadTheCatalogAlone(t *testing.T) {
	guest := start(t).Client.NewBrowser().WithoutRedirects()
	guest.Get("/admin/catalog").AssertOK()
	guest.Get("/admin/orders").AssertRedirect("/admin/login")
}

```

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Answer first | `AuthorizeFunc` | Answer before the policies, such as from roles. |
| Names | `ability.New`, `ability.NewRecord`, `AccessAbility` | Name a check of your own. |
| List | `Abilities`, `Allows` | List the checks, and ask one for a user. |
| Guests | `GuestAccess` | Let resources open to people without an account. |

These belong to a resource:

| Option | Method | Does |
|---|---|---|
| Policy | `Policy` | Decide what each user may do. |
| Records | `Scope`, `QueryFunc` | Choose the records that a user reaches. |
| Your own query | `ScopedQuery` | Start a query from the records that a user reaches. |
| Rules | `RulesFunc` | Add validation that depends on the user. |
| Lock | `FormLockedFunc` | Stop changes to some records. |

These belong to fields, columns, entries and tables:

| Option | Method | Does |
|---|---|---|
| Hidden | `VisibleFor` | Leave the value out for some users. |
| Read-only | `EditableFor` | Show a field that some users can't change. |
| Set on the server | `FillOnCreateFunc` | Set a value as the record is created. |
| Read-only table | `ReadOnlyFor` | Remove a table's actions for some users. |
