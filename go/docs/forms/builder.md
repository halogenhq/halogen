# Builder

Let your team build content from blocks, where each kind of block has its own fields.

## Introduction

A builder lets your team compose a list of blocks of different kinds. In this example, the page of a category is made of banners, texts and products. Call the `Block` method for each kind, with the fields of that kind:

```go title="admin/categories.go" preview="A Page field holding a banner block and a product block, each with its own fields."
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

```

The button under the list opens a menu of the blocks, in the order of your code. If there is only one kind, the button adds it at once. The other examples on this page reuse these fields.

If every item has the same fields, use a [repeater](repeater.md). Like every field, a builder has methods for its [label, help and required mark](fields.md).

## Declaring the blocks

The field holds the blocks as JSON. Its type is `db.JSON[[]PageBlock]`, or a pointer to it. Give each kind its own struct. In `PageBlock`, `Type` holds the name of the kind and `Data` holds its fields:

```go title="models/category.go"

// BannerBlock is a wide picture with a heading, which opens a category's
// page.
type BannerBlock struct {
	Heading    string  `json:"heading"`
	Subheading *string `json:"subheading"`
	// Image is the path of the banner's picture on the public disk.
	Image *string `json:"image"`
}

// TextBlock is a passage of text on a category's page, in Markdown.
type TextBlock struct {
	Content string `json:"content"`
}

// ProductBlock is one of the catalog's products, shown as a card on a
// category's page.
type ProductBlock struct {
	ProductID int64    `json:"product_id"`
	Product   *Product `json:"product,omitzero" model:"belongs_to"`
	// Note is a line above the card, such as "Our pick for the gym".
	Note *string `json:"note"`
}

// PageBlock is one of the blocks a category's page on the store is built
// from, in order, which its type names and its data holds.
type PageBlock struct {
	Type string `json:"type"`
	Data any    `json:"data"`
}

// The types of a category page's blocks.
const (
	PageBlockBanner  = "banner"
	PageBlockText    = "text"
	PageBlockProduct = "product"
)

```

Pass the type and the function that returns its fields to `form.NewBuilderBlock`, then pass the result to `Block`.

Each block is saved with its type and its data, such as `{"type": "text", "data": {"content": "..."}}`. Your site reads the list and shows each type in its own way.

:::warning
Don't rename a type once you have saved blocks of it. A saved block whose type isn't in the builder shows no fields, and nobody can save the form until they delete the block.
:::

The fields of a block follow the [same rules](repeater.md#what-an-item-may-hold) as those of a repeater's items. If a field of the struct isn't in the form, it goes back to its zero value.

## Arranging the fields

By default, the fields of a block are stacked. You may put them side by side using the `Columns` method of the block:

```go title="admin/categories.go" preview="A product block whose two fields sit side by side."
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields).Columns(2)),
```

## Customizing the headings

### Changing the label and icon

By default, a block is named after its type, so `banner` reads "Banner". You may choose another name using the `Label` method of the block, and give it an icon using `Icon`:

```go title="admin/categories.go" preview="Two blocks headed Featured product 1 and Text 2, each with an icon."
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields).Icon(schema.IconImage)).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields).Icon(schema.IconType)).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields).
		Label("Featured product").
		Icon(schema.IconPackage)).
	BlockIcons(),
```

The icons always appear in the menu. To show them in the headings too, as here, call the `BlockIcons` method of the builder.

### Showing blocks as they read

If your team mostly reads the blocks, you may show their values rather than their forms using `BlockPreviews`:

```go title="admin/categories.go" preview="A text block and a product block shown as plain values, each with a pencil button."
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
	BlockPreviews(),
```

The values look as they do on a View page, and the pencil opens the form of one block. If someone adds a block, or if a block has an error, its form is open at once.

## Customizing the menu

### Grouping the blocks

You may put the blocks under headings using the `Group` method of each block:

```go title="admin/categories.go" preview="An open menu with Banner and Text under Content, and Product under Catalog."
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields).Group("Content")).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields).Group("Content")).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields).Group("Catalog")),
```

Blocks without a group come first.

### Searching the blocks

You may add a search box to the menu using `Searchable`. It finds blocks by their labels:

```go title="admin/categories.go" preview="An open menu with a search box above Banner, Text and Product."
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields)).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
	Searchable(),
```

## Limiting the number of blocks

The `MinItems` and `MaxItems` methods limit the whole list. To limit one kind, call the `MaxItems` method of its block. This page may have one banner:

```go title="admin/categories.go" preview="An open menu where Banner is disabled, since the page already has one."
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockBanner, bannerFields).MaxItems(1)).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
	MinItems(1).
	MaxItems(20),
```

Once a kind reaches its limit, the menu still shows it but your team can't choose it. If the list is full, or if every kind has reached its limit, the add button disappears.

Unlike a repeater, a builder starts empty even with a minimum.

By default, a list may hold 500 blocks when a record is opened or saved. If there are more, the server answers with a 413 error before it checks them. You may change this number using `MaxItemsForProcessing`:

```go title="admin/categories.go"
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
	MaxItemsForProcessing(1_000),
```

## Adding blocks

By default, the add button says "Add to" and the field's label. You may change this using `AddActionLabel`. The `AddBetween` method adds a button between every two blocks:

```go title="admin/categories.go" preview="Two product blocks with a plus button between them and an Add a block button under them."
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
	AddActionLabel("Add a block").
	AddBetween(),
```

## Moving, copying and deleting blocks

Your team may drag a block by its handle, press the buttons that move it up or down, or [move it from the keyboard](repeater.md#reordering-items). You may add more buttons to each block:

- `Cloneable` adds a button that copies it. The copy appears right after the original.
- `RequiresDeleteConfirmation` asks your team to confirm before a block is deleted.

This example uses both:

```go title="admin/categories.go" preview="Two product blocks, each with buttons to move, copy and delete it."
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
	Cloneable().
	RequiresDeleteConfirmation(),
```

You may also take buttons away. The `WithoutAdding` method removes the add button, `WithoutDeleting` the delete buttons and `WithoutReordering` everything that moves a block. To remove only the buttons beside the handle, use `WithoutReorderingButtons`. Your team may still edit what the blocks hold:

```go title="admin/categories.go" preview="Two product blocks without any buttons."
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
	WithoutAdding().
	WithoutDeleting().
	WithoutReordering(),
```

These methods only change the form. The server still accepts a list with other blocks, or in another order.

## Folding the blocks

You may let your team fold the blocks using `Collapsible`. To start with all of them folded, use `Collapsed` alone:

```go title="admin/categories.go" preview="Two folded blocks, Text 1 and Product 2."
form.NewBuilder(&c.Page).
	Block(form.NewBuilderBlock(models.PageBlockText, textFields)).
	Block(form.NewBuilderBlock(models.PageBlockProduct, productFields)).
	Collapsed(),
```

If there are two blocks or more, buttons above them fold and open all of them at once. A block opens by itself if one of its fields has an error.

## Available methods

A builder also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Builder | `NewBuilder`, `Block`, `NewBuilderBlock` | Edit blocks of different kinds. |
| Columns | `Columns` on the block | Put the fields side by side. |
| Block label | `Label`, `Icon` on the block | Name a block and give it an icon. |
| Headings | `BlockIcons` | Show each block's icon in its heading. |
| Previews | `BlockPreviews` | Show the values until someone edits them. |
| Groups | `Group` on the block | Put blocks under a heading in the menu. |
| Search | `Searchable` | Search the menu. |
| Count | `MinItems`, `MaxItems` | Limit the list, or one kind of block. |
| Processing | `MaxItemsForProcessing` | Limit the blocks that the server reads. |
| Add button | `AddActionLabel` | Change the button's text. |
| Insert | `AddBetween` | Add a block between two others. |
| Copy | `Cloneable` | Copy a block. |
| Order | `WithoutReordering`, `WithoutReorderingButtons` | Keep the blocks in place, or move them by their handles alone. |
| Confirmation | `RequiresDeleteConfirmation` | Ask before a block is deleted. |
| Fixed list | `WithoutAdding`, `WithoutDeleting` | Remove the add or delete buttons. |
| Folding | `Collapsible`, `Collapsed` | Fold the blocks. |
