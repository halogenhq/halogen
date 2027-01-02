// Package admin holds the samples of the page "Toggle Buttons"
// (docs/forms/toggle-buttons.md).
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/checkbox-list/toggle-buttons-4

// GiftWrap asks whether the order is a gift.
func GiftWrap(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.GiftWrap).Boolean().Grouped(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-4

//#region forms/checkbox-list/toggle-buttons-dependent

// methodsFor returns the methods for an order, which may be a gift. An
// express order leaves before anyone can wrap it.
func methodsFor(_ context.Context, parents []string) ([]schema.SelectOption, error) {
	methods := []schema.SelectOption{
		{Value: "standard", Label: "Standard"},
		{Value: "pickup", Label: "Pickup"},
	}
	if giftWrap := parents[0] == "true"; !giftWrap {
		methods = append(methods, schema.SelectOption{Value: "express", Label: "Express"})
	}

	return methods, nil
}

// GiftShipping offers the methods that a gift may ship by.
func GiftShipping(o *models.Order) *form.Form {
	return form.New(
		form.NewToggle(&o.GiftWrap),
		form.NewToggleButtons(&o.ShippingMethod).OptionsFunc(methodsFor, &o.GiftWrap),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-dependent

//#region forms/checkbox-list/toggle-buttons-5

var newsletterIcons = map[string]schema.Icon{
	"new_arrivals": schema.IconSparkles, "offers": schema.IconBadgePercent, "back_in_stock": schema.IconPackageCheck,
}

// Newsletters signs a customer up for any of the newsletters.
func Newsletters(c *models.Customer) *form.Form {
	return form.New(
		form.NewToggleButtons(&c.Newsletters).EnumOptions(models.Newsletters...).Icons(newsletterIcons).Multiple(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-5

//#region forms/checkbox-list/toggle-buttons-6

var colors = map[string]schema.Color{
	"draft": schema.ColorGray, "active": schema.ColorSuccess, "archived": schema.ColorWarning,
}

// ColoredButtons gives each status a color of its own.
func ColoredButtons(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Colors(colors),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-6

//#region forms/checkbox-list/toggle-buttons-7

var icons = map[string]schema.Icon{
	"draft": schema.IconPencil, "active": schema.IconCircleCheck, "archived": schema.IconArchive,
}

// StatusIcons puts an icon before each status.
func StatusIcons(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Icons(icons),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-7

//#region forms/checkbox-list/toggle-buttons-8

// CompactChoices shows the icons alone, each named by its tooltip.
func CompactChoices(c *models.Customer) *form.Form {
	return form.New(
		form.NewToggleButtons(&c.Newsletters).EnumOptions(models.Newsletters...).Icons(newsletterIcons).
			Tooltips(models.NewsletterDescriptions()).HiddenButtonLabels().Multiple(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-8

//#region forms/checkbox-list/toggle-buttons-9

// CarrierUpdates leaves the delivered status to the carrier.
func CarrierUpdates(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).
			DisabledOptionsFunc(func(_ context.Context, value string) bool { return value == "delivered" }),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-9

//#region forms/checkbox-list/toggle-buttons-10

// GroupedStatus joins the buttons into one control.
func GroupedStatus(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Grouped(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-10

//#region forms/checkbox-list/toggle-buttons-11

// StatusColumns shows the statuses in two columns.
func StatusColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).Columns(2),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-11

//#region forms/checkbox-list/toggle-buttons-12

// DownColumns fills the first column before the second.
func DownColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).
			Columns(2).GridDirection(schema.GridDirectionColumn),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-12

//#region forms/checkbox-list/toggle-buttons-13

// LargeChoices makes the buttons easier to press.
func LargeChoices(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).
			Size(schema.ActionSizeLG),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-13

//#region forms/checkbox-list/toggle-buttons-14

// WideChoices stretches the buttons across the form.
func WideChoices(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).FullWidth(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-14

//#region forms/checkbox-list/toggle-buttons-default

// DraftFirst starts a product as a draft.
func DraftFirst(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).
			Default(models.ProductStatusDraft),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-default

//#region forms/checkbox-list/toggle-buttons-default-with

// PublishedByOwner publishes the owner's product at once, and leaves a
// staff member's for review.
func PublishedByOwner(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).
			DefaultFunc(func(ctx context.Context) (models.ProductStatus, error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return models.ProductStatusActive, nil
				}
				return models.ProductStatusDraft, nil
			}),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-default-with
