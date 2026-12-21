// Package admin holds the samples of the page "MarkdownEditor"
// (docs/forms/rich-editor.md) that a panel's package holds.
package admin

//#region forms/rich-editor/markdown-editor-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose form ends in the team's notes on
// each.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20).Unique(),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name").Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
				// What the customer asked for, and what went out instead.
				form.NewMarkdownEditor(&o.Notes).
					ToolbarButtons(
						[]schema.MarkdownEditorTool{
							schema.MarkdownEditorToolBold,
							schema.MarkdownEditorToolItalic,
							schema.MarkdownEditorToolLink,
						},
						[]schema.MarkdownEditorTool{
							schema.MarkdownEditorToolBulletList,
							schema.MarkdownEditorToolOrderedList,
						},
					).
					MaxLength(5_000).
					ColumnSpanFull(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion forms/rich-editor/markdown-editor-1

var panels = halogen.For[models.User]()
