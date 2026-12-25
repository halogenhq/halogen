package admin

//#region forms/repeater/builder-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories lets the team build a category's page from blocks.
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
				form.NewBuilder(&c.Page).
					Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields)).
					Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
					Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

func bannerFields(b *models.BannerBlock) []form.Component {
	return []form.Component{
		form.NewTextInput(&b.Heading).Required(),
		form.NewTextInput(&b.Subheading),
		form.NewFileUpload(&b.Image).Image().Disk("public"),
	}
}

func textFields(t *models.TextBlock) []form.Component {
	return []form.Component{form.NewMarkdownEditor(&t.Content).Required()}
}

func productFields(p *models.ProductBlock) []form.Component {
	return []form.Component{
		form.NewSelect(&p.ProductID).Relationship(&p.Product, &p.Product.Name).Label("Product").Required(),
		form.NewTextInput(&p.Note),
	}
}

//#endregion forms/repeater/builder-1

var panels = halogen.For[models.User]()
