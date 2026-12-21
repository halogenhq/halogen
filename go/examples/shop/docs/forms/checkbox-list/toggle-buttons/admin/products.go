// Package admin holds the forms/checkbox-list examples for Go Shop.
package admin

//#region forms/checkbox-list/toggle-buttons-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

var colors = map[string]schema.Color{
	"draft": schema.ColorGray, "active": schema.ColorSuccess, "archived": schema.ColorWarning,
}

var icons = map[string]schema.Icon{
	"draft": schema.IconPencil, "active": schema.IconCircleCheck, "archived": schema.IconArchive,
}

// Products returns the shop's product resource.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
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
				form.NewTextInput(&p.Slug).DeriveFrom(&p.Name, schema.DeriveTransformSlug).Required().Unique(),
				form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
				form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id").Required(),
				form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).
					Colors(colors).Icons(icons).Default(models.ProductStatusDraft).Grouped(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/checkbox-list/toggle-buttons-1

//#region forms/checkbox-list/toggle-buttons-3

// OrderStatus builds the order form.
func OrderStatus(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-3

//#region forms/checkbox-list/toggle-buttons-4

// GiftWrap builds the order form.
func GiftWrap(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.GiftWrap).Boolean().Grouped(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-4

//#region forms/checkbox-list/toggle-buttons-5

var newsletterIcons = map[string]schema.Icon{
	"new_arrivals": schema.IconSparkles, "offers": schema.IconBadgePercent, "back_in_stock": schema.IconPackageCheck,
}

// Newsletters builds the customer form.
func Newsletters(c *models.Customer) *form.Form {
	return form.New(
		form.NewToggleButtons(&c.Newsletters).EnumOptions(models.Newsletters...).Icons(newsletterIcons).Multiple(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-5

//#region forms/checkbox-list/toggle-buttons-6

// ColoredButtons builds the product form.
func ColoredButtons(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Colors(colors),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-6

//#region forms/checkbox-list/toggle-buttons-7

// StatusIcons builds the product form.
func StatusIcons(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Icons(icons),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-7

//#region forms/checkbox-list/toggle-buttons-8

// CompactChoices builds the customer form.
func CompactChoices(c *models.Customer) *form.Form {
	return form.New(
		form.NewToggleButtons(&c.Newsletters).EnumOptions(models.Newsletters...).Icons(newsletterIcons).
			Tooltips(models.NewsletterDescriptions()).HiddenButtonLabels().Multiple(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-8

//#region forms/checkbox-list/toggle-buttons-9

// CarrierUpdates builds the order form.
func CarrierUpdates(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).
			DisabledOptionsFunc(func(value string) bool { return value == "delivered" }),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-9

//#region forms/checkbox-list/toggle-buttons-10

// GroupedStatus builds the product form.
func GroupedStatus(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Grouped(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-10

//#region forms/checkbox-list/toggle-buttons-11

// StatusColumns builds the order form.
func StatusColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).Columns(2),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-11

//#region forms/checkbox-list/toggle-buttons-12

// DownColumns builds the order form.
func DownColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).
			Columns(2).GridDirection(schema.GridDirectionColumn),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-12

//#region forms/checkbox-list/toggle-buttons-13

// LargeChoices builds the product form.
func LargeChoices(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).
			Size(schema.ActionSizeLG).FullWidth(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-13

//#region forms/checkbox-list/toggle-buttons-14

// WideChoices builds the product form.
func WideChoices(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).FullWidth(),
	)
}

//#endregion forms/checkbox-list/toggle-buttons-14

var panels = halogen.For[models.User]()
