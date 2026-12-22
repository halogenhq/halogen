package admin

//#region forms/repeater/builder-5
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// PickerForm offers the three blocks in two columns of a large picker.
func PickerForm(c *models.Category) *form.Form {
	return form.New(
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockBanner, func(b *models.BannerBlock) []form.Component {
				return []form.Component{form.NewTextInput(&b.Heading).Required()}
			})).
			Block(form.NewBuilderBlock(models.PageBlockText, func(t *models.TextBlock) []form.Component {
				return []form.Component{form.NewMarkdownEditor(&t.Content).Required()}
			})).
			Block(form.NewBuilderBlock(models.PageBlockProduct, func(p *models.ProductBlock) []form.Component {
				return []form.Component{form.NewSelect(&p.ProductID).Relationship(&p.Product, "name")}
			})).
			AddActionLabel("Add a block").
			BlockPickerColumns(2).
			BlockPickerWidth(schema.WidthLG),
	)
}

//#endregion forms/repeater/builder-5
