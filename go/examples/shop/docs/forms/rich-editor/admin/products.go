// Package admin holds the samples of the Go edition's page "RichEditor"
// (docs/go/forms/rich-editor.md) that a panel's package holds.
package admin

//#region forms/rich-editor/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose form ends in each product's description,
// written with headings, lists and links.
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
				form.NewTextInput(&p.Slug).Required().Unique(),
				form.NewTextInput(&p.SKU).Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).
					Required().
					Mask(schema.Mask{Money: &schema.MaskMoney{Thousands: ",", Decimal: ".", Precision: 2}}),
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Required(),
				form.NewRichEditor(&p.Description).
					ToolbarButtons(
						[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
						[]schema.RichEditorTool{schema.RichEditorToolH2, schema.RichEditorToolH3, schema.RichEditorToolBulletList, schema.RichEditorToolOrderedList},
						[]schema.RichEditorTool{schema.RichEditorToolUndo, schema.RichEditorToolRedo},
					).
					ColumnSpanFull(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/rich-editor/1

var panels = halogen.For[models.User]()
