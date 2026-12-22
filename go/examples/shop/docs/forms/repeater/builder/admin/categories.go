// Package admin holds the samples of the page "Builder"
// (docs/forms/builder.md).
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/repeater/builder-1

// PageForm writes a category's page on the store, block by block.
func PageForm(c *models.Category) *form.Form {
	return form.New(
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields)).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)),
	)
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
		form.NewSelect(&p.ProductID).Relationship(&p.Product, "name").Label("Product").Required(),
		form.NewTextInput(&p.Note),
	}
}

//#endregion forms/repeater/builder-1

// TwoColumnProductForm puts a product block's two fields in a row.
func TwoColumnProductForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-columns
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields).Columns(2)),
		//#endregion forms/repeater/builder-columns
	)
}

// LabelledBlocksForm names a block, and shows the icon of each.
func LabelledBlocksForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-labels
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields).Icon(schema.IconImage)).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields).Icon(schema.IconType)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields).
				Label("Featured product").
				Icon(schema.IconPackage)).
			BlockIcons(),
		//#endregion forms/repeater/builder-labels
	)
}

// UnnumberedBlocksForm heads each block with its whole label alone.
func UnnumberedBlocksForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-numbers
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields).
				Label("Product that the team recommends")).
			WithoutBlockNumbers().
			WithoutBlockLabelTruncation(),
		//#endregion forms/repeater/builder-numbers
	)
}

// PreviewedBlocksForm shows what each block holds until someone edits it.
func PreviewedBlocksForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-previews
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
			BlockPreviews(),
		//#endregion forms/repeater/builder-previews
	)
}

// PickerForm offers the blocks in two columns of a large picker.
func PickerForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-5
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields).Icon(schema.IconImage)).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields).Icon(schema.IconType)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields).Icon(schema.IconPackage)).
			BlockPickerColumns(2).
			BlockPickerWidth(schema.WidthLG),
		//#endregion forms/repeater/builder-5
	)
}

// GroupedBlocksForm offers the blocks under two headings.
func GroupedBlocksForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-groups
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields).Group("Content")).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields).Group("Content")).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields).Group("Catalog")),
		//#endregion forms/repeater/builder-groups
	)
}

// SearchableBlocksForm finds a block by its name.
func SearchableBlocksForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-searchable
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields)).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
			Searchable(),
		//#endregion forms/repeater/builder-searchable
	)
}

// CountedBlocksForm takes up to 20 blocks, and one banner at most.
func CountedBlocksForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-counts
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields).MaxItems(1)).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
			MinItems(1).
			MaxItems(20),
		//#endregion forms/repeater/builder-counts
	)
}

// LongPageForm takes a request of up to 1,000 blocks.
func LongPageForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-processing
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
			MaxItemsForProcessing(1_000),
		//#endregion forms/repeater/builder-processing
	)
}

// AddBlockForm names the button, centers it and adds blocks between others.
func AddBlockForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-adding
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
			AddActionLabel("Add a block").
			AddActionAlignment(schema.AlignmentCenter).
			AddBetween(),
		//#endregion forms/repeater/builder-adding
	)
}

// MovableBlocksForm copies and moves a block with buttons, and asks before one goes.
func MovableBlocksForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-actions
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
			Cloneable().
			ReorderableWithButtons().
			RequiresDeleteConfirmation(),
		//#endregion forms/repeater/builder-actions
	)
}

// CollapsedBlocksForm starts with the headings alone.
func CollapsedBlocksForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-collapsed
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
			Collapsed(),
		//#endregion forms/repeater/builder-collapsed
	)
}

// FixedBlocksForm changes the blocks that the page has.
func FixedBlocksForm(c *models.Category) *form.Form {
	return form.New(
		//#region forms/repeater/builder-fixed
		form.NewBuilder(&c.Page).
			Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
			Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
			WithoutAdding().
			WithoutDeleting().
			WithoutReordering(),
		//#endregion forms/repeater/builder-fixed
	)
}
