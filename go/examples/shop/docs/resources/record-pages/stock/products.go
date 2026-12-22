// Package admin holds the Stock page of the page "Record Pages"
// (docs/resources/record-pages.md).
package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products gives each product its View page, its edit page and its Stock
// page, which the staff keep.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		//#region resources/record-pages/register
		RecordSubNavigation(
			panels.NewSubNavigation[models.Product]().View().Edit().Page(StockPage()),
		).
		//#endregion resources/record-pages/register
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#region resources/record-pages/1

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

//#endregion resources/record-pages/1

//#region resources/record-pages/policy

// Restock lets the whole team count a product's stock, though only an admin
// changes the catalog.
func Restock(*models.Product) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		return nil
	}
}

//#endregion resources/record-pages/policy

//#region resources/record-pages/url

// StockURL returns the URL of a product's Stock page.
func StockURL(ctx context.Context, products *Resource[models.Product], product *models.Product) (string, error) {
	view, err := products.ViewURL(ctx, product)
	if err != nil {
		return "", err
	}

	return view + "/stock", nil
}

//#endregion resources/record-pages/url

// SearchText is what the search engines read of a product.
type SearchText struct {
	Keywords *string `json:"keywords"`
}

// SearchPage shows a product's words for the search engines.
func SearchPage() *halogen.RecordPage[SearchText, models.Product, models.User] {
	//#region resources/record-pages/names
	return panels.NewRecordPage[SearchText, models.Product]("Search engines").
		Slug("seo").
		NavigationLabel("SEO").
		NavigationIcon(schema.IconSearch).
		MaxContentWidth(schema.Width3XL).
		//#endregion resources/record-pages/names
		MountFunc(func(_ context.Context, _ *models.User, product *models.Product) (*SearchText, error) {
			return &SearchText{Keywords: product.Keywords}, nil
		}).
		Form(func(s *SearchText) *form.Form {
			return form.New(form.NewTextInput(&s.Keywords))
		}).
		//#region resources/record-pages/heading
		HeadingFunc(func(_ context.Context, _ *models.User, product *models.Product, _ *SearchText) string {
			return product.Name + " on search engines"
		})
	//#endregion resources/record-pages/heading
}
