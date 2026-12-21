// Package admin holds the samples of the page "Builder"
// (docs/forms/repeater.md).
package admin

//#region forms/repeater/builder-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories is the catalog's shelves, each with its page on the store.
func Categories() *halogen.Resource[models.Category, models.User] {
	return panels.NewResource[models.Category]().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).Required().Unique(),
				form.NewBuilder(&c.Page).
					// A page opens with one banner at most.
					Block(form.NewBuilderBlock(models.PageBlockBanner, func(b *models.BannerBlock) []form.Component {
						return []form.Component{
							form.NewTextInput(&b.Heading).Required().MaxLength(80),
							form.NewTextarea(&b.Subheading).Rows(2).MaxLength(200),
							form.NewFileUpload(&b.Image).Image().Disk("public").Directory("categories"),
						}
					}).Icon(schema.IconImage).MaxItems(1)).
					Block(form.NewBuilderBlock(models.PageBlockText, func(t *models.TextBlock) []form.Component {
						return []form.Component{form.NewMarkdownEditor(&t.Content).HiddenLabel().Required()}
					}).Icon(schema.IconType)).
					Block(form.NewBuilderBlock(models.PageBlockProduct, func(p *models.ProductBlock) []form.Component {
						return []form.Component{
							form.NewSelect(&p.ProductID).Relationship(&p.Product, "name").
								Label("Product").
								Searchable().
								Required(),
							form.NewTextInput(&p.Note).MaxLength(80),
						}
					}).Icon(schema.IconPackage)).
					BlockIcons().
					AddActionLabel("Add a block").
					AddBetween().
					MaxItems(20).
					Collapsible().
					ColumnSpanFull(),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion forms/repeater/builder-1

var panels = halogen.For[models.User]()
