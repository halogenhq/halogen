// Package admin holds the samples of the Go edition's page "Toggle"
// (docs/go/forms/toggle.md) that a panel's package holds.
package admin

//#region forms/toggle/1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose form says whether the store's home page
// features a product.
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
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).
					DeriveFrom(&p.Name, schema.DeriveTransformSlug).
					Required().
					Unique(),
				form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
				form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id").Required(),
				form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/toggle/1

//#region forms/toggle/3

// FeaturedForm features a new product unless the user switches it off.
func FeaturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).Default(true),
	)
}

//#endregion forms/toggle/3

//#region forms/toggle/4

// AdminsFeatureForm features an admin's new product unless they say
// otherwise.
func AdminsFeatureForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).DefaultFunc(func(ctx context.Context) (bool, error) {
			return auth.User[models.User](ctx).Role == models.RoleAdmin, nil
		}),
	)
}

//#endregion forms/toggle/4

//#region forms/toggle/5

// StarredForm draws a star in the switch's thumb, struck through while the
// product isn't featured.
func StarredForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).OnIcon(schema.IconStar).OffIcon(schema.IconStarOff),
	)
}

//#endregion forms/toggle/5

//#region forms/toggle/6

// ColoredForm colors the switch green while the product is featured and
// red while it isn't.
func ColoredForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).OnColor(schema.ColorSuccess).OffColor(schema.ColorDanger),
	)
}

//#endregion forms/toggle/6

//#region forms/toggle/7

// LabelAboveForm puts the switch under its label.
func LabelAboveForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).WithoutInline(),
	)
}

//#endregion forms/toggle/7

var panels = halogen.For[models.User]()
