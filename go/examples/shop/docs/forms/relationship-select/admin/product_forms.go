package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/relationship-select/default

// AudioFirstForm starts a product in Audio, category 1, which most of the
// shop's products belong to.
func AudioFirstForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).
			Label("Category").
			Required().
			Default(1),
	)
}

//#endregion forms/relationship-select/default

//#region forms/relationship-select/4

// LinkedTagsForm chooses the tags that the product carries.
func LinkedTagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }),
	)
}

//#endregion forms/relationship-select/4

//#region forms/relationship-select/max-items

// LimitedTagsForm takes one to ten tags.
func LimitedTagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }).MinItems(1).MaxItems(10),
	)
}

//#endregion forms/relationship-select/max-items

//#region forms/relationship-select/5

// CategoryForm chooses the product's category from the category tree.
func CategoryForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTreeSelect(&p.CategoryID, &p.Category, &p.Category.Name, &p.Category.ParentID).
			Label("Category").
			Required(),
	)
}

//#endregion forms/relationship-select/5

//#region forms/relationship-select/10

// PicturedCategoryForm shows each category's image before its name.
func PicturedCategoryForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).
			Label("Category").
			Required().
			OptionImageFunc(func(c *models.Category) string {
				if c.Image == nil {
					return ""
				}
				return "/storage/" + *c.Image
			}),
	)
}

//#endregion forms/relationship-select/10

//#region forms/relationship-select/11

// ParentForm chooses a category's parent, never itself or one under it.
func ParentForm(c *models.Category) *form.Form {
	return form.New(
		form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID).
			Label("Parent").
			IgnoreRecord(),
	)
}

//#endregion forms/relationship-select/11

//#region forms/relationship-select/12

// TagsForm creates a tag that the shop lacks without leaving the product.
func TagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }).CreateOptionForm(),
	)
}

//#endregion forms/relationship-select/12
