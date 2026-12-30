# Lenses

Give your team a second list of the same records, with its own URL, columns and query.

## Introduction

A lens is another list of the same records, with its own columns and query. For example, the Products list shows the whole catalog, while a **To restock** lens shows the active products that are running out, lowest stock first.

The policy is the same on both lists. If your team needs the same columns with one more condition, a [tab](../tables/tabs-and-saved-views.md) or a [filter](../tables/filters.md) on the main list may be enough.

## Adding a lens

Return the lenses from the `Lenses` method of your resource. Each one needs a name and a table with at least one column. This one also has a query:

```go title="admin/products.go" preview="The To restock list, with the products under ten units and the lowest stock first."
import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, with a list of the products to restock.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			View:    policies.ViewProduct,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Stock).Required().MinValue(0),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		}).
		Lenses(lowStock())
}

// The active products below 10 units, the next to restock.
func lowStock() *halogen.Lens[models.Product, models.User] {
	return panels.NewLens[models.Product]("low-stock").
		Label("To restock").
		Icon(schema.IconPackageMinus).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Description(&p.SKU).Searchable(),
				table.NewTextColumn(&p.Category.Name).Label("Category"),
				table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
			).DefaultSort(&p.Stock, table.SortDirectionAsc)
		}).
		Scope(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
			return query.WhereEq("status", models.ProductStatusActive).Where("stock", "<", 10)
		})
}

```

Links to the main list and its lenses appear beside the table, in the order you return them.

### Naming the lens

The name you pass to `NewLens` is part of the address. This lens is at `/admin/products/lenses/low-stock`. Write the name in kebab case, and use each name once per resource. It can't be the name of a tab on the main list, or a word that a record's address already uses, such as `edit` or `create`. A nested resource can't have it as its slug either.

By default, the label comes from the name. You may set another using the `Label` method, and add an icon using `Icon`.

### Choosing the records

By default, a lens lists every record that the main list can. To keep only some of them, use the `Scope` method. The query you receive already follows the [resource's scope](../users/authorization.md), and your conditions add to it. If the list depends on who is reading it, use `QueryFunc`, whose function also receives the context and the user. If you use both, both apply.

Tabs, summaries, selected rows and [exports](exporting.md) on this page follow the query too.

### Building the table

The lens has its own `Table`, which accepts the same columns, filters, tabs and groups as a resource's table. You can't make it `Reorderable`, because it only shows some of the records in that order.

You may set the starting order using `DefaultSort`. If you hide a column from some users with `VisibleFor` on the main table, do it here too. The lens doesn't copy that rule.

The widgets of the main list don't appear on a lens.

## Opening a record from a lens

A product opens at its usual address, `/admin/products/{slug}`, with the resource's form. Once its stock reaches ten, or it isn't active, it leaves this lens but stays in the main list.

## Testing a lens

A good test has a record on each side of the limit:

```go title="tests/products_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
)

func TestTheLowStockLensListsTheProductsToRestock(t *testing.T) {
	client := New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	stocked := func(units int) func(*models.Product) {
		return func(p *models.Product) { p.Status, p.Stock = models.ProductStatusActive, units }
	}
	low := client.Create(factories.Product, stocked(9))
	enough := client.Create(factories.Product, stocked(10))

	lens := client.ActingAs(&staff).Get("/admin/products/lenses/low-stock").AssertOK()

	halogentest.ReadList(t, lens).
		AssertCanSeeTableRecords(low.Slug).
		AssertCanNotSeeTableRecords(enough.Slug)
}

```

## Available methods

These methods define a lens and add it to its resource.

| Option | Method | Does |
|---|---|---|
| Registration | `Lenses` | Add lenses to a resource in order. |
| Name | `NewLens` | Create a lens and set the end of its URL. |
| Label | `Label` | Change the text of the link and the heading. |
| Icon | `Icon` | Add an icon to the link. |
| Table | `Table` | Choose the columns, filters and order. |
| Query | `Scope`, `QueryFunc` | Choose the records. |
