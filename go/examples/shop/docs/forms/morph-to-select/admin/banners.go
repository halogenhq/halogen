// Package admin holds the forms of the Go edition's page "MorphToSelect"
// (docs/go/forms/morph-to-select.md).
package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/docs/forms/morph-to-select/models"
)

//#region forms/morph-to-select/banner-form

// BannerForm picks what a banner opens.
func BannerForm(b *models.Banner) *form.Form {
	return form.New(
		form.NewTextInput(&b.Heading).Required().MaxLength(80),
		form.NewMorphToSelect(&b.Target,
			form.NewMorphToSelectType[models.Product]("name"),
			form.NewMorphToSelectType[models.Category]("name"),
		).Label("Opens"),
	)
}

//#endregion forms/morph-to-select/banner-form

// ActiveProductsForm offers the products that the store sells.
func ActiveProductsForm(b *models.Banner) *form.Form {
	return form.New(form.NewMorphToSelect(&b.Target,
		//#region forms/morph-to-select/active-products
		form.NewMorphToSelectType[models.Product]("name").
			Label("Catalog product").
			QueryFunc(func(_ context.Context, query *model.Builder[models.Product], _ *models.User) *model.Builder[models.Product] {
				return query.WhereEq("status", models.ProductStatusActive)
			}).
			SearchableColumns("name", "sku").
			OptionDescriptionFunc(func(_ context.Context, product *models.Product) string { return product.SKU }),
		//#endregion forms/morph-to-select/active-products
	))
}

// TypeModalsForm picks a product from the products' table, and creates or
// edits a category in place.
func TypeModalsForm(b *models.Banner) *form.Form {
	return form.New(form.NewMorphToSelect(&b.Target,
		//#region forms/morph-to-select/type-modals
		form.NewMorphToSelectType[models.Product]("name").TableSelect(),
		form.NewMorphToSelectType[models.Category]("name").CreateOptionForm().EditOptionForm(),
		//#endregion forms/morph-to-select/type-modals
	))
}

//#region forms/morph-to-select/carousel-form

// CarouselForm picks what each slide of the carousel opens.
func CarouselForm(c *models.Carousel) *form.Form {
	return form.New(form.NewRepeater(&c.Slides).Schema(func(s *models.Slide) []form.Component {
		return []form.Component{
			form.NewTextInput(&s.Heading).Required().MaxLength(80),
			form.NewMorphToSelect(&s.Target,
				form.NewMorphToSelectType[models.Product]("name"),
				form.NewMorphToSelectType[models.Category]("name"),
			),
		}
	}))
}

//#endregion forms/morph-to-select/carousel-form
