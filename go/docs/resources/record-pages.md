# Record Pages

Give a record its own pages for one task or for a table of related records, and link them in its sub-navigation.

## Introduction

A record has a View page and an Edit page. You may add more pages for it, each with its own address and permission. For example, a **Stock** page may let the whole team count a product's stock, although only an admin edits the product.

The links to a record's pages are its sub-navigation. You may add three kinds of link:

- a form for one task
- a table of related records
- the list of a [nested resource](nested-resources.md)

## Adding a page with a form

A record page has a form of its own. Describe the data of the form with a struct, since it often differs from the model. Then name the resource and the title using `NewRecordPage`:

```go title="admin/stock.go" preview="The form of the Stock page, with a field for the number of units."
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// StockLevel is what the Stock page edits.
type StockLevel struct {
	Stock int `json:"stock"`
}

// StockPage writes the units that the team counts on the shelf.
func StockPage() *halogen.RecordPage[StockLevel, models.Product, models.User] {
	return panels.NewRecordPage[StockLevel, models.Product]("Stock").
		NavigationIcon(schema.IconWarehouse).
		VisibleFor(Restock).
		Form(func(s *StockLevel) *form.Form {
			return form.New(
				form.NewTextInput(&s.Stock).
					MinValue(0).
					Suffix("units").
					HelperText("Count the shelf, then save."),
			)
		}).
		MountFunc(func(_ context.Context, _ *models.User, product *models.Product) (*StockLevel, error) {
			return &StockLevel{Stock: product.Stock}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, product *models.Product, level StockLevel) (*halogen.Notification, error) {
			if err := model.Update(ctx, product, db.Values{"stock": level.Stock}); err != nil {
				return nil, err
			}

			return halogen.NewNotification(product.Name + " restocked.").Status(schema.StatusSuccess), nil
		}).
		SubmitFor(Restock)
}

```

The page has three parts:

- `Form` builds the form from the usual [fields](../forms/fields.md).
- `MountFunc` reads the current values from the record when the page opens.
- `SubmitFunc` receives the validated data, writes it and returns the message to show.

If you return no message, your team sees "Saved". If you leave out `SubmitFunc`, the form is read-only.

Like the Edit page, a record page refuses to save over [someone else's change](editing-records.md#stale-saves).

The page writes the record itself, so the resource's save hooks don't run. The change still dispatches [`RecordUpdated`](../reference/events.md) and appears in the [activity log](activity-log.md), unless the resource turns the log off.

### Adding the page to the sub-navigation

A page only opens once you add it to the resource. List the record's pages in the order you want using the `RecordSubNavigation` method:

```go title="admin/products.go"
RecordSubNavigation(
	panels.NewSubNavigation[models.Product]().View().Edit().Page(StockPage()),
).
```

`View` and `Edit` are the two standard pages. `Page` adds a page of your own, and `Resource` adds the list of a [nested resource](nested-resources.md#linking-from-the-parents-pages). Users only see the links they may open.

### Deciding who can open and save a page

By default, a user who can view the record can open the page, and a user who can update the record can save it. You may ask for another ability. Here the policy has a `restock` ability, so your team can count stock without permission to update the product:

```go title="policies/stock.go"

// Restock lets the whole team count a product's stock, though only an admin
// changes the catalog.
func Restock(*models.Product) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		return nil
	}
}

```

`VisibleFor` names the ability that opens the page, and `SubmitFor` names the one that saves it. To open the page, a user must also be able to view the product. If they may open it but not save it, the form is read-only.

### Changing the name, URL and width

By default, the title gives the page its URL and the text of its link.

You may change each part, along with the icon and the width of the content:

```go title="admin/search.go"
return panels.NewRecordPage[SearchText, models.Product]("Search engines").
	Slug("seo").
	NavigationLabel("SEO").
	NavigationIcon(schema.IconSearch).
	MaxContentWidth(schema.Width3XL).
```

This page opens at `/admin/products/{slug}/seo`. The slug can't be one that the record already uses, such as `edit`.

To change the text of the save button, call `SubmitLabel("Save the count")`.

### Writing the heading

By default, the heading is the page's title. You may build one from the record and the form's data using the `HeadingFunc` method:

```go title="admin/search.go"
HeadingFunc(func(_ context.Context, _ *models.User, product *models.Product, _ *SearchText) string {
	return product.Name + " on search engines"
})
```

### Linking to the page

To link to the page from an action or a notification, pass the record to the page's Pass the record to the page's `URL`:

```go title="admin/links.go"

// StockURL returns the URL of a product's Stock page.
func StockURL(ctx context.Context, product *models.Product) (string, error) {
	return StockPage().URL(ctx, product)
}

```

## Using selects, unique rules and uploads

A page's form may use relationship selects and file uploads. This **Shelf** page moves a product to another category and stores its manual:

```go title="admin/shelf.go" preview="The form of the Shelf page, with the SKU of a product, its category and an upload for the manual."
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Shelf is where a product sits, and the manual that comes with it.
type Shelf struct {
	SKU        string           `json:"sku" db:"sku"`
	CategoryID int64            `json:"category_id"`
	Manual     *string          `json:"manual"`
	Category   *models.Category `json:"category,omitzero" model:"belongs_to"`
}

// ShelfPage moves a product to another category under another SKU, with its
// manual.
func ShelfPage() *halogen.RecordPage[Shelf, models.Product, models.User] {
	return panels.NewRecordPage[Shelf, models.Product]("Shelf").
		NavigationIcon(schema.IconWarehouse).
		Form(func(s *Shelf) *form.Form {
			return form.New(
				form.NewTextInput(&s.SKU).
					Label("SKU").
					Required().
					MaxLength(32).
					UniqueIn(func(p *models.Product) *string { return &p.SKU }),
				form.NewSelect(&s.CategoryID).Relationship(&s.Category, &s.Category.Name).Label("Category").Required(),
				form.NewFileUpload(&s.Manual).
					Disk("public").
					Directory("manuals").
					AcceptedFileTypes("application/pdf"),
			)
		}).
		MountFunc(func(_ context.Context, _ *models.User, product *models.Product) (*Shelf, error) {
			return &Shelf{SKU: product.SKU, CategoryID: product.CategoryID, Manual: product.Manual}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, product *models.Product, shelf Shelf) (*halogen.Notification, error) {
			return nil, model.Update(ctx, product, db.Values{
				"sku":         shelf.SKU,
				"category_id": shelf.CategoryID,
				"manual":      shelf.Manual,
			})
		})
}

```

- **Unique values**: the form's data isn't a table, so name the column to check using the `UniqueIn` method. It ignores the product you're editing.
- **Uploads**: an uploaded file belongs to this page and this field. Another form can't save it.
- **Relationship selects**: register a resource for the related model in the panel. The options follow that resource's scope and policy.

The form can't call the server while your team types. If you use any of these, the panel doesn't start:

- `AfterStateUpdated` on a field
- `AfterValidation` on a wizard step
- a server action inside the form
- a form that creates or edits a select's option

## Showing related records on their own page

A [relation manager](managing-relationships.md) usually sits below the record's form. If a customer has many orders, you may give the table a page of its own using the `Relation` method:

```go title="admin/customers.go"
RecordSubNavigation(
	panels.NewSubNavigation[models.Customer]().View().Edit().Relation(OrdersManager()),
)
```

The orders of customer 12 are then at `/admin/customers/12/orders`. The last part is the relation's name with dashes, so `support_tickets` becomes `support-tickets`.

To open the page, a user needs permission to view the customer and to list orders. The orders' policy decides what they can change there. If the manager's `VisibleFunc` hides it for a customer, the page has no link and its address answers `404`.

### Linking to the related records

To link to this page from an action or a notification, use the resource's `RelationURL` method. Pass the customer and the manager:

```go title="admin/links.go"

// OrdersURL returns the URL of a customer's Orders page.
func OrdersURL(ctx context.Context, customers *Resource[models.Customer], customer *models.Customer) (string, error) {
	return customers.RelationURL(ctx, customer, OrdersManager())
}

```

This links to the request's panel. Use `RelationURLIn` to choose another one.

If the resource has no page for the manager, you get an error.

## Moving the sub-navigation

By default, the links are in a column before the content. You may move them for every record in the panel using the `SubNavigationPosition` method:

```go title="admin/panel.go"
SubNavigationPosition(schema.SubNavigationPositionTop)
```

`Top` shows the links as tabs above the content, which suits a short list. `End` puts the column after the content.

## Available methods

These methods build a record's pages and arrange their links.

| Option | Method | Does |
|---|---|---|
| Sub-navigation | `RecordSubNavigation`, `NewSubNavigation` | List the record's pages in order. |
| Standard pages | `View`, `Edit` | Link to the View and Edit pages. |
| Form page | `Page` | Add a page with a form. |
| Related records | `Relation`, `Resource` | Add a manager's page or a nested resource. |
| Position | `SubNavigationPosition` | Move the links in the whole panel. |
| Page | `NewRecordPage` | Declare a page with its title. |
| Form | `Form`, `MountFunc` | Build the form and read its values. |
| Save | `SubmitFunc` | Write the validated data. |
| Permission to open | `VisibleFor` | Check another ability than the resource's View. |
| Permission to save | `SubmitFor` | Check another ability than the resource's Update. |
| URL | `Slug`, `URL` | Change the path or link to the page. |
| Related records' URL | `RelationURL`, `RelationURLIn` | Link to a manager's page. |
| Link | `NavigationLabel`, `NavigationIcon` | Change the link's text and icon. |
| Heading | `HeadingFunc` | Write the heading from the record. |
| Width | `MaxContentWidth` | Limit the width of the content. |
| Button | `SubmitLabel` | Change the text of the button. |
