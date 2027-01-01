package parity

import (
	"context"
	"maps"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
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

type review struct {
	ID      int64   `json:"id"`
	Content *string `json:"content"`
	Excerpt *string `json:"excerpt"`
	Body    string  `json:"body"`
}

type credit struct {
	Name string `json:"name"`
	Role string `json:"role"`
}

type credited struct {
	ID      int64                 `json:"id"`
	Credits db.JSON[[]credit]     `json:"credits"`
	Blocks  db.JSON[[]storyBlock] `json:"blocks"`
}

type moved struct {
	ID      int64                 `json:"id"`
	Credits db.JSON[[]credit]     `json:"credits"`
	Blocks  db.JSON[[]storyBlock] `json:"blocks"`
	Links   db.JSON[[][2]string]  `json:"links"`
	Gallery db.JSON[[]string]     `json:"gallery"`
	Tags    db.JSON[[]string]     `json:"tags"`
}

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

var roles = []form.SelectOption{form.Option("photo", "Photography"), form.Option("edit", "Editing")}

func richEditor(t testing.TB) []conformance.Parts {
	full := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewRichEditor(&r.Content))
	})
	own := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewRichEditor(&r.Excerpt).ToolbarButtons(
			[]schema.RichEditorTool{schema.RichEditorToolBold},
			[]schema.RichEditorTool{schema.RichEditorToolBulletList},
		))
	})

	return []conformance.Parts{
		{Form: new(full)},
		{Form: new(own)},
	}
}

func richEditorTools(t testing.TB) []conformance.Parts {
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
			MaxHeight("40rem").
			MinLength(10).
			MaxLength(300).
			BelowContent(form.NewCharacterCountSlot()))
	})

	return []conformance.Parts{
		{Form: new(tools)},
	}
}

func richEditorContent(t testing.TB) []conformance.Parts {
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
			Mentions(func(s *staff) *string { return &s.Name }, nil).
			MergeTags(form.Option("first_name", "First name")))
	})

	return []conformance.Parts{
		{Form: new(content)},
	}
}

func markdownEditor(t testing.TB) []conformance.Parts {
	full := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewMarkdownEditor(&r.Body))
	})
	own := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewMarkdownEditor(&r.Body).ToolbarButtons([]schema.MarkdownEditorTool{schema.MarkdownEditorToolBold}).Default("Thanks!"))
	})

	return []conformance.Parts{
		{Form: new(full)},
		{Form: new(own)},
	}
}

func markdownEditorAttachments(t testing.TB) []conformance.Parts {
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

	return []conformance.Parts{
		{Form: new(attached)},
	}
}

func repeater(t testing.TB) []conformance.Parts {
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

	return []conformance.Parts{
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

func builder(t testing.TB) []conformance.Parts {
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

	return []conformance.Parts{
		{Form: new(blocks)},
		{Form: new(fixed)},
	}
}

func listItems(t testing.TB) []conformance.Parts {
	picker := formOf(t, func(s *credited) *form.Form {
		return form.New(form.NewBuilder(&s.Blocks).
			Block(form.NewBuilderBlock("quote", func(q *quote) []form.Component {
				return []form.Component{form.NewTextInput(&q.Text)}
			}).Icon("quote").Group("Text").MaxItems(1)).
			Block(figureBlock().Icon("image").Group("Media")).
			AddActionLabel("Add a block").
			Searchable().
			BlockIcons())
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

	return []conformance.Parts{
		{Form: new(picker)},
		{Form: new(previews)},
		{Form: new(siblings)},
	}
}

func listModes(t testing.TB) []conformance.Parts {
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
			RequiresDeleteConfirmation().
			ExtraItemActions(func(c *credit) []form.Action {
				return []form.Action{action.NewCopyClientAction("Copy name", &c.Name)}
			}))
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
			RequiresDeleteConfirmation())
	})
	reordered := formOf(t, func(p *presented) *form.Form {
		return form.New(
			form.NewFileUpload(&p.Gallery).Reorderable(),
			form.NewTagsInput(&p.Tags).Reorderable(),
		)
	})
	handles := formOf(t, func(m *moved) *form.Form {
		return form.New(
			form.NewRepeater(&m.Credits).
				Schema(func(c *credit) []form.Component { return []form.Component{form.NewTextInput(&c.Name)} }).
				ItemLabel(name).
				WithoutReorderingButtons(),
			form.NewBuilder(&m.Blocks).
				Block(form.NewBuilderBlock("quote", func(q *quote) []form.Component {
					return []form.Component{form.NewTextInput(&q.Text)}
				})).
				WithoutReorderingButtons(),
			form.NewKeyValue(&m.Links).WithoutReorderingButtons(),
			form.NewFileUpload(&m.Gallery).Reorderable().WithoutReorderingButtons(),
			form.NewTagsInput(&m.Tags).Reorderable().WithoutReorderingButtons(),
		)
	})

	return []conformance.Parts{
		{Form: new(table)},
		{Form: new(cards)},
		{Form: new(simple)},
		{Form: new(started)},
		{Form: new(blocks)},
		{Form: new(reordered)},
		{Form: new(handles)},
	}
}
