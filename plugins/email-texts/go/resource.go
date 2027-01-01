package emailtexts

import (
	"context"
	"strconv"

	laravel "go.laravel.com"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// resource is the page of an email.
func (p *Plugin[U]) resource(email *declaration) *halogen.StoreResource[LanguageText, U] {
	store := texts[U]{p, email}
	test, reset := SendTest[U]{p, email}, ResetText[U]{p, email}

	return halogen.NewStoreResource(store, func(t *LanguageText) *string { return &t.Locale }).
		Slug(email.name).
		Placement(&p.placement).
		Policy(p.policy()).
		ModelLabel("email text").
		PluralModelLabel("email texts").
		NavigationLabel(*email.label).
		NavigationIcon(schema.IconMail).
		NavigationBadgeFunc(func(ctx context.Context, _ *U) (*schema.NavigationBadge, error) {
			count, err := store.needingAttention(ctx)
			if err != nil || count == 0 {
				return nil, err
			}

			return &schema.NavigationBadge{
				Label: strconv.Itoa(count), Color: schema.ColorDanger, Tooltip: new(lang.Get(ctx, "Texts that aren't sent")),
			}, nil
		}).
		RecordTitleAttribute(func(t *LanguageText) *string { return &t.Language }).
		WithoutCreatePage().
		PageHeadingFunc(func(ctx context.Context, _ halogen.RecordLessPage, _ *U) (schema.PageHeading, error) {
			return schema.PageHeading{Title: new(email.label.Message(ctx)), Subheading: email.describe(ctx)}, nil
		}).
		RecordHeadingFunc(func(ctx context.Context, _ schema.Operation, _ *U, text *LanguageText) (schema.PageHeading, error) {
			if text.notice != "" {
				return schema.PageHeading{Subheading: &text.notice}, nil
			}

			return schema.PageHeading{Subheading: email.describe(ctx)}, nil
		}).
		Form(email.form).
		Table(listOf).
		Infolist(email.infolist).
		RecordActions(action.NewEditAction(), action.NewRecordAction(reset)).
		ViewHeaderActions(action.NewEditAction(), action.NewRecordAction(test), action.NewRecordAction(reset)).
		EditHeaderActions(action.NewRecordAction(test), action.NewRecordAction(reset))
}

func (d *declaration) describe(ctx context.Context) *string {
	if d.description == nil {
		return nil
	}

	return new(d.description.Message(ctx))
}

func (d *declaration) form(t *LanguageText) *form.Form {
	return form.New(
		form.NewTextInput(&t.Subject).Label("Subject").MergeTags(d.subjectTags()...).Required().MaxLength(255).ColumnSpanFull(),
		form.NewRichEditor(&t.Body).Label("Body").MergeTags(d.tags...).
			ToolbarButtons(
				[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolUnderline, schema.RichEditorToolLink},
				[]schema.RichEditorTool{schema.RichEditorToolH2, schema.RichEditorToolH3},
				[]schema.RichEditorTool{schema.RichEditorToolBulletList, schema.RichEditorToolOrderedList, schema.RichEditorToolBlockquote, schema.RichEditorToolHorizontalRule},
				[]schema.RichEditorTool{schema.RichEditorToolMergeTags},
				[]schema.RichEditorTool{schema.RichEditorToolUndo, schema.RichEditorToolRedo},
			).
			Required().ColumnSpanFull(),
		previewEntry(),
		form.NewSection("Default text").
			Description("What goes out while this language has no text of yours.").
			Schema(
				entries.NewComputedTextEntry("default_subject", func(ctx context.Context, t *LanguageText) string {
					return d.shownSubject(ctx, t.defaults)
				}).Label("Subject"),
				entries.NewComputedTextEntry("default_body", func(ctx context.Context, t *LanguageText) *string {
					body, err := d.shownBody(ctx, t.defaults)
					if err != nil {
						laravel.Report(ctx, err)

						return nil
					}

					return &body
				}).Label("Body").HTML(),
			).
			Columns(1).Collapsed().ColumnSpanFull(),
	)
}

func (d *declaration) infolist(t *LanguageText) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&t.State).Label("Text").Badge().Labels(stateLabels...).Colors(stateColors...),
		entries.NewTextEntry(&t.UpdatedAt).Label("Changed").Since().Placeholder("–"),
		previewEntry(),
	)
}

func previewEntry() *entries.CustomEntry {
	return entries.NewComputedCustomEntry("preview", previewComponent, func(_ context.Context, t *LanguageText) *preview { return t.preview }).
		Label("Preview").PropsFunc(previewPropsIn).ColumnSpanFull()
}

func listOf(t *LanguageText) *table.Table {
	return table.New(
		table.NewTextColumn(&t.Language).Label("Language"),
		table.NewTextColumn(&t.Subject).Label("Subject").Wrap(),
		table.NewTextColumn(&t.State).Label("Text").Badge().Labels(stateLabels...).Colors(stateColors...),
		table.NewTextColumn(&t.UpdatedAt).Label("Changed").Since().Placeholder("–"),
	).WithoutPagination()
}
