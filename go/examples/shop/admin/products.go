package admin

import (
	"go.laravel.com/model"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/admin/plugins"
	"shop/models"
	"shop/policies"
)

// As DeriveFrom writes one: "Café Crème" gives café-crème.
const slugPattern = `^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$`

// Products is the catalog: a list that searches the products by name, sorts
// them and filters them by status and category, with each one's photos,
// price, stock, colors and status, and the form that writes them, which an admin
// alone saves. A product is written in a wide column, with its photos, its
// manual, its specifications and what search engines read of it, beside a
// narrow one that keeps its status and its place in the catalog in view.
// The whole team reads it on its View page: what the store shows, what it
// costs the shop, which only the admins receive, and what search engines
// read of it, which loads once its section shows. AI clients read the catalog
// and edit a product, such as its reorder point.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			View:    policies.ViewProduct,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		NavigationIcon(schema.IconPackage).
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
						form.NewTextInput(&p.Summary).
							Translatable().
							MaxLength(160).
							ColumnSpanFull(),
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
							Suffix("units"),
						//#region extending/build-a-plugin/reorder-point-field
						form.NewRelatedCustomField[models.Product](&p.ReorderBelow, "StockAlertsReorderPoint", plugins.ReorderPoints{}).
							Label("Reorder below").
							HelperText("Units. Empty for the shop's threshold.").
							Rules(rule.Min(1)).
							VisibleFor(policies.CreateProduct).
							DisabledWhen(form.Field(&p.Status).Eq(models.ProductStatusArchived)),
						//#endregion extending/build-a-plugin/reorder-point-field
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
							EnumColors(models.ProductStatuses...).
							EnumIcons(models.ProductStatuses...).
							Default(models.ProductStatusDraft).
							Grouped().
							HiddenLabel(),
						//#region reference/boot-errors/compile-errors-2
						form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
						//#endregion reference/boot-errors/compile-errors-2
					),
					form.NewSection("Organization").Schema(
						form.NewTreeSelect(&p.CategoryID, &p.Category, &p.Category.Name, &p.Category.ParentID).Label("Category").Required(),
						//#region forms/relationship-select/pivot-data
						form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }).Preload().PivotData(models.ProductTag{Curated: true}),
						//#endregion forms/relationship-select/pivot-data
					),
				),
			))
		}).
		Infolist(func(p *models.Product) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&p.Name).
					HiddenLabel().
					Size(schema.TextSizeLG).
					Weight(schema.FontWeightSemibold).
					ColumnSpanFull(),
				//#region forms/translatable-fields/entry
				entries.NewTextEntry(&p.Summary).
					Translatable().
					Placeholder("No summary").
					ColumnSpanFull(),
				//#endregion forms/translatable-fields/entry
				entries.NewImageEntry(&p.Images).
					Alt("Photo of the product").
					Disk("public").
					Stacked().
					Limit(4).
					Size(96).
					Placeholder("No photos").
					ColumnSpanFull(),
				entries.NewTextEntry(&p.Status).
					Badge().
					EnumLabels(models.ProductStatuses...).
					EnumColors(models.ProductStatuses...),
				entries.NewIconEntry(&p.Featured).
					Boolean().
					Labels(table.ValueLabel(true, "On the home page"), table.ValueLabel(false, "Not featured")),
				entries.NewTextEntry(&p.Category.Name).Label("Category"),
				entries.NewTextEntry(&p.SKU).Label("SKU").FontFamily(schema.FontFamilyMono).Copyable(),
				entries.NewTextEntry(&p.Price).Money("USD"),
				entries.NewTextEntry(&p.Cost).
					Money("USD").
					Placeholder("Not set").
					VisibleFor(policies.ViewProductCost),
				entries.NewTextEntry(&p.Stock).Numeric(0).Suffix(" units"),
				entries.NewRelatedTextEntry(&p.ReorderBelow).
					Label("Reorder below").
					Suffix(" units").
					Placeholder("The shop's threshold").
					VisibleFor(policies.CreateProduct),
				entries.NewColorEntry(&p.Colors).Placeholder("One color only").Wrap(),
				entries.NewTextEntry(&p.Description).
					HTML().
					Placeholder("Not written yet").
					ColumnSpanFull(),
				entries.NewKeyValueEntry(&p.Specifications).
					KeyLabel("Specification").
					Placeholder("No specifications").
					ColumnSpanFull(),
				form.NewSection("Search engines").Lazy().Collapsible().Schema(
					entries.NewTextEntry(&p.Keywords).
						Separator(",").
						Badge().
						Placeholder("No keywords").
						ColumnSpanFull(),
					entries.NewCodeEntry(&p.StructuredData).
						Label("Structured data").
						Language(schema.LanguageJSON).
						Copyable().
						Placeholder("None").
						ColumnSpanFull(),
				),
			)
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
				//#region forms/translatable-fields/column
				table.NewTextColumn(&p.Summary).
					Translatable().
					Sortable().
					Searchable().
					Placeholder("No summary").
					Toggleable(),
				//#endregion forms/translatable-fields/column
				table.NewTextColumn(&p.Price).Money("USD").Sortable(),
				table.NewTextInputColumn(&p.Stock).Suffix("units").Width("8rem").Sortable(),
				table.NewRelatedTextColumn[models.Product, *int]("reorder_below", plugins.ReorderPoints{}).
					Label("Reorder below").
					Placeholder("Default").
					VisibleFor(policies.CreateProduct),
				table.NewColorColumn(&p.Colors).Label("Comes in").Copyable().Wrap(),
				table.NewSelectColumn(&p.Status).EnumOptions(models.ProductStatuses...).Sortable(),
				table.NewToggleColumn(&p.Featured).OnIcon(schema.IconStar).OnColor(schema.ColorWarning),
			).Groups(table.NewGroup(&p.Category.Name).Collapsible()).Filters(
				table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...),
				table.NewRelationshipSelectFilter(&p.Category, &p.Category.Name).Label("Category"),
				//#region forms/translatable-fields/filter
				table.NewUntranslatedFilter(&p.Summary).Label("Summary not translated into"),
				//#endregion forms/translatable-fields/filter
				// The products to reorder, below 10 units.
				table.NewQueryFilter("low_stock").
					Label("Low stock").
					Toggle().
					Scope(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
						return query.WhereLt("stock", 10)
					}),
			)
		}).
		RecordActions(action.NewActionGroup(action.NewEditAction(), variant(), action.NewDeleteAction())).
		AI(func(*models.Product) *ai.Access { return ai.NewReadAccess().Update() })
}

func variant() *action.ReplicateAction {
	return action.NewReplicateAction().
		Label("Duplicate as a variant").
		MutateRecordDataFunc(func(data *form.FormData[models.Product], product *models.Product) {
			copied := data.Record()
			data.Set(&copied.Slug, product.Slug+"-variant")
			data.Set(&copied.SKU, product.SKU+"-V")
			data.Set(&copied.Status, models.ProductStatusDraft)
		})
}
