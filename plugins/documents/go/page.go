package documents

import (
	"context"
	"strconv"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// DocumentRow is a kept document as the Documents page lists it.
type DocumentRow struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
	// Document is the ID of its Document.
	Document string `json:"document"`
	// Label is the document's label, or its ID once the application has it no
	// more.
	Label string `json:"label"`
	// Record is the record's title for a user who may view it, or else its
	// morph name.
	Record string `json:"record"`
	// RecordDetail is what kind of record it is, or its key for a user who may
	// not view it.
	RecordDetail string `json:"record_detail"`
	// RecordURL is the record's page, for a user who may open it.
	RecordURL string `json:"record_url"`
	Version   int64  `json:"version"`
	// Size is in bytes.
	Size   int64     `json:"size"`
	MadeBy *string   `json:"made_by"`
	MadeAt time.Time `json:"made_at"`
	// SentTo is the address that the newest email went to.
	SentTo *string    `json:"sent_to"`
	SentAt *time.Time `json:"sent_at"`
	// HasEmail is whether the document has an email.
	HasEmail bool `json:"has_email"`
}

// DocumentFiles lists, finds and deletes the documents that the plugin keeps
// for the request's tenant.
type DocumentFiles[U User] struct{}

// Capabilities returns the columns that the list sorts by, its filters, and that
// it searches.
func (DocumentFiles[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id", "name"}, Searchable: true, Filterable: []string{"document", "made_at"}}
}

// Records returns the page of kept documents that query asks for.
func (DocumentFiles[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[DocumentRow], error) {
	kept := inTenant(ctx).WhereContainsIf(query.Search != "", "name", query.Search)
	if document, ok := query.Filters["document"]; ok {
		kept = kept.WhereEq("document", document.Value)
	}
	from, until := table.Period(ctx, query.Filters["made_at"])
	if from != nil {
		kept = kept.Where("created_at", ">=", *from)
	}
	if until != nil {
		kept = kept.Where("created_at", "<=", *until)
	}
	total, err := kept.Count(ctx)
	if err != nil {
		return halogen.SourcePage[DocumentRow]{}, err
	}
	for _, level := range query.Sort {
		direction := db.Asc
		if level.Descending {
			direction = db.Desc
		}
		kept = kept.OrderByDirection(level.Name, direction)
	}
	page, err := kept.Offset(query.Offset()).Limit(query.PerPage).Get(ctx)
	if err != nil {
		return halogen.SourcePage[DocumentRow]{}, err
	}
	rows, err := rowsOf[U](ctx, page)

	return halogen.SourcePage[DocumentRow]{Rows: rows, Total: new(total)}, err
}

// Find returns the kept document whose ID is key, or nil.
func (DocumentFiles[U]) Find(ctx context.Context, key string, _ *U) (*DocumentRow, error) {
	kept, err := keptByKey(ctx, key)
	if err != nil || kept == nil {
		return nil, err
	}
	rows, err := rowsOf[U](ctx, []KeptDocument{*kept})
	if err != nil {
		return nil, err
	}

	return &rows[0], nil
}

// Exists reports whether a kept document's ID is key. Whoever may list the
// documents finds every one of the tenant's, so one that Find doesn't give is
// deleted.
func (DocumentFiles[U]) Exists(ctx context.Context, key string) (bool, error) {
	kept, err := keptByKey(ctx, key)

	return kept != nil, err
}

// Delete deletes the kept document whose ID is key, and its file.
func (DocumentFiles[U]) Delete(ctx context.Context, key string, _ *U) error {
	kept, err := found(keptByKey(ctx, key))
	if err != nil {
		return err
	}

	return kept.Forget(ctx)
}

func keptByKey(ctx context.Context, key string) (*KeptDocument, error) {
	id, err := strconv.ParseInt(key, 10, 64)
	if err != nil {
		return nil, nil
	}

	return orNil(inTenant(ctx).WhereEq("id", id).First(ctx))
}

func found(kept *KeptDocument, err error) (*KeptDocument, error) {
	if err == nil && kept == nil {
		return nil, &db.NotFoundError{Table: KeptDocument{}.TableName()}
	}

	return kept, err
}

func rowsOf[U User](ctx context.Context, kept []KeptDocument) ([]DocumentRow, error) {
	plugin, err := halogen.PluginOf[*Plugin[U]](ctx)
	if err != nil {
		return nil, err
	}
	// Oldest first, so that the newest email of each is the one that stays.
	sends, err := model.Query[DocumentSend]().WhereIn("document_id", model.Keys(kept)).OrderBy("id").Get(ctx)
	if err != nil {
		return nil, err
	}
	sent := make(map[int64]DocumentSend, len(sends))
	for _, send := range sends {
		sent[send.DocumentID] = send
	}
	rows := make([]DocumentRow, len(kept))
	records := map[string][]string{}
	for i, file := range kept {
		rows[i] = DocumentRow{
			ID: file.ID, Name: file.Name, Document: file.Document, Label: file.Document, Record: file.RecordType,
			RecordDetail: file.RecordKey, Version: file.Version, Size: file.Size, MadeBy: file.MadeBy, MadeAt: file.CreatedAt,
		}
		if document, ok := plugin.document(file.Document); ok {
			rows[i].Label, rows[i].HasEmail = document.label.Message(ctx), document.hasEmail
		}
		if send, ok := sent[file.ID]; ok {
			rows[i].SentTo, rows[i].SentAt = &send.Recipient, &send.CreatedAt
		}
		records[file.RecordType] = append(records[file.RecordType], file.RecordKey)
	}
	for kind, keys := range records {
		links, err := halogen.RecordLinks(ctx, kind, keys)
		if err != nil {
			return nil, err
		}
		for i, file := range kept {
			if link, ok := links[file.RecordKey]; ok && file.RecordType == kind {
				rows[i].Record, rows[i].RecordDetail, rows[i].RecordURL = link.Title, link.ModelLabel, link.URL
			}
		}
	}

	return rows, nil
}

// An application may have documents of its own at documents.
func documentsResource[U User](viewAny ability.Ability[U]) *halogen.StoreResource[DocumentRow, U] {
	return halogen.NewStoreResource(DocumentFiles[U]{}, func(d *DocumentRow) *int64 { return &d.ID }).
		Slug("generated-documents").
		Policy(policy(viewAny)).
		ModelLabel("document").
		PluralModelLabel("documents").
		NavigationLabel("Documents").
		NavigationIcon(schema.IconFiles).
		RecordTitleAttribute(func(d *DocumentRow) *string { return &d.Name }).
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		Table(func(d *DocumentRow) *table.Table {
			return table.New(
				table.NewTextColumn(&d.Name).Label("Name").Searchable().Sortable(),
				table.NewTextColumn(&d.Label).Label("Document").Badge(),
				table.NewTextColumn(&d.Record).
					Label("Record").
					DescriptionFunc(func(_ context.Context, row *DocumentRow) string { return row.RecordDetail }).
					URLFunc(func(_ context.Context, row *DocumentRow) (string, error) { return row.RecordURL, nil }),
				table.NewTextColumn(&d.Version).Label("Version").Numeric(0),
				table.NewTextColumn(&d.Size).
					Label("Size").
					DivideBy(1000).Numeric(1).Suffix(" kB").
					ToggleableHiddenByDefault(),
				table.NewTextColumn(&d.MadeAt).
					Label("Made").
					Since().
					DateTimeTooltip().
					DescriptionFunc(func(_ context.Context, row *DocumentRow) string { return textOf(row.MadeBy) }),
				table.NewTextColumn(&d.SentTo).Label("Last sent to").Placeholder("Not sent").Toggleable(),
				table.NewTextColumn(&d.SentAt).Label("Sent").Since().DateTimeTooltip().ToggleableHiddenByDefault(),
			).
				Filters(table.NewSelectFilter(&d.Document).
					Label("Document").
					OptionsFunc(func(ctx context.Context, _ *U) ([]schema.SelectOption, error) {
						plugin, err := halogen.PluginOf[*Plugin[U]](ctx)
						if err != nil {
							return nil, err
						}

						return plugin.options(ctx), nil
					}),
					table.NewDateFilter(&d.MadeAt).Label("Made")).
				DefaultSort(&d.ID, table.SortDirectionDesc).
				EmptyStateHeading("No documents").
				EmptyStateDescription("A document that the panel keeps comes here once someone opens it.").
				EmptyStateIcon(schema.IconFiles).
				Paginated(25, 50, 100)
		}).
		RecordActions(
			action.NewRecordAction(OpenKeptDocument[U]{}),
			action.NewRecordAction(EmailKeptDocument[U]{}),
			action.NewDeleteAction(),
		).
		// A document is a record's own paper, so the page deletes one at a time.
		ToolbarActions()
}

func textOf(text *string) string {
	if text == nil {
		return ""
	}

	return *text
}

// OpenKeptDocument opens a kept document over the Documents page.
type OpenKeptDocument[U User] struct{}

// Definition labels the action and lets the browser show its file.
func (OpenKeptDocument[U]) Definition(d *action.Definition[DocumentRow, struct{}]) *action.Definition[DocumentRow, struct{}] {
	return d.Label("Open").Icon(schema.IconEye).Openable()
}

// Authorize lets the users who see the documents open one.
func (OpenKeptDocument[U]) Authorize(ctx context.Context, user *U, _ *DocumentRow) error {
	return View[U]()(ctx, user)
}

// Handle answers with the file.
func (OpenKeptDocument[U]) Handle(ctx context.Context, row *DocumentRow, _ *U, _ struct{}) (*action.Result, error) {
	kept, err := found(keptByKey(ctx, strconv.FormatInt(row.ID, 10)))
	if err != nil {
		return nil, err
	}

	return answer(ctx)(contentsOf(ctx, kept)), nil
}

// EmailKeptInput is the address that EmailKeptDocument sends a kept document
// to.
type EmailKeptInput struct {
	To string `json:"to"`
}

// EmailKeptDocument emails a kept document again, that version of it, with the
// application's own words.
type EmailKeptDocument[U User] struct{}

// Definition labels the action and asks for the address, which opens with the
// last one.
func (EmailKeptDocument[U]) Definition(d *action.Definition[DocumentRow, EmailKeptInput]) *action.Definition[DocumentRow, EmailKeptInput] {
	return d.Label("Send by email").
		Icon(schema.IconMail).
		VisibleFunc(func(row *DocumentRow) bool { return row.HasEmail }).
		WithoutDatabaseTransactions().
		Schema(func(in *EmailKeptInput) []form.Component { return []form.Component{emailField(&in.To)} }).
		FillFunc(func(_ context.Context, row *DocumentRow) (EmailKeptInput, error) {
			return EmailKeptInput{To: textOf(row.SentTo)}, nil
		})
}

// Authorize lets the users who change the documents email one.
func (EmailKeptDocument[U]) Authorize(ctx context.Context, user *U, _ *DocumentRow) error {
	return Manage[U]()(ctx, user)
}

// Handle queues the email, unless the document's record is gone.
func (EmailKeptDocument[U]) Handle(ctx context.Context, row *DocumentRow, user *U, input EmailKeptInput) (*action.Result, error) {
	plugin, err := halogen.PluginOf[*Plugin[U]](ctx)
	if err != nil {
		return nil, err
	}
	kept, err := found(keptByKey(ctx, strconv.FormatInt(row.ID, 10)))
	if err != nil {
		return nil, err
	}
	document, ok := plugin.document(kept.Document)
	if !ok {
		return nil, &db.NotFoundError{Table: kept.TableName()}
	}
	sentBy, err := halogen.UserNameOf(ctx, user)
	if err != nil {
		return nil, err
	}
	switch exists, err := document.email(ctx, kept, input.To, sentBy); {
	case err != nil:
		return notSent(ctx, err), nil
	case !exists:
		return action.Danger(lang.Get(ctx, "The record no longer exists.")), nil
	}

	return onItsWay(ctx, input.To)
}
