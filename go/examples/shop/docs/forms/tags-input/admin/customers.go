// Package admin holds the samples of docs/forms/tags-input.md.
package admin

import (
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

//#region forms/tags-input/3

// KeywordsForm joins the search words with commas.
func KeywordsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSeparatedTagsInput(&p.Keywords, ",").
			HelperText("Words shoppers search for, such as \"earbuds\"."),
	)
}

//#endregion forms/tags-input/3

//#region forms/tags-input/suggestions

// SuggestedTagsForm offers the tags the team uses most.
func SuggestedTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Suggestions("wholesale", "vip", "press"),
	)
}

//#endregion forms/tags-input/suggestions

//#region forms/tags-input/without-new-tags

// KnownTagsForm takes no tag but the three that it suggests.
func KnownTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Suggestions("wholesale", "vip", "press").WithoutNewTags(),
	)
}

//#endregion forms/tags-input/without-new-tags

//#region forms/tags-input/new-tags-for

// AdminTagsForm takes other tags from an admin alone.
func AdminTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Suggestions("wholesale", "vip", "press").NewTagsFor(policies.CreateTag),
	)
}

//#endregion forms/tags-input/new-tags-for

//#region forms/tags-input/empty-message

// ExplainedTagsForm says whom to ask for another tag.
func ExplainedTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).
			Suggestions("wholesale", "vip", "press").
			WithoutNewTags().
			EmptyMessage("No such tag. Ask an admin to add it."),
	)
}

//#endregion forms/tags-input/empty-message

//#region forms/tags-input/default

// WholesaleTagsForm starts each customer as a wholesale one.
func WholesaleTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Default("wholesale"),
	)
}

//#endregion forms/tags-input/default

//#region forms/tags-input/4

// SplitTagsForm adds a tag on a comma or a space.
func SplitTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).SplitKeys(schema.SplitKeyComma, schema.SplitKeySpace),
	)
}

//#endregion forms/tags-input/4

//#region forms/tags-input/5

// HashTagsForm shows a hash before each tag.
func HashTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).TagPrefix("#"),
	)
}

//#endregion forms/tags-input/5

//#region forms/tags-input/6

// CustomerTagsForm shows a word after each tag.
func CustomerTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).TagSuffix(" customer"),
	)
}

//#endregion forms/tags-input/6

//#region forms/tags-input/7

// ColoredTagsForm draws the tags in the info color.
func ColoredTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Color(schema.ColorInfo),
	)
}

//#endregion forms/tags-input/7

//#region forms/tags-input/limits

// LimitedTagsForm keeps up to five tags.
func LimitedTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).MinItems(1).MaxItems(5),
	)
}

//#endregion forms/tags-input/limits

//#region forms/tags-input/8

// OneWordTagsForm takes short tags of one word.
func OneWordTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).TagRules(rule.AlphaDash, rule.Max(20)),
	)
}

//#endregion forms/tags-input/8

//#region forms/tags-input/processing

// ManyTagsForm reads up to a thousand tags.
func ManyTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).MaxItemsForProcessing(1_000),
	)
}

//#endregion forms/tags-input/processing

//#region forms/tags-input/9

// OrderedTagsForm lets the team drag the tags.
func OrderedTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Reorderable(),
	)
}

//#endregion forms/tags-input/9

//#region forms/tags-input/10

// DraggedTagsForm moves a tag by its handle alone.
func DraggedTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Reorderable().WithoutReorderingButtons(),
	)
}

//#endregion forms/tags-input/10

//#region forms/tags-input/11

// PlainTagsForm removes every hash from the tags.
func PlainTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).StripCharacters("#"),
	)
}

//#endregion forms/tags-input/11
