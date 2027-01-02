# Rich Editor

Let your team format text with headings, lists, links and images, and render it on your site.

## Introduction

A rich editor lets your team format text as they would in a word processor. You may add it for a string field:

```go title="admin/products.go" preview="A Description editor holding a sentence with bold words and a list, under a toolbar of formatting buttons."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products describes a product.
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
				form.NewRichEditor(&p.Description),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

The column holds HTML. When someone saves the form, the server keeps only the formatting that the editor can write, and removes the rest. Content that nobody changed stays as it is stored. An empty editor saves null, or an empty string if the column can't be null.

You may store a JSON document instead of HTML. Give the field the type `db.JSON[map[string]any]`, or a pointer to one. The document has the format of TipTap, the library that the editor is built on.

If your team prefers to write Markdown, use a [Markdown editor](markdown-editor.md). For text without formatting, use a [textarea](textarea.md).

Like every field, a rich editor has methods for its [label, help and required mark](fields.md).

## Customizing the toolbar

You may choose the buttons using the `ToolbarButtons` method. Each list is a group, and a line separates it from the next:

```go title="admin/products.go" preview="An editor with five buttons, for bold, italic, links and two kinds of list."
form.NewRichEditor(&p.Description).ToolbarButtons(
	[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
	[]schema.RichEditorTool{schema.RichEditorToolBulletList, schema.RichEditorToolOrderedList},
),
```

On a narrow screen, the buttons that don't fit move into a menu at the end of the toolbar. When someone points at a button, they see its name and its keyboard shortcut.

### Available buttons

This table lists the buttons and says which ones the toolbar has by default. The names are those of the `schema.RichEditorTool` constants, such as `schema.RichEditorToolBold`:

| Buttons | In the default toolbar |
|---|---|
| `Bold`, `Italic`, `Underline`, `Strike`, `Subscript`, `Superscript`, `Link` | Yes |
| `Code`, `Highlight`, `TextColor`, `Small`, `ClearFormatting` | No |
| `H2`, `H3` | Yes |
| `H1`, `H4`, `H5`, `H6`, `Paragraph`, `Lead` | No |
| `AlignStart`, `AlignCenter`, `AlignEnd` | Yes |
| `AlignJustify` | No |
| `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList` | Yes |
| `HorizontalRule`, `Details`, `Table`, `Grid` | No |
| `AttachFiles`, `Undo`, `Redo` | Yes |
| `CustomBlocks`, `MergeTags` | No |

Some names need an explanation:

- `Lead` marks an opening paragraph.
- `Details` adds a section that the reader can fold.
- `Table` inserts a table of three columns and two rows.
- `Grid` puts text in two columns.

There are more buttons, which change a table or a grid that is already there. Their names start with `Table` and `Grid`, such as `TableAddRowAfter` and `GridDeleteColumn`. They fit best in a [floating toolbar](#showing-tools-beside-the-text).

### Removing buttons

To keep the default toolbar without a few buttons, use `WithoutToolbarButtons`:

```go title="admin/products.go" preview="The default toolbar without the subscript and superscript buttons."
form.NewRichEditor(&p.Description).
	WithoutToolbarButtons(schema.RichEditorToolSubscript, schema.RichEditorToolSuperscript),
```

This also removes the buttons from any menu that holds them.

### Grouping buttons in a menu

You may put several buttons under one menu using `form.NewToolbarButtonGroup`. Pass the groups to `ToolbarItems`, and wrap each plain button in `form.Tool`:

```go title="admin/products.go" preview="An editor with an open Heading menu that lists Heading 2 and Heading 3, beside an alignment menu."
form.NewRichEditor(&p.Description).ToolbarItems(
	[]form.ToolbarItem{form.Tool(schema.RichEditorToolBold), form.Tool(schema.RichEditorToolItalic)},
	[]form.ToolbarItem{
		form.NewToolbarButtonGroup("Heading", schema.RichEditorToolH2, schema.RichEditorToolH3).
			Icon(schema.IconType).
			TextualButtons(),
		form.NewToolbarButtonGroup("Alignment",
			schema.RichEditorToolAlignStart,
			schema.RichEditorToolAlignCenter,
			schema.RichEditorToolAlignEnd,
		),
	},
),
```

By default, a menu shows its buttons as icons. The `TextualButtons` method adds their names, as in the heading menu above.

The menu itself shows the icon of the button that is active in the text. You may choose an icon that stays the same using the `Icon` method.

### Showing tools beside the text

A floating toolbar appears next to the text while the cursor is in a certain place, such as a table. You may add one using `FloatingToolbar`. In this example, your team inserts a table from the main toolbar, then changes its rows from the floating one:

```go title="admin/products.go" preview="A table of product features, with a floating toolbar of three buttons above the cell that holds the cursor."
form.NewRichEditor(&p.Description).
	ToolbarButtons(
		[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic},
		[]schema.RichEditorTool{schema.RichEditorToolTable},
	).
	FloatingToolbar(form.RichEditorNodeTable,
		schema.RichEditorToolTableAddRowAfter,
		schema.RichEditorToolTableDeleteRow,
		schema.RichEditorToolTableToggleHeaderRow,
	),
```

Call the method again for each place.

A place is a value such as `form.RichEditorNodeParagraph`. You may also choose `Heading`, `Lead`, `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `Image`, `Details`, `Table` or `Grid`. If the cursor is in two of them, the innermost one shows its toolbar.

### Letting the toolbar scroll away

By default, the toolbar stays in view while your team scrolls through a long text. You may turn this off using `WithoutStickyToolbar`:

```go title="admin/products.go"
form.NewRichEditor(&p.Description).WithoutStickyToolbar(),
```

## Setting the height

By default, the editor is 10rem tall and grows with its text. You may choose the height it starts at and the height it stops at using `MinHeight` and `MaxHeight`:

```go title="admin/products.go" preview="An editor with room for more text under a short description."
form.NewRichEditor(&p.Description).MinHeight("16rem").MaxHeight("40rem"),
```

Longer text scrolls inside the editor. Both methods take a CSS length, such as `16rem` or `400px`.

## Limiting the length

You may limit the characters of the text using `MaxLength`, and ask for a few of them using `MinLength`. Show [the count](fields.md#counting-characters) below the editor, so that your team sees what's left:

```go title="admin/products.go"
form.NewRichEditor(&p.Description).
	MaxLength(300).
	BelowContent(form.NewCharacterCountSlot()),
```

Only the text counts, the captions of images included. Formatting, links, images and line ends don't, and a mention counts as the name it shows. The editor lets someone write past the limit, where the count turns red, and the save asks for a shorter text.

## Choosing the text colors

By default, the `TextColor` button offers eight colors. You may offer your own using the `TextColors` method. The button isn't in the default toolbar, so add it too:

```go title="admin/products.go" preview="An open color menu offering the default color, Brand and Sale, over a description with colored words."
form.NewRichEditor(&p.Description).
	ToolbarButtons([]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolTextColor}).
	TextColors(
		richcontent.NewTextColor("brand", "Brand", "#3654d5").Dark("#9aaef5"),
		richcontent.NewTextColor("sale", "Sale", "#dc2626").Dark("#f87171"),
	),
```

Each color has a name, a label and a CSS color. The `Dark` method sets the color for dark mode. Without it, both modes use the same one.

The text stores the name, so you may change the color later. If you remove a color from the list, the text loses it the next time someone saves. A name may hold letters, digits, hyphens and underscores.

To keep the default colors and add your own, start from `richcontent.DefaultTextColors()`.

## Allowing other links

By default, a link may start with `http`, `https`, `mailto` or `tel`. You may allow others using the `LinkProtocols` method:

```go title="admin/products.go"
form.NewRichEditor(&p.Description).LinkProtocols("sms"),
```

You can't allow a protocol that may run code or hold a file, such as `javascript` or `data`. If you list one, the panel doesn't start.

## Adding images

Your team may add an image with the `AttachFiles` button, paste it into the text or drop it where it goes. By default, the editor takes PNG, JPEG, GIF and WebP images of up to 12 MB. If you leave the button out of the toolbar, the editor takes no images.

You may choose the types using `FileAttachmentsAcceptedFileTypes` and the largest size using `FileAttachmentsMaxSize`. The size is a number of kilobytes, each of 1,024 bytes:

```go title="admin/products.go"
form.NewRichEditor(&p.Description).
	FileAttachmentsAcceptedFileTypes("image/jpeg", "image/png").
	FileAttachmentsMaxSize(4_096),
```

The upload also has to fit your server's own limit on the size of a request.

### Choosing where images go

By default, images go to the root of your application's default disk. You may choose another disk using `FileAttachmentsDisk` and a folder using `FileAttachmentsDirectory`. The `FileAttachmentsVisibility` method chooses between public and signed URLs:

```go title="admin/products.go"
form.NewRichEditor(&p.Description).
	FileAttachmentsDisk("s3").
	FileAttachmentsDirectory("products/descriptions").
	FileAttachmentsVisibility(schema.FileVisibilityPublic),
```

By default, images are private, and the editor shows them with signed URLs that work for at least 30 minutes. If you choose the disk named `public`, they have public URLs. For any other public disk, set the visibility yourself, as above.

The text keeps the path of a private image, not its URL. Use Halogen to [render the text](#rendering-the-text), so each image gets a URL that works.

### Describing an image

When someone selects an image, a button lets them write its alternative text. A screen reader reads this text aloud, and a browser shows it if the image doesn't load.

An image that someone adds has an empty text, which tells a screen reader to skip it. That suits an image that is only a decoration. Your site receives the text in the `alt` attribute of the image.

### Captioning an image

When someone selects an image, the **Caption** button opens a line below it for words that every reader sees, such as who took the photo. They may format these words and link them. The down arrow moves from a selected image into its caption, Enter goes on below the image, and Backspace in an empty caption removes the caption alone.

A caption doesn't replace the alternative text, so write both for an image that says something. Your site receives the image and its caption in a `<figure>`, with the words in its `<figcaption>`. An image without a caption stays a plain `<img>`.

### Resizing images

You may let your team drag an image to another size using the `ResizableImages` method:

```go title="admin/products.go"
form.NewRichEditor(&p.Description).ResizableImages(),
```

The image keeps its proportions, and the text stores its width and height.

### Removing images

When someone removes an image from the text and saves, Halogen deletes its file. It also deletes the files when the record is permanently deleted. If your site still needs them then, use `WithoutDeletingFilesWithRecord`:

```go title="admin/products.go"
form.NewRichEditor(&p.Description).WithoutDeletingFilesWithRecord(),
```

## Inserting custom blocks

You may let your team insert blocks of your own, such as a card that suggests another product. A block has a form for its values and a function that returns its HTML.

Pass an ID, a label and the form to `form.NewCustomBlock`, then pass the function that returns the HTML to `RenderFunc`:

```go title="admin/product_card.go"
import (
	"context"
	"strconv"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/view"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ProductCard is a card that suggests another product of the catalog,
// which the content stores as the product's key.
type ProductCard struct {
	ProductID int64 `json:"product_id"`
}

// ProductCardBlock inserts a ProductCard from the custom blocks tool.
var ProductCardBlock = form.NewCustomBlock("product-card", "Product card", productCardForm).
	Icon(schema.IconPackage).
	RenderFunc(renderProductCard)

func productCardForm(ctx context.Context, card *ProductCard) ([]form.Component, error) {
	active, err := model.Query[models.Product]().
		WhereEq("status", models.ProductStatusActive).
		OrderBy("name").
		Get(ctx)
	if err != nil {
		return nil, err
	}
	options := make([]form.SelectOption, 0, len(active))
	for _, product := range active {
		options = append(options, form.Option(strconv.FormatInt(product.ID, 10), product.Name))
	}

	return []form.Component{
		form.NewSelect(&card.ProductID).Label("Product").Options(options...).Searchable().Required(),
	}, nil
}

// A deleted product leaves nothing in the description.
func renderProductCard(ctx context.Context, card *ProductCard) (string, error) {
	product, err := model.Find[models.Product](ctx, card.ProductID)
	if db.IsNotFound(err) {
		return "", nil
	}
	if err != nil {
		return "", err
	}
	html, err := view.Render(ctx, "blocks.product-card", map[string]any{
		"Name":  product.Name,
		"Price": product.Price.String(),
	})

	return string(html), err
}

```

The `Icon` is optional. The form is built each time the window opens, so its options may come from the database.

The form can't upload files or choose records through a relationship. Its fields can't use `Unique` or a [policy](../users/authorization.md). They can't take their options from another field either.

:::warning
Halogen shows the block's HTML as you return it. Render it with a view, which escapes the values.
:::

Then add the block to the editor using `CustomBlock`, and add the `CustomBlocks` button to the toolbar:

```go title="admin/products.go" preview="An open Insert a block menu that offers Product card."

// CardsForm lets the description suggest other products as cards.
func CardsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRichEditor(&p.Description).
			ToolbarButtons(
				[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
				[]schema.RichEditorTool{schema.RichEditorToolCustomBlocks},
			).
			CustomBlock(ProductCardBlock),
	)
}

```

The text stores the block's ID and its values. If you remove a block from the editor, the text loses it the next time someone saves.

### Changing the preview

By default, a block looks the same in the editor as on your site. You may show something shorter in the editor using `PreviewFunc`:

```go title="admin/product_card.go"

// ProductCardBlock shows the product's name alone in the editor.
var ProductCardBlock = form.NewCustomBlock("product-card", "Product card", productCardForm).
	Icon(schema.IconPackage).
	RenderFunc(renderProductCard).
	PreviewFunc(previewProductCard)

func previewProductCard(ctx context.Context, card *ProductCard) (string, error) {
	product, err := model.Find[models.Product](ctx, card.ProductID)
	if db.IsNotFound(err) {
		return "", nil
	}
	if err != nil {
		return "", err
	}
	html, err := view.Render(ctx, "blocks.product-card-preview", map[string]any{"Name": product.Name})

	return string(html), err
}

```

### Showing blocks on the View page

If the resource has an [infolist](../infolists/index.md), name the block on the [text entry](../infolists/text-entry.md) that shows the HTML using `CustomBlock`:

```go title="admin/products.go"
entries.NewTextEntry(&p.Description).
	HTML().
	CustomBlock(ProductCardBlock),
```

The page shows the HTML that the block returns, as your site does. It leaves out a block that the entry doesn't name. Without an infolist, the View page shows the blocks of the editor as the editor previews them.

## Mentioning records

You may let your team mention a record by typing `@` and a few letters of its name. Pass the `Mentions` method a function that returns the field to show, and one that returns the fields to search. With `nil` for the second, the editor searches the field that it shows:

```go title="admin/orders.go"
form.NewRichEditor(&o.Notes).Mentions(func(p *models.Product) *string { return &p.Name }, func(p *models.Product) []any { return []any{&p.Name, &p.SKU} }),
```

The model needs a [resource](../resources/index.md) in the same panel. The editor only offers the records that this resource lets the user list, up to 50 at a time.

The text stores the record's key and the name it had at that moment. If the record is renamed later, the mention keeps the old name.

## Inserting merge tags

A merge tag stands for a value that you fill in later, such as the first name of a customer in an email. Pass the names and labels to `MergeTags`:

```go title="admin/email_customer.go" preview="An open Insert a merge tag menu that offers First name and Order number."
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// CustomerTags are what the shop fills in for each customer an email goes
// to.
var CustomerTags = []form.SelectOption{
	form.Option("first_name", "First name"),
	form.Option("order_number", "Order number"),
}

// OrderEmail is an email to the customer of an order, written in the panel.
type OrderEmail struct {
	Message string `json:"message"`
}

// OrderEmailFields asks for the email's message, in an action's modal.
func OrderEmailFields(e *OrderEmail) []form.Component {
	return []form.Component{
		form.NewRichEditor(&e.Message).
			ToolbarButtons(
				[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
				[]schema.RichEditorTool{schema.RichEditorToolMergeTags},
			).
			MergeTags(CustomerTags...),
	}
}

```

Your team types `{{` to insert a tag. They may also use the `MergeTags` button if you add it to the toolbar. The text only keeps the tags that you list. You choose the values when you [render the text](#rendering-the-text).

## Writing together

You may let several people write in the same editor at once using the `Collaborative` method:

```go title="admin/products.go"
form.NewRichEditor(&p.Description).Collaborative(),
```

What they type is a shared draft. The record only changes when someone saves the form.

You need two things first: a table for the drafts, which you add using `CollaborationDrafts`, and a live connection between the browsers. The [collaboration page](../panels/collaboration.md#collaborative-editing) shows how to set up both. Writing together works on the edit page, and not inside a repeater.

## Adding TipTap extensions

You may add features to the editor with a [TipTap](https://tiptap.dev) extension. List the HTML and the nodes that it writes, or the server removes them when someone saves the form:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/richcontent"

	"shop/models"
)

// Callouts are boxed notes in a description, such as "Ships in two weeks".
var Callouts = richcontent.Extension{
	Name:     "callouts",
	Elements: map[string][]string{"aside": {"data-tone"}},
	Nodes:    map[string][]string{"callout": {"tone"}},
}

// CalloutsForm lets the description hold callouts.
func CalloutsForm(p *models.Product) *form.Form {
	return form.New(form.NewRichEditor(&p.Description).Extension(Callouts))
}

```

`Elements` lists each HTML element with its attributes. `Nodes` lists the JSON nodes, and `Marks` lists the marks.

Then register the extension under the same name in your panel's [asset module](../customization/custom-components.md). The file you load exports a list of TipTap extensions as its default:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenEditorExtensions } from '@halogenhq/core/registry';

registerHalogenEditorExtensions('callouts', () => import('./halogen/callouts'));
```

If the name isn't registered, the editor works without the extension and logs an error in the browser's console.

## Rendering the text

To show the text on your site or in an email, create a renderer with `richcontent.NewRenderer` and pass the text to its `HTML` method.

If the text has merge tags, fill them in using `MergeTagsFunc`. Your function receives the name of each tag and returns its text, or `false` if it has none:

```go title="emails/order_email.go"
import (
	"context"
	"strings"

	"halogenhq.dev/halogen/richcontent"

	"shop/models"
)

// Message returns the email's message for customer, with their first name
// and their order's number filled in.
func Message(ctx context.Context, text string, customer *models.Customer, order *models.Order) (string, error) {
	firstName, _, _ := strings.Cut(customer.Name, " ")

	return richcontent.NewRenderer().
		MergeTagsFunc(func(name string) (string, bool) {
			switch name {
			case "first_name":
				return firstName, true
			case "order_number":
				return order.Number, true
			}
			return "", false
		}).
		HTML(ctx, text)
}

```

The renderer checks the HTML again before it returns it, and escapes the text of each tag. A tag without a value shows its name in braces. For a JSON document, call `Document` instead of `HTML`.

A tag may also stand for HTML of your own, such as a table of the items in an order. Return it from `MergeTagsHTMLFunc`. `MergeTagsFunc` then fills in the other tags:

```go title="emails/order_items.go"
import (
	"context"
	"html/template"

	"halogenhq.dev/halogen/richcontent"

	"shop/models"
)

// MessageWithItems returns the email's message, with the order's items as a
// template renders them.
func MessageWithItems(ctx context.Context, text string, order *models.Order, items template.HTML) (string, error) {
	return richcontent.NewRenderer().
		MergeTagsFunc(func(name string) (string, bool) { return order.Number, name == "order_number" }).
		MergeTagsHTMLFunc(func(name string) (string, bool) { return string(items), name == "items" }).
		HTML(ctx, text)
}

```

The renderer doesn't check or escape this HTML, so escape what you put in it, as a template does.

Give the renderer the same options as the editor that wrote the text, such as its blocks, colors and disk. It leaves out anything it doesn't know:

```go title="storefront/description.go"

// Description returns the description's HTML, for the product's page on the
// store.
func Description(ctx context.Context, product *models.Product) (string, error) {
	if product.Description == nil {
		return "", nil
	}

	return richcontent.NewRenderer().
		CustomBlock(admin.ProductCardBlock).
		TextColors(richcontent.NewTextColor("brand", "Brand", "#3654d5").Dark("#9aaef5")).
		LinkProtocols("sms").
		Extension(admin.Callouts).
		FileAttachmentsDisk("s3").
		FileAttachmentsVisibility(schema.FileVisibilityPublic).
		HTML(ctx, *product.Description)
}

```

Each link has `rel="noopener noreferrer"`, and search engines follow it. If people outside your team write the text, replace that with `rel="ugc noopener noreferrer"` before you show it, which [tells Google](https://developers.google.com/search/docs/crawling-indexing/qualify-outbound-links) that your users added the link.

In the panel, a [text entry](../infolists/text-entry.md) or a [text column](../tables/text-column.md) may show the HTML.

## Available methods

A rich editor also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Editor | `NewRichEditor` | Edit formatted text. |
| Toolbar | `ToolbarButtons`, `ToolbarItems`, `Tool` | Choose the buttons. |
| Fewer buttons | `WithoutToolbarButtons` | Remove buttons from the toolbar. |
| Menu | `NewToolbarButtonGroup`, `Icon`, `TextualButtons` | Group buttons under one menu. |
| Floating toolbar | `FloatingToolbar` | Show buttons beside the cursor. |
| Scrolling toolbar | `WithoutStickyToolbar` | Let the toolbar scroll away. |
| Height | `MinHeight`, `MaxHeight` | Set where the editor starts and stops growing. |
| Length | `MaxLength`, `MinLength` | Limit the characters of the text. |
| Colors | `TextColors`, `NewTextColor`, `Dark`, `DefaultTextColors` | Choose the text colors. |
| Links | `LinkProtocols` | Allow other kinds of link. |
| Image types | `FileAttachmentsAcceptedFileTypes` | Limit the types of image. |
| Image size | `FileAttachmentsMaxSize` | Limit the size in kilobytes. |
| Image storage | `FileAttachmentsDisk`, `FileAttachmentsDirectory` | Choose the disk and folder. |
| Image URLs | `FileAttachmentsVisibility` | Use public or signed URLs. |
| Resizing | `ResizableImages` | Let the user resize images. |
| Deleted records | `WithoutDeletingFilesWithRecord` | Keep images after their record. |
| Custom blocks | `CustomBlock`, `NewCustomBlock`, `Icon`, `RenderFunc`, `PreviewFunc` | Insert blocks of your own. |
| Mentions | `Mentions` | Mention records with `@`. |
| Merge tags | `MergeTags` | Insert values to fill in later. |
| Collaboration | `Collaborative` | Write together. |
| Extension | `Extension` | Add a TipTap extension. |
| Rendering | `NewRenderer`, `HTML`, `Document` | Turn stored text into HTML. |
| Tag values | `MergeTagsFunc`, `MergeTagsHTMLFunc` | Fill in the merge tags. |
