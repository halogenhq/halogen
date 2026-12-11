package admin

import (
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/tags-input/3

// KeywordsForm keeps a product's search words in its text column, joined
// by commas.
func KeywordsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSeparatedTagsInput(&p.Keywords, ",").
			HelperText("Words shoppers search for, such as \"earbuds\"."),
	)
}

//#endregion forms/tags-input/3

//#region forms/tags-input/4

// SplitTagsForm adds a tag on a comma or a space as well as on Enter.
func SplitTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).SplitKeys(schema.SplitKeyComma, schema.SplitKeySpace),
	)
}

//#endregion forms/tags-input/4

//#region forms/tags-input/5

// HashTagsForm shows a # before each tag, which the tag doesn't hold.
func HashTagsForm(c *models.Customer) *form.Form {
	return form.New(form.NewTagsInput(&c.Tags).TagPrefix("#"))
}

//#endregion forms/tags-input/5

//#region forms/tags-input/6

// CustomerTagsForm shows " customer" after each tag, which the tag doesn't
// hold.
func CustomerTagsForm(c *models.Customer) *form.Form {
	return form.New(form.NewTagsInput(&c.Tags).TagSuffix(" customer"))
}

//#endregion forms/tags-input/6

//#region forms/tags-input/7

// ColoredTagsForm draws the tags' chips in the info color.
func ColoredTagsForm(c *models.Customer) *form.Form {
	return form.New(form.NewTagsInput(&c.Tags).TagPrefix("#").Color(schema.ColorInfo))
}

//#endregion forms/tags-input/7

//#region forms/tags-input/8

// OneWordTagsForm takes tags of one word, up to 20 characters.
func OneWordTagsForm(c *models.Customer) *form.Form {
	return form.New(form.NewTagsInput(&c.Tags).TagRules(rule.AlphaDash, rule.Max(20)))
}

//#endregion forms/tags-input/8

//#region forms/tags-input/9

// OrderedTagsForm keeps the tags in the order the user drags them to.
func OrderedTagsForm(c *models.Customer) *form.Form {
	return form.New(form.NewTagsInput(&c.Tags).Reorderable())
}

//#endregion forms/tags-input/9

//#region forms/tags-input/10

// MovableTagsForm also gives each tag buttons that move it back and forth.
func MovableTagsForm(c *models.Customer) *form.Form {
	return form.New(form.NewTagsInput(&c.Tags).ReorderableWithButtons())
}

//#endregion forms/tags-input/10

//#region forms/tags-input/11

// PlainTagsForm drops every # from the tags before the form validates them.
func PlainTagsForm(c *models.Customer) *form.Form {
	return form.New(form.NewTagsInput(&c.Tags).StripCharacters("#"))
}

//#endregion forms/tags-input/11
