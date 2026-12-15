package admin

//#region tutorial/products/9
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

const slugPattern = `^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$`

// Products lists the catalog and edits a product on its own page.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		NavigationIcon(schema.IconPackage).
		NavigationGroup("Catalog").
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
					),
				),
				form.NewGroup().WithoutGrow().Schema(
					form.NewSection("Status").Schema(
						form.NewToggleButtons(&p.Status).
							EnumOptions(models.ProductStatuses...).
							Colors(buttonColors(models.ProductStatuses)).
							Icons(buttonIcons(models.ProductStatuses)).
							Default(models.ProductStatusDraft).
							Grouped().
							HiddenLabel(),
						form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
					),
					form.NewSection("Organization").Schema(
						form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id").Label("Category").Required(),
					),
				),
			))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Description(&p.SKU).Sortable().Searchable(),
				table.NewRelationshipTextColumn(&p.Category, "name").Label("Category"),
				table.NewTextColumn(&p.Price).Money("USD").Sortable(),
				table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
				table.NewTextColumn(&p.Status).
					Badge().
					Labels(statusLabels(models.ProductStatuses)...).
					Colors(statusColors(models.ProductStatuses)...).
					Sortable(),
			).Filters(
				table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...),
				table.NewRelationshipSelectFilter(&p.Category, "name").Label("Category"),
			)
		})
}

//#endregion tutorial/products/9
