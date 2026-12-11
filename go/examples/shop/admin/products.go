package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// slugPattern is what a slug that DeriveFrom writes matches: lowercase
// letters, marks and digits of any script, between single dashes, as "Café
// Crème" gives café-crème.
const slugPattern = `^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$`

// Products is the catalog: a list that searches the products by name, sorts
// them and filters them by status and category, with each one's price,
// stock and status, and the form that writes them, which an admin alone
// saves.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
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
					MaxLength(255).
					Regex(slugPattern).
					Unique(),
				form.NewTextInput(&p.Price).
					Prefix("$").
					Required().
					MinValue(0).
					Mask(schema.Mask{Money: &schema.MaskMoney{Thousands: ",", Decimal: ".", Precision: 2}}),
				form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Stock).
					MinValue(0).
					Default(0).
					Suffix("units").
					HelperText("Reordered below 10 units."),
				form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Label("Category").Required(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Description(&p.SKU).Sortable().Searchable(),
				table.NewTextColumn(&p.Price).Money("USD").Sortable(),
				table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
				table.NewTextColumn(&p.Status).
					Badge().
					Labels(statusLabels()...).
					Colors(statusColors()...).
					Sortable(),
			).Filters(
				table.NewSelectFilter(&p.Status).Options(statusOptions()...),
				table.NewRelationshipSelectFilter(&p.Category, "name").Label("Category"),
			)
		})
}

// statusOptions are a product's statuses as a filter offers them.
func statusOptions() []schema.SelectOption {
	var options []schema.SelectOption
	for _, status := range models.ProductStatuses {
		options = append(options, form.Option(string(status), status.Label()))
	}

	return options
}

// statusLabels are the labels of a product's statuses, as its list shows
// them.
func statusLabels() []schema.ValueLabel {
	var labels []schema.ValueLabel
	for _, status := range models.ProductStatuses {
		labels = append(labels, table.ValueLabel(status, status.Label()))
	}

	return labels
}

// statusColors are the colors of a product's statuses, as its list shows
// them.
func statusColors() []schema.ValueColor {
	var colors []schema.ValueColor
	for _, status := range models.ProductStatuses {
		colors = append(colors, table.ValueColor(status, status.Color()))
	}

	return colors
}
