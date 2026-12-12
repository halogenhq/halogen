// Package admin holds the samples of the Go edition's page "Validate input"
// (docs/go/forms/validation.md) that a panel's package holds.
package admin

//#region forms/validation/1
import (
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// slugPattern is what DeriveFrom's slug writes: lowercase letters, marks and
// digits of any script, between single dashes.
const slugPattern = `^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$`

// Products is the catalog, whose form checks each product's name, slug, SKU
// and price before it writes them.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).
					DeriveFrom(&p.Name, schema.DeriveTransformSlug).
					Required().
					MaxLength(255).
					Regex(slugPattern).
					Unique(),
				form.NewTextInput(&p.SKU).
					Label("SKU").
					Required().
					MaxLength(32).
					Rules(rule.AlphaDash).
					Unique(),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/validation/1

//#region forms/validation/5

// UppercaseSKUForm requires an SKU in capitals, which no setter of the
// field checks.
func UppercaseSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Rules(rule.Uppercase))
}

//#endregion forms/validation/5

//#region forms/validation/8

// LiveSKUForm checks the SKU, its uniqueness included, as the user leaves
// the field.
func LiveSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Required().MaxLength(32).Unique().LiveValidation())
}

//#endregion forms/validation/8
