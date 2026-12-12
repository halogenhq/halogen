package parity

import (
	"context"
	"maps"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"forms/rich-editor":                 richEditor,
		"forms/rich-editor-tools":           richEditorTools,
		"forms/rich-editor-content":         richEditorContent,
		"forms/markdown-editor":             markdownEditor,
		"forms/markdown-editor-attachments": markdownEditorAttachments,
		"forms/repeater":                    repeater,
		"forms/builder":                     builder,
		"forms/list-items":                  listItems,
		"forms/list-modes":                  listModes,
	})
}

// review is a review of the magazine, with its rich content and its
// comments' Markdown.
type review struct {
	ID      int64   `json:"id"`
	Content *string `json:"content"`
	Excerpt *string `json:"excerpt"`
	Body    string  `json:"body"`
}

// credit is a credit of a story: whom, and for what.
type credit struct {
	Name string `json:"name"`
	Role string `json:"role"`
}

// credited is a story with its credits and its blocks.
type credited struct {
	ID      int64                 `json:"id"`
	Credits db.JSON[[]credit]     `json:"credits"`
	Blocks  db.JSON[[]storyBlock] `json:"blocks"`
}

// storyBlock is a block of a story: its type, and the data of its form.
type storyBlock struct {
	Type string `json:"type"`
	Data any    `json:"data"`
}

type quote struct {
	Text   string  `json:"text"`
	Source *string `json:"source"`
}

type figure struct {
	Caption string `json:"caption"`
}

type meetupCard struct {
	MeetupID int64 `json:"meetup_id"`
}

var roles = []schema.SelectOption{{Value: "photo", Label: "Photography"}, {Value: "edit", Label: "Editing"}}

func richEditor(t testing.TB) []any {
	full := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewRichEditor(&r.Content))
	})
	own := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewRichEditor(&r.Excerpt).ToolbarButtons(
			[]schema.RichEditorTool{schema.RichEditorToolBold},
			[]schema.RichEditorTool{schema.RichEditorToolBulletList},
		))
	})

	return []any{
		formCase("the full toolbar", halogen.OperationEdit, full, map[string]any{"content": "<p>Rust in <strong>production</strong>.</p>"},
			role("textbox", "Content"), roleNamed("button", "forms.fields.editor.bold")),
		formCase("a toolbar of its own, without links", halogen.OperationCreate, own, map[string]any{},
			role("textbox", "Excerpt"), roleNamed("button", "forms.fields.editor.bold")),
	}
}

func richEditorTools(t testing.TB) []any {
	tools := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewRichEditor(&r.Content).
			ToolbarItems(
				[]form.ToolbarItem{form.Tool(schema.RichEditorToolBold), form.Tool(schema.RichEditorToolHighlight), form.Tool(schema.RichEditorToolTextColor)},
				[]form.ToolbarItem{form.NewToolbarButtonGroup("Heading", schema.RichEditorToolH2, schema.RichEditorToolH3, schema.RichEditorToolH4).TextualButtons()},
				[]form.ToolbarItem{form.Tool(schema.RichEditorToolTable), form.Tool(schema.RichEditorToolDetails), form.Tool(schema.RichEditorToolGrid)},
			).
			TextColors(richcontent.NewTextColor("brand", "Brand", "#b45309").Dark("#fbbf24")).
			WithoutStickyToolbar().
			FloatingToolbar(form.RichEditorNodeTable, schema.RichEditorToolTableAddRowAfter, schema.RichEditorToolTableDeleteRow).
			MinHeight("16rem").
			MaxHeight("40rem"))
	})

	return []any{formCase("dropdowns, colors, tables and sections, with a floating toolbar in tables", halogen.OperationEdit, tools, map[string]any{
		"content": `<h2>Benchmarks</h2><table><tbody><tr><th><p>Crate</p></th><th><p>Requests/s</p></th></tr><tr><td><p>axum</p></td><td><p>210k</p></td></tr></tbody></table><details><summary>Why Rust?</summary><div data-type="detailsContent"><p>Speed and safety.</p></div></details>`,
	}, role("textbox", "Content"), role("button", "Heading"), roleNamed("button", "forms.fields.editor.text_color"), roleNamed("button", "forms.fields.editor.table"))}
}

func richEditorContent(t testing.TB) []any {
	card := form.NewCustomBlock("meetup-card", "Meetup card", func(_ context.Context, c *meetupCard) ([]form.Component, error) {
		return []form.Component{form.NewTextInput(&c.MeetupID).Required()}, nil
	}).Icon("calendar-days").RenderFunc(func(context.Context, *meetupCard) (string, error) { return "", nil })
	content := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewRichEditor(&r.Content).
			ToolbarButtons(
				[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic},
				[]schema.RichEditorTool{schema.RichEditorToolCustomBlocks, schema.RichEditorToolMergeTags},
			).
			CustomBlock(card).
			Mentions[staff]("name").
			MergeTags(schema.MergeTag{Name: "first_name", Label: "First name"}))
	})

	return []any{formCase("custom blocks, mentions and merge tags", halogen.OperationEdit, content, map[string]any{
		"content": `<p>Hi <span data-type="mergeTag" data-id="first_name">{{ First name }}</span>, ask <span data-type="mention" data-id="1" data-label="Ann" data-mention-suggestion-char="@">@Ann</span>.</p>`,
	}, role("textbox", "Content"), roleNamed("button", "forms.fields.editor.custom_blocks"), roleNamed("button", "forms.fields.editor.merge_tags"))}
}

func markdownEditor(t testing.TB) []any {
	full := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewMarkdownEditor(&r.Body))
	})
	own := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewMarkdownEditor(&r.Body).ToolbarButtons([]schema.MarkdownEditorTool{schema.MarkdownEditorToolBold}).Default("Thanks!"))
	})

	return []any{
		formCase("the full toolbar", halogen.OperationEdit, full, map[string]any{"body": "Great **post**."},
			role("textbox", "Body"), roleNamed("button", "forms.fields.editor.bold")),
		formCase("a toolbar of its own and a default", halogen.OperationCreate, own, map[string]any{},
			role("textbox", "Body"), roleNamed("button", "forms.fields.editor.bold")),
	}
}

func markdownEditorAttachments(t testing.TB) []any {
	attached := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewMarkdownEditor(&r.Body).
			ToolbarButtons(
				[]schema.MarkdownEditorTool{schema.MarkdownEditorToolBold, schema.MarkdownEditorToolLink},
				[]schema.MarkdownEditorTool{schema.MarkdownEditorToolAttachFiles},
			).
			FileAttachmentsDirectory("comments").
			MinHeight("12rem").
			MaxHeight("24rem"))
	})

	return []any{formCase("attached images and heights", halogen.OperationEdit, attached, map[string]any{
		"body": "See ![the error](https://forge.test/storage/comments/error.png).",
	}, role("textbox", "Body"), roleNamed("button", "forms.fields.editor.attach_files"))}
}

func repeater(t testing.TB) []any {
	credits := map[string]any{"credits": []any{map[string]any{"name": "Ada Lovelace", "role": "edit"}}}
	cards := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewRepeater(&s.Credits).
			Schema(func(c *credit) []form.Component {
				return []form.Component{
					form.NewTextInput(&c.Name).Required(),
					form.NewSelect(&c.Role).Options(roles...),
				}
			}).
			Columns(2).
			MinItems(1).
			MaxItems(5).
			ItemLabel(func(c *credit) *string { return &c.Name }).
			AddActionLabel("Add a credit").
			Cloneable().
			Collapsible())
	})
	fixed := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewRepeater(&s.Credits).
			Schema(func(c *credit) []form.Component {
				return []form.Component{form.NewTextInput(&c.Name)}
			}).
			ItemLabel(func(c *credit) *string { return &c.Name }).
			WithoutAdding().
			WithoutDeleting().
			WithoutReordering().
			Collapsed())
	})

	return []any{
		formCase("items with their own form, labelled by a field, that can be cloned and collapsed", halogen.OperationEdit, cards, credits,
			role("textbox", "Name"), role("combobox", "Role"), role("button", "Add a credit")),
		formCase("items that can't be added, deleted or reordered, collapsed", halogen.OperationEdit, fixed, credits, text("Ada Lovelace")),
	}
}

func quoteBlock() *form.BuilderBlock {
	return form.NewBuilderBlock("quote", func(q *quote) []form.Component {
		return []form.Component{form.NewTextInput(&q.Text).Required(), form.NewTextInput(&q.Source)}
	})
}

func figureBlock() *form.BuilderBlock {
	return form.NewBuilderBlock("figure", func(f *figure) []form.Component {
		return []form.Component{form.NewTextInput(&f.Caption)}
	}).Label("Figure caption")
}

func builder(t testing.TB) []any {
	blocks := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewBuilder(&s.Blocks).
			Block(quoteBlock()).
			Block(figureBlock()).
			MaxItems(10).
			AddActionLabel("Add a block").
			Collapsible())
	})
	fixed := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewBuilder(&s.Blocks).
			Block(figureBlock()).
			WithoutAdding().
			WithoutDeleting().
			WithoutReordering())
	})

	return []any{
		formCase("blocks of two kinds, collapsed", halogen.OperationEdit, blocks,
			map[string]any{"blocks": []any{map[string]any{"type": "quote", "data": map[string]any{"text": "Ship it.", "source": nil}}}},
			role("textbox", "Text"), role("button", "Add a block")),
		formCase("blocks that can't be added, deleted or reordered", halogen.OperationEdit, fixed,
			map[string]any{"blocks": []any{map[string]any{"type": "figure", "data": map[string]any{"caption": "The team at RustConf"}}}},
			role("textbox", "Caption")),
	}
}

func listItems(t testing.TB) []any {
	picker := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewBuilder(&s.Blocks).
			Block(form.NewBuilderBlock("quote", func(q *quote) []form.Component {
				return []form.Component{form.NewTextInput(&q.Text)}
			}).Icon("quote").Group("Text").MaxItems(1)).
			Block(figureBlock().Icon("image").Group("Media")).
			AddActionLabel("Add a block").
			BlockPickerColumns(2).
			BlockPickerWidth(schema.WidthLG).
			Searchable().
			BlockIcons().
			WithoutBlockNumbers())
	})
	previews := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewBuilder(&s.Blocks).Block(figureBlock()).BlockPreviews())
	})
	siblings := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewRepeater(&s.Credits).Schema(func(c *credit) []form.Component {
			return []form.Component{
				form.NewTextInput(&c.Name),
				form.NewSelect(&c.Role).Options(roles...).DisableOptionsWhenSelectedInSiblingRepeaterItems(),
			}
		}))
	})

	return []any{
		formCase("a block picker of icons in groups and columns, searchable, with one quote at most", halogen.OperationEdit, picker,
			map[string]any{"blocks": []any{map[string]any{"type": "quote", "data": map[string]any{"text": "Ship it."}}}},
			role("textbox", "Text"), role("button", "Add a block")),
		formCase("blocks that show a preview until the user edits them", halogen.OperationEdit, previews,
			map[string]any{"blocks": []any{map[string]any{"type": "figure", "data": map[string]any{"caption": "The team at RustConf"}}}},
			text("The team at RustConf")),
		formCase("items whose role options that another item chose can't be chosen", halogen.OperationEdit, siblings,
			map[string]any{"credits": []any{map[string]any{"name": "Ada Lovelace", "role": "edit"}, map[string]any{"name": "Grace Hopper", "role": nil}}},
			role("textbox", "Name"), role("combobox", "Role")),
	}
}

func listModes(t testing.TB) []any {
	credits := map[string]any{"credits": []any{
		map[string]any{"name": "Ada Lovelace", "role": "edit"},
		map[string]any{"name": "Grace Hopper", "role": "photo"},
	}}
	name := func(c *credit) *string { return &c.Name }
	table := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewRepeater(&s.Credits).
			Schema(func(c *credit) []form.Component {
				return []form.Component{form.NewTextInput(&c.Name).Required(), form.NewSelect(&c.Role).Options(roles...)}
			}).
			Table(
				form.NewRepeaterColumn("Name").MarkAsRequired(),
				form.NewRepeaterColumn("Role").Width("12rem").Alignment(schema.AlignmentStart),
			).
			Compact().
			ItemLabel(name))
	})
	cards := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewRepeater(&s.Credits).
			Schema(func(c *credit) []form.Component {
				return []form.Component{form.NewTextInput(&c.Name), form.NewTextInput(&c.Role)}
			}).
			Grid(2).
			ItemLabel(name).
			ItemNumbers().
			WithoutItemLabelTruncation().
			ReorderableWithButtons().
			RequiresDeleteConfirmation().
			ExtraItemActions(func(c *credit) []form.Action {
				return []form.Action{action.NewCopyClientAction("Copy name", &c.Name)}
			}).
			AddActionAlignment(schema.AlignmentEnd))
	})
	simple := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewRepeater(&s.Credits).
			Simple(func(c *credit) form.Component { return form.NewTextInput(&c.Name) }).
			ItemLabel(name).
			AddBetween())
	})
	started := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewRepeater(&s.Credits).
			Schema(func(c *credit) []form.Component { return []form.Component{form.NewTextInput(&c.Name)} }).
			DefaultItems(2).
			MinItems(1))
	})
	blocks := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewBuilder(&s.Blocks).
			Block(form.NewBuilderBlock("quote", func(q *quote) []form.Component {
				return []form.Component{form.NewTextInput(&q.Text)}
			})).
			AddBetween().
			AddActionAlignment(schema.AlignmentCenter).
			ReorderableWithButtons().
			RequiresDeleteConfirmation().
			WithoutBlockLabelTruncation())
	})
	reordered := formOf(t, func(p *presented) *form.Form {
		return form.New(
			form.NewFileUpload(&p.Gallery).ReorderableWithButtons(),
			form.NewTagsInput(&p.Tags).ReorderableWithButtons(),
		)
	})

	return []any{
		formCase("compact items in the rows of a table, under columns that head their fields", halogen.OperationEdit, table, credits,
			role("columnheader", "Role"), role("button", "Reorder Grace Hopper"), role("textbox", "Name")),
		clicking(formCase("numbered cards in a grid, moved by buttons too, deleted once confirmed, with an action of their own", halogen.OperationEdit, cards, credits,
			role("group", "2. Grace Hopper"), role("button", "Move 2. Grace Hopper up"), role("button", "Copy name"), role("alertdialog", "Delete 1. Ada Lovelace?")),
			role("button", "Delete 1. Ada Lovelace")),
		formCase("items of one field each, with a button between two that adds one there", halogen.OperationEdit, simple, credits,
			role("group", "Ada Lovelace"), role("button", "Insert after Ada Lovelace")),
		formCase("a new record that starts with two items", halogen.OperationCreate, started, map[string]any{}, role("group", "Item 2")),
		formCase("blocks with a button between two, deleted once confirmed", halogen.OperationEdit, blocks,
			map[string]any{"blocks": []any{
				map[string]any{"type": "quote", "data": map[string]any{"text": "Ship it."}},
				map[string]any{"type": "quote", "data": map[string]any{"text": "Then fix it."}},
			}},
			role("button", "Reorder Quote 2"), role("button", "Move Quote 2 up"), role("button", "Insert after Quote 1")),
		formCase("files and tags that the user reorders by handle and by buttons", halogen.OperationEdit, reordered,
			map[string]any{"gallery": []any{"a.png", "b.png"}, "tags": []any{"rust", "web"}},
			role("button", "Reorder b.png"), role("button", "Move b.png up"), role("button", "Reorder web"), role("button", "Move web back")),
	}
}
