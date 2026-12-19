package admin

import (
	"context"
	"fmt"
	"strings"
	"unicode/utf8"

	"go.laravel.com/db"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/urls"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/export/xlsx"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/tenancy"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// SubscriberInput is what the create form asks besides the reader's columns.
type SubscriberInput struct {
	// SendConfirmation mails a reader whom the team adds the link that
	// confirms their address. One who already confirmed by phone or at a
	// meetup doesn't need it.
	SendConfirmation bool `json:"send_confirmation"`
}

// SubscriberExportOptions is what the team chooses as it exports the list.
type SubscriberExportOptions struct {
	// MaskAddresses hides the readers' addresses, as a sponsor's report
	// does. The mailing service needs them.
	MaskAddresses bool `json:"mask_addresses"`
}

// SubscriberImportOptions is what the team chooses as it imports a sign-up
// sheet.
type SubscriberImportOptions struct {
	// SendConfirmation mails each new reader the link that confirms their
	// address.
	SendConfirmation bool `json:"send_confirmation"`
}

// Subscribers is each title's newsletter readers, whom the community team
// looks up for support and adds one after another from support requests, so
// a create returns to the list. Its writes skip the panel's transaction,
// since the double opt-in mail that a create sends mustn't wait on one.
func Subscribers() *Resource[models.Subscriber] {
	return panels.NewResource[models.Subscriber]().
		ModelLabel(newsroom.Words.Label("subscribers.model")).
		PluralModelLabel(newsroom.Words.Label("subscribers.plural")).
		NavigationLabel(newsroom.Words.Label("subscribers.navigation")).
		TenantOwnershipRelationship(func(s *models.Subscriber) *int64 { return &s.PublicationID }).
		WithoutDatabaseTransactions().
		GloballySearchableAttributes(func(p *models.Subscriber) []any { return []any{&p.Email, &p.FirstName, &p.LastName} }).
		RecordTitleAttribute(func(s *models.Subscriber) *string { return &s.Email }).
		Policy(Policy[models.Subscriber]{
			Owner:   "SubscriberPolicy",
			ViewAny: policies.ManageSubscribers,
			Create:  policies.ManageSubscribers,
			View:    policies.ViewSubscriber,
			Update:  policies.ManageSubscriber,
			Delete:  policies.ManageSubscriber,
			Export:  policies.ExportSubscribers,
		}).
		// Readers' personal data stays out of AI clients, whoever connects
		// them.
		AI(func(*models.Subscriber) *ai.Access { return ai.NewAccess() }).
		CreatePageRedirectFunc(func(*models.Subscriber) halogen.RedirectPage { return halogen.RedirectPageIndex }).
		AfterCreate(sendConfirmation).
		FormWithExtra(func(s *models.Subscriber, in *SubscriberInput) *form.Form {
			return form.New(
				// Addresses are stored lowercased, so that a reader can't
				// subscribe twice in two cases.
				form.NewTextInput(&s.Email).
					Label(newsroom.Words.Label("subscribers.email")).
					Email().
					Required().
					MaxLength(255).
					Unique().
					Placeholder("reader@example.com").
					MutateDehydratedStateFunc(strings.ToLower).
					ColumnSpanFull(),
				form.NewTextInput(&s.FirstName).Label(newsroom.Words.Label("subscribers.first_name")).Required().MaxLength(100),
				form.NewTextInput(&s.LastName).Label(newsroom.Words.Label("subscribers.last_name")).MaxLength(100),
				form.NewSelect(&s.Status).Label(newsroom.Words.Label("subscribers.status")).Options(subscriberStatuses...).Required().Default(models.SubscriberStatusPending),
				form.NewRadio(&s.Locale).Label(newsroom.Words.Label("subscribers.language")).Options(locales...).Default("en").Inline(),
				form.NewCheckboxList(&s.Interests).Label(newsroom.Words.Label("subscribers.editions")).Options(editions()...).Columns(2).ColumnSpanFull(),
				form.NewHidden(&s.Source).Default("panel"),
				form.NewToggle(&in.SendConfirmation).
					Label(newsroom.Words.Label("subscribers.send_confirmation")).
					HelperText(newsroom.Words.Label("subscribers.send_confirmation_help")).
					Default(true).
					VisibleOn(schema.OperationCreate).
					VisibleWhen(form.Field(&s.Status).Eq(models.SubscriberStatusPending)).
					ColumnSpanFull(),
			).Columns(2)
		}).
		// A reader's page: their address to copy, where they stand in the
		// double opt-in, the editions they read and where they subscribed.
		Infolist(func(s *models.Subscriber) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&s.Email).Label(newsroom.Words.Label("subscribers.email")).Icon(schema.IconMail).InlineLabel().Copyable(),
				entries.NewTextEntry(&s.Status).Label(newsroom.Words.Label("subscribers.status")).Badge().Labels(statusLabels()...).Colors(statusColors()...),
				entries.NewComputedTextEntry("editions", func(_ context.Context, s *models.Subscriber) []string {
					names := make([]string, len(s.Interests.V))
					for i, key := range s.Interests.V {
						names[i] = edition(key)
					}
					return names
				}).List().Bulleted().Placeholder(newsroom.Words.Label("subscribers.no_edition")),
				entries.NewTextEntry(&s.Source).Label(newsroom.Words.Label("subscribers.subscribed_from")).Labels(labelsOf(models.SubscriberSources, models.SubscriberSource.Label)...),
				entries.NewTextEntry(&s.ConfirmedAt).Label(newsroom.Words.Label("subscribers.confirmed")).Since().DateTimeTooltip().Placeholder(newsroom.Words.Label("subscribers.not_yet")),
			)
		}).
		Table(func(s *models.Subscriber) *table.Table {
			return table.New(
				// A bounced address or a reader who wrote in is looked up by
				// the address alone, and by name apart from it.
				table.NewTextColumn(&s.Email).Label(newsroom.Words.Label("subscribers.email")).Sortable().SearchableIndividually(),
				// It sorts by the first name, which every reader has.
				table.NewComputedTextColumn("name", func(_ context.Context, s *models.Subscriber) string {
					if s.LastName == nil {
						return s.FirstName
					}
					return s.FirstName + " " + *s.LastName
				}).
					Label(newsroom.Words.Label("subscribers.name")).
					SortableBy(&s.FirstName, &s.Email).
					SearchableBy(&s.FirstName, &s.LastName).
					SearchableIndividually(),
				table.NewTextColumn(&s.Status).Label(newsroom.Words.Label("subscribers.status")).Badge().Labels(statusLabels()...).Colors(statusColors()...),
				table.NewTextColumn(&s.CreatedAt).Label(newsroom.Words.Label("subscribers.subscribed")).Date().Sortable(),
			).
				// A sponsor's report or a cleanup starts from a segment that
				// the query builder puts together, such as the readers who
				// subscribed from an import last year and never confirmed.
				// The team sets several filters before looking at the list,
				// so the list waits for Apply, in a sidebar that it collapses
				// to read wide rows.
				Filters(
					table.NewSelectFilter(&s.Status).Label(newsroom.Words.Label("subscribers.status")).Options(subscriberStatuses...).
						Default(models.SubscriberStatusSubscribed).AlwaysVisible(),
					table.NewTernaryFilter(&s.ConfirmedAt).Label(newsroom.Words.Label("subscribers.confirmed")).Default(true),
					table.NewDateFilter(&s.CreatedAt).Label(newsroom.Words.Label("subscribers.subscribed")),
					// The section heads the segment; the builder under it
					// names what it holds.
					table.NewQueryBuilder().Label(newsroom.Words.Label("subscribers.rules")).AlwaysVisible().Constraints(
						table.NewTextConstraint(&s.Email).Label(newsroom.Words.Label("subscribers.email")),
						table.NewTextConstraint(&s.FirstName).Label(newsroom.Words.Label("subscribers.first_name")),
						table.NewTextConstraint(&s.LastName).Label(newsroom.Words.Label("subscribers.last_name")),
						table.NewSelectConstraint(&s.Status).Label(newsroom.Words.Label("subscribers.status")).Options(subscriberStatuses...),
						table.NewSelectConstraint(&s.Locale).Label(newsroom.Words.Label("subscribers.language")).Options(locales...),
						table.NewSelectConstraint(&s.Source).Label(newsroom.Words.Label("subscribers.subscribed_from")).EnumOptions(models.SubscriberSources...),
						table.NewDateConstraint(&s.CreatedAt).Label(newsroom.Words.Label("subscribers.subscribed")),
						table.NewDateConstraint(&s.ConfirmedAt).Label(newsroom.Words.Label("subscribers.confirmed")),
					),
				).
				FiltersLayout(schema.FiltersLayoutBeforeContentCollapsible).
				DeferFilters().
				FiltersFormSchema(
					table.NewFiltersSection(newsroom.Words.Label("subscribers.subscription")).Filters("status", "confirmed_at", "created_at"),
					table.NewFiltersSection(newsroom.Words.Label("subscribers.segment")).
						Description(newsroom.Words.Label("subscribers.segment_help")).
						Collapsible().
						Filters("builder"),
				).
				// Its rows are striped, which keeps the eye on one reader
				// across the row.
				Striped().
				// A search names a reader by their email, which neither the
				// browser nor a saved view keeps.
				WithoutQueryPersistence().
				WithoutSavedViews().
				// A part of an address or a name finds a reader among a
				// million through a trigram index.
				SearchMode(schema.SearchModeTrigram).
				// The team searches and filters the list rather than reading
				// it to its end, so the list counts its first 10,000 readers
				// and no more, and a search narrows it to an exact count.
				CountLimit(10_000).
				// The team reads a long list at a time, and jumps to its first
				// or last page.
				ExtremePaginationLinks().
				Paginated(25, 50, 100).
				DefaultPaginationPageOption(50).
				LazyLoaded()
		}).
		// The mailing list as a workbook, for the newsletter's mailing
		// service and its sponsors' reports, or as a CSV file. A workbook
		// can't stream, so the list opens again and the file arrives as a
		// notification. A sponsor's report shows who reads the edition, and
		// not how to write to them.
		Export(func(s *models.Subscriber) *export.Exporter {
			return export.New(
				export.NewColumn(&s.Email).Label(newsroom.Words.Label("subscribers.email")).StateOptionsFunc(func(_ context.Context, s *models.Subscriber, options SubscriberExportOptions) any {
					if options.MaskAddresses {
						return masked(s.Email)
					}
					return s.Email
				}),
			).Formats(xlsx.Workbook{}, export.CSV{}).Options(func(in *SubscriberExportOptions) []form.Component {
				return []form.Component{
					form.NewToggle(&in.MaskAddresses).
						Label(newsroom.Words.Label("subscribers.mask")).
						HelperText(newsroom.Words.Label("subscribers.mask_help")),
				}
			})
		}).
		// The sign-up sheets of the meetups and the lists of partner
		// newsletters. A reader already on the list keeps their address and
		// gets their name and editions updated, and a sheet without their
		// last name keeps the one on the list; a new one starts the double
		// opt-in, and gets its email when the team asks for it, as a
		// partner's list may have confirmed its readers already. A sheet's
		// English headers map in every language of the panel.
		ImportWithExtra(func(s *models.Subscriber, in *SubscriberInput) *imports.Importer {
			return imports.New(
				imports.NewColumn(&s.Email).Label(newsroom.Words.Label("subscribers.email")).RequiredMapping().Guess("E-mail", "Email address").Example("ann@example.com"),
				imports.NewColumn(&s.FirstName).Label(newsroom.Words.Label("subscribers.first_name")).RequiredMapping().Guess("First name").Example("Ann"),
				imports.NewColumn(&s.LastName).Label(newsroom.Words.Label("subscribers.last_name")).IgnoreBlankState().Guess("Last name").Example("Lee"),
				imports.NewColumn(&s.Interests).Label(newsroom.Words.Label("subscribers.editions")).Guess("Editions").Example("weekly, events"),
				imports.NewColumn(&s.Locale).Label(newsroom.Words.Label("subscribers.language")).Guess("Language").Example("en"),
			).
				ResolveRecord(&s.Email).
				FillOnCreate(&s.Source, "import").
				FillOnCreate(&s.Status, models.SubscriberStatusPending).
				FillOnCreateFunc(&in.SendConfirmation, func(options SubscriberImportOptions) bool { return options.SendConfirmation }).
				Options(func(in *SubscriberImportOptions) []form.Component {
					return []form.Component{
						form.NewToggle(&in.SendConfirmation).
							Label(newsroom.Words.Label("subscribers.send_the_confirmation")).
							HelperText(newsroom.Words.Label("subscribers.send_the_confirmation_help")),
					}
				})
		}).
		// The team reminds the readers who never confirmed their address,
		// beside the sign-up sheets' import.
		IndexHeaderActions(action.NewResourceAction(RemindPendingReaders{}), action.NewImportAction()).
		// A sponsor's report holds the readers who opted into its edition,
		// which the team selects, emails and exports, and a partner's closed list
		// is unsubscribed whole.
		ToolbarActions(action.NewExportBulkAction(), action.NewBulkAction(UnsubscribeSelected{}), action.NewBulkCollectionAction(EmailSelectedSubscribers{}), action.NewDeleteBulkAction())
}

// Such as m•••@example.com.
func masked(email string) string {
	name, domain, _ := strings.Cut(email, "@")
	_, first := utf8.DecodeRuneInString(name)

	return name[:first] + "•••@" + domain
}

// mailConfirmation queues the email with the link that confirms a pending reader's address, as the website sends it.
func mailConfirmation(ctx context.Context, subscriber *models.Subscriber) error {
	link, err := urls.SignedRoute(ctx, "subscriptions.confirm", subscriber.ID)
	if err != nil {
		return err
	}

	return mail.To(mail.Addr(subscriber.Email)).Queue(ctx, mail.Message{
		Subject: "Confirm your subscription to The Forge",
		Text:    fmt.Sprintf("Hi %s,\n\nPlease confirm that you want The Forge's newsletter at this address:\n\n%s\n\nIf you didn't sign up for it, ignore this email and you won't get the newsletter.", subscriber.FirstName, link),
	})
}

// RemindPendingReaders mails the link that confirms their address again to
// every reader of the title who hasn't opened the first. A list of a big
// title takes longer than a request, so it runs on the mail queue's worker,
// and one reminder at a time, so that no reader gets the link twice.
type RemindPendingReaders struct{}

// Definition queues the reminder on the mail queue, one at a time.
func (RemindPendingReaders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label(newsroom.Words.Label("subscribers.remind_pending_readers")).
		Icon(schema.IconMailCheck).
		RequiresConfirmation().
		ModalDescription("Each reader who hasn't confirmed their address gets the link again.").
		Queue("mail").
		WithoutOverlapping()
}

// Authorize admits the staff who add readers.
func (RemindPendingReaders) Authorize(ctx context.Context, user *models.User) error {
	return policies.ManageSubscribers()(ctx, user)
}

// Handle mails each pending reader of the title and says how many it reminded.
func (RemindPendingReaders) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	publication, _ := tenancy.Key[int64](ctx)
	pending, err := model.Query[models.Subscriber]().
		WhereEq("publication_id", publication).
		WhereEq("status", models.SubscriberStatusPending).
		Get(ctx)
	if err != nil {
		return nil, err
	}
	for i := range pending {
		if err := mailConfirmation(ctx, &pending[i]); err != nil {
			return nil, err
		}
	}
	if len(pending) == 1 {
		return action.Success("One pending reader was reminded."), nil
	}

	return action.Success(fmt.Sprintf("%d pending readers were reminded.", len(pending))), nil
}

func sendConfirmation(ctx context.Context, subscriber *models.Subscriber) error {
	if subscriber.Status != models.SubscriberStatusPending || !form.Extra[SubscriberInput](ctx).SendConfirmation {
		return nil
	}
	if err := mailConfirmation(ctx, subscriber); err != nil {
		return err
	}

	return halogen.NewNotification(newsroom.Words.Label("subscribers.confirmation_sent")).
		MarkdownBody(fmt.Sprintf("The link in it confirms **%s**.", subscriber.Email)).
		Status(schema.StatusInfo).
		Color(schema.ColorInfo).
		Send(ctx)
}

// UnsubscribeSelected stops sending the newsletter to the selected readers,
// such as those who asked support to, or every reader of a list that a
// partner closed. It runs on the queue, a chunk of readers at a time, each
// of which the policy checks again, so the editor can select the whole list
// and cancel it as it goes.
type UnsubscribeSelected struct{}

// Definition asks the editor to confirm, and offers the readers who still
// get the newsletter.
func (UnsubscribeSelected) Definition(d *action.Definition[models.Subscriber, struct{}]) *action.Definition[models.Subscriber, struct{}] {
	return d.Label("Unsubscribe").
		RequiresConfirmation().
		VisibleFunc(func(s *models.Subscriber) bool { return s.Status != models.SubscriberStatusUnsubscribed }).
		Queued()
}

// Authorize lets whoever may change a reader unsubscribe them.
func (UnsubscribeSelected) Authorize(ctx context.Context, user *models.User, subscriber *models.Subscriber) error {
	return policies.ManageSubscriber(subscriber)(ctx, user)
}

// Handle unsubscribes the reader.
func (UnsubscribeSelected) Handle(ctx context.Context, subscriber *models.Subscriber, _ *models.User, _ struct{}) error {
	return model.Update(ctx, subscriber, db.Values{"status": models.SubscriberStatusUnsubscribed})
}

// In the order of the double opt-in.
var subscriberStatuses = []form.SelectOption{
	form.Option(string(models.SubscriberStatusPending), models.Records.Label("subscribers.statuses.pending")),
	form.Option(string(models.SubscriberStatusSubscribed), models.Records.Label("subscribers.statuses.subscribed")),
	form.Option(string(models.SubscriberStatusUnsubscribed), models.Records.Label("subscribers.statuses.unsubscribed")),
	form.Option(string(models.SubscriberStatusBounced), models.Records.Label("subscribers.statuses.bounced")),
}

var locales = []form.SelectOption{languageOption("en"), languageOption("vi")}

func editions() []form.SelectOption {
	options := make([]form.SelectOption, len(models.Editions))
	for i, edition := range models.Editions {
		options[i] = form.Option(edition.Key, edition.Label)
	}

	return options
}

// The key of an edition that the newsletter no longer has.
func edition(key string) string {
	for _, edition := range models.Editions {
		if edition.Key == key {
			return edition.Label
		}
	}

	return key
}

func statusColors() []schema.ValueColor {
	return []schema.ValueColor{
		table.ValueColor(models.SubscriberStatusPending, schema.ColorWarning),
		table.ValueColor(models.SubscriberStatusSubscribed, schema.ColorSuccess),
		table.ValueColor(models.SubscriberStatusBounced, schema.ColorDanger),
	}
}

func statusLabels() []i18n.ValueLabel {
	labels := make([]i18n.ValueLabel, len(subscriberStatuses))
	for i, status := range subscriberStatuses {
		labels[i] = table.ValueLabel(status.Value, status.Label)
	}

	return labels
}
