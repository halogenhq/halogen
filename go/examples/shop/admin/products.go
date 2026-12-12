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
// them and filters them by status and category, with each one's photos,
// price, stock and status, and the form that writes them, which an admin
// alone saves. A product is written in a wide column, with its photos, its
// manual, its specifications and what search engines read of it, beside a
// narrow one that keeps its status and its place in the catalog in view.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		NavigationIcon("package").
		NavigationGroup(catalog).
		NavigationSort(1).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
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
						form.NewRichEditor(&p.Description).
							ToolbarButtons(
								[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
								[]schema.RichEditorTool{schema.RichEditorToolH2, schema.RichEditorToolH3, schema.RichEditorToolBulletList, schema.RichEditorToolOrderedList},
								[]schema.RichEditorTool{schema.RichEditorToolUndo, schema.RichEditorToolRedo},
							).
							ColumnSpanFull(),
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
					form.NewSection("Media").Schema(
						form.NewFileUpload(&p.Images).
							HiddenLabel().
							Image().
							Disk("public").
							Directory("products").
							Reorderable().
							MaxFiles(8),
						form.NewFileUpload(&p.Manual).
							Disk("public").
							Directory("manuals").
							AcceptedFileTypes("application/pdf").
							MaxSize(20_480).
							StoreFileNamesIn(&p.ManualName).
							Downloadable(),
						form.NewHidden(&p.ManualName),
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
							Colors(statusButtonColors(models.ProductStatuses)).
							Icons(statusIcons(models.ProductStatuses)).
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
				table.NewImageColumn(&p.Images).
					Label("Photos").
					Alt("Product photo").
					Disk("public").
					Square().
					Stacked().
					Limit(3),
				table.NewTextColumn(&p.Name).Description(&p.SKU).Sortable().Searchable(),
				table.NewTextColumn(&p.Price).Money("USD").Sortable(),
				table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
				table.NewTextColumn(&p.Status).
					Badge().
					Labels(statusLabels(models.ProductStatuses)...).
					Colors(statusColors(models.ProductStatuses)...).
					Sortable(),
			).Filters(
				table.NewSelectFilter(&p.Status).Options(statusOptions(models.ProductStatuses)...),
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
