package admin

import (
	"go.laravel.com/model"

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
// saves. A product is written in a wide column, with its specifications and
// what search engines read of it, beside a narrow one that keeps its status
// and its place in the catalog in view.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewFlex().From(schema.ContainerSize3XL).Schema(
				form.NewGroup().Schema(
					form.NewSection("Details").Columns(2).Schema(
						form.NewTextInput(&p.Name).Required().MaxLength(255),
						form.NewTextInput(&p.Slug).
							DeriveFrom(&p.Name, schema.DeriveTransformSlug).
							Required().
							MaxLength(255).
							Regex(slugPattern).
							Unique(),
						form.NewKeyValue(&p.Specifications).
							KeyLabel("Specification").
							KeyPlaceholder("Weight").
							ValuePlaceholder("250 g").
							ColumnSpanFull(),
					),
					form.NewSection("Pricing & inventory").Columns(3).Schema(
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
					),
					form.NewSection("Sale").Columns(2).Schema(
						form.NewTextInput(&p.SalePrice).Prefix("$").MinValue(0),
						form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
							Label("Runs").
							MinutesStep(15),
					),
					form.NewSection("Search engines").Collapsible().Schema(
						form.NewCodeEditor(&p.StructuredData).
							Label("Structured data").
							Language(schema.LanguageJSON).
							HelperText("JSON-LD that the product page adds to its own."),
					),
				),
				form.NewGroup().WithoutGrow().Schema(
					form.NewSection("Status").Schema(
						form.NewToggleButtons(&p.Status).
							EnumOptions(models.ProductStatuses...).
							Colors(statusButtonColors()).
							Icons(statusIcons()).
							Default(models.ProductStatusDraft).
							Grouped().
							HiddenLabel(),
						form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
					),
					form.NewSection("Organization").Schema(
						form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id").Label("Category").Required(),
						form.NewBelongsToManySelect(&p.Tags, "name").Preload(),
					),
				),
			))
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
				// The products to reorder, below 10 units.
				table.NewQueryFilter("low_stock").
					Label("Low stock").
					Toggle().
					QueryFunc(func(query *model.Builder[models.Product], _ *models.User) *model.Builder[models.Product] {
						return query.WhereLt("stock", 10)
					}),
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

// statusButtonColors are the colors of a product's statuses by their
// values, as its status buttons show the chosen one.
func statusButtonColors() map[string]schema.Color {
	colors := map[string]schema.Color{}
	for _, status := range models.ProductStatuses {
		colors[string(status)] = status.Color()
	}

	return colors
}

// statusIcons are the icons of a product's statuses by their values, as its
// status buttons show them.
func statusIcons() map[string]schema.Icon {
	icons := map[string]schema.Icon{}
	for _, status := range models.ProductStatuses {
		icons[string(status)] = status.Icon()
	}

	return icons
}
