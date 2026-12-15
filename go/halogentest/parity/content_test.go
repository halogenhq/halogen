package parity

import (
	"context"
	"maps"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"v1/rich-editor.json":                 richEditor,
		"v1/rich-editor-tools.json":           richEditorTools,
		"v1/rich-editor-content.json":         richEditorContent,
		"v1/markdown-editor.json":             markdownEditor,
		"v1/markdown-editor-attachments.json": markdownEditorAttachments,
		"v1/repeater.json":                    repeater,
		"v1/builder.json":                     builder,
		"v1/list-items.json":                  listItems,
		"v1/list-modes.json":                  listModes,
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

func richEditor(t testing.TB) []halogentest.Parts {
	full := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewRichEditor(&r.Content))
	})
	own := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewRichEditor(&r.Excerpt).ToolbarButtons(
			[]schema.RichEditorTool{schema.RichEditorToolBold},
			[]schema.RichEditorTool{schema.RichEditorToolBulletList},
		))
	})

	return []halogentest.Parts{
		{Form: new(full)},
		{Form: new(own)},
	}
}

func richEditorTools(t testing.TB) []halogentest.Parts {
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

	return []halogentest.Parts{
		{Form: new(tools)},
	}
}

func richEditorContent(t testing.TB) []halogentest.Parts {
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

	return []halogentest.Parts{
		{Form: new(content)},
	}
}

func markdownEditor(t testing.TB) []halogentest.Parts {
	full := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewMarkdownEditor(&r.Body))
	})
	own := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewMarkdownEditor(&r.Body).ToolbarButtons([]schema.MarkdownEditorTool{schema.MarkdownEditorToolBold}).Default("Thanks!"))
	})

	return []halogentest.Parts{
		{Form: new(full)},
		{Form: new(own)},
	}
}

func markdownEditorAttachments(t testing.TB) []halogentest.Parts {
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

	return []halogentest.Parts{
		{Form: new(attached)},
	}
}

func repeater(t testing.TB) []halogentest.Parts {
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

	return []halogentest.Parts{
		{Form: new(cards)},
		{Form: new(fixed)},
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

func builder(t testing.TB) []halogentest.Parts {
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

	return []halogentest.Parts{
		{Form: new(blocks)},
		{Form: new(fixed)},
	}
}

func listItems(t testing.TB) []halogentest.Parts {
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
				form.NewSelect(&c.Role).Options(roles...).DistinctSiblingOptions(),
			}
		}))
	})

	return []halogentest.Parts{
		{Form: new(picker)},
		{Form: new(previews)},
		{Form: new(siblings)},
	}
}

func listModes(t testing.TB) []halogentest.Parts {
	name := func(c *credit) *string { return &c.Name }
	table := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewRepeater(&s.Credits).
			Schema(func(c *credit) []form.Component {
				return []form.Component{form.NewTextInput(&c.Name).Required(), form.NewSelect(&c.Role).Options(roles...)}
			}).
			Table(
				form.NewTableColumn("Name").MarkAsRequired(),
				form.NewTableColumn("Role").Width("12rem").Alignment(schema.AlignmentStart),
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

	return []halogentest.Parts{
		{Form: new(table)},
		{Form: new(cards)},
		{Form: new(simple)},
		{Form: new(started)},
		{Form: new(blocks)},
		{Form: new(reordered)},
	}
}
