// Package admin holds the samples of the page "Toggle"
// (docs/forms/toggle.md) that a panel's package holds.
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/toggle/1

// FeaturedHelpForm says where the store shows a featured product.
func FeaturedHelpForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
	)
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

//#region forms/toggle/accepted

// GiftDeskForm takes gift orders alone, which the desk wraps.
func GiftDeskForm(o *models.Order) *form.Form {
	return form.New(
		form.NewToggle(&o.GiftWrap).Accepted(),
	)
}

//#endregion forms/toggle/accepted

//#region forms/toggle/declined

// UnpicturedForm keeps a product off the home page until its photos are in.
func UnpicturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).Declined(),
	)
}

//#endregion forms/toggle/declined
