// Package admin holds the forms of the page "MorphToSelect"
// (docs/forms/relationship-select.md).
package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/docs/forms/relationship-select/morph-to-select/models"
)

//#region forms/relationship-select/morph-to-select-banner-form

// BannerForm picks what a banner opens.
func BannerForm(b *models.Banner) *form.Form {
	return form.New(
		form.NewMorphToSelect(&b.Target,
			form.NewMorphToSelectType(func(p *models.Product) *string { return &p.Name }),
			form.NewMorphToSelectType(func(c *models.Category) *string { return &c.Name }),
		).Label("Opens"),
	)
}

//#endregion forms/relationship-select/morph-to-select-banner-form

// NotesForm says what the banner's target is for.
func NotesForm(b *models.Banner) *form.Form {
	return form.New(
		//#region forms/relationship-select/morph-to-select-notes
		form.NewMorphToSelect(&b.Target,
			form.NewMorphToSelectType(func(p *models.Product) *string { return &p.Name }),
			form.NewMorphToSelectType(func(c *models.Category) *string { return &c.Name }),
		).
			Label("Opens").
			Hint("Home page").
			HelperText("Customers land here when they click the banner."),
		//#endregion forms/relationship-select/morph-to-select-notes
	)
}

// ActiveProductsForm offers the products that the store sells.
func ActiveProductsForm(b *models.Banner) *form.Form {
	return form.New(form.NewMorphToSelect(&b.Target,
		//#region forms/relationship-select/morph-to-select-active-products
		form.NewMorphToSelectType(func(p *models.Product) *string { return &p.Name }).
			Label("Catalog product").
			Scope(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
				return query.WhereEq("status", models.ProductStatusActive)
			}).
			SearchableColumns(func(p *models.Product) []any { return []any{&p.Name, &p.SKU} }).
			OptionDescriptionFunc(func(_ context.Context, product *models.Product) string { return product.SKU }),
		//#endregion forms/relationship-select/morph-to-select-active-products
	))
}

// TypeModalsForm picks a product from the products' table, and creates or
// edits a category in place.
func TypeModalsForm(b *models.Banner) *form.Form {
	return form.New(form.NewMorphToSelect(&b.Target,
		//#region forms/relationship-select/morph-to-select-type-modals
		form.NewMorphToSelectType(func(p *models.Product) *string { return &p.Name }).TableSelect(),
		form.NewMorphToSelectType(func(c *models.Category) *string { return &c.Name }).CreateOptionForm().EditOptionForm(),
		//#endregion forms/relationship-select/morph-to-select-type-modals
	))
}

//#region forms/relationship-select/morph-to-select-carousel-form

// CarouselForm picks what each slide of the carousel opens.
func CarouselForm(c *models.Carousel) *form.Form {
	return form.New(form.NewRepeater(&c.Slides).Schema(func(s *models.Slide) []form.Component {
		return []form.Component{
			form.NewTextInput(&s.Heading).Required().MaxLength(80),
			form.NewMorphToSelect(&s.Target,
				form.NewMorphToSelectType(func(p *models.Product) *string { return &p.Name }),
				form.NewMorphToSelectType(func(c *models.Category) *string { return &c.Name }),
			),
		}
	}))
}

//#endregion forms/relationship-select/morph-to-select-carousel-form
