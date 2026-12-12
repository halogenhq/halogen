package admin

import (
	"strings"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// Subscribers is each title's newsletter readers, whom the community team
// looks up for support and adds one after another from support requests, so
// a create returns to the list. Its writes skip the panel's transaction,
// since the double opt-in mail that a create sends mustn't wait on one.
func Subscribers() *halogen.Resource[models.Subscriber, models.User] {
	return halogen.NewResource[models.Subscriber, models.User]().
		TenantOwnershipRelationship(func(s *models.Subscriber) *int64 { return &s.PublicationID }).
		WithoutDatabaseTransactions().
		RecordTitleAttribute(func(s *models.Subscriber) *string { return &s.Email }).
		Policy(halogen.Policy[models.Subscriber, models.User]{
			ViewAny: policies.ManageSubscribers,
			Create:  policies.ManageSubscribers,
			View:    policies.ViewSubscriber,
			Update:  policies.ManageSubscriber,
			Delete:  policies.ManageSubscriber,
		}).
		CreatePageRedirectFunc(func(*models.Subscriber) halogen.RedirectPage { return halogen.RedirectPageIndex }).
		Form(func(s *models.Subscriber) *form.Form {
			return form.New(
				// Addresses are stored lowercased, so that a reader can't
				// subscribe twice in two cases.
				form.NewTextInput(&s.Email).
					Email().
					Required().
					MaxLength(255).
					Unique().
					Placeholder("reader@example.com").
					MutateDehydratedStateFunc(strings.ToLower).
					ColumnSpanFull(),
				form.NewTextInput(&s.FirstName).Required().MaxLength(100),
				form.NewTextInput(&s.LastName).MaxLength(100),
				form.NewSelect(&s.Status).Options(subscriberStatuses...).Required().Default(models.SubscriberStatusPending),
				form.NewRadio(&s.Locale).Label("Language").Options(locales...).Default("en").Inline(),
				form.NewCheckboxList(&s.Interests).Label("Editions").Options(editions()...).Columns(2).ColumnSpanFull(),
				form.NewHidden(&s.Source).Default("panel"),
			).Columns(2)
		}).
		Table(func(s *models.Subscriber) *table.Table {
			return table.New(
				table.NewTextColumn(&s.Email).Sortable().Searchable(),
				table.NewTextColumn(&s.FirstName).Label("Name").Sortable().Searchable(),
				table.NewTextColumn(&s.Status).Badge().Labels(statusLabels()...).Colors(
					table.ValueColor(models.SubscriberStatusPending, schema.ColorWarning),
					table.ValueColor(models.SubscriberStatusSubscribed, schema.ColorSuccess),
					table.ValueColor(models.SubscriberStatusBounced, schema.ColorDanger),
				),
				table.NewTextColumn(&s.CreatedAt).Label("Subscribed").Date().Sortable(),
			)
		})
}

// subscriberStatuses are the places of a reader in the double opt-in.
var subscriberStatuses = []schema.SelectOption{
	form.Option(string(models.SubscriberStatusPending), "Pending"),
	form.Option(string(models.SubscriberStatusSubscribed), "Subscribed"),
	form.Option(string(models.SubscriberStatusUnsubscribed), "Unsubscribed"),
	form.Option(string(models.SubscriberStatusBounced), "Bounced"),
}

// locales are the languages the newsletter is written in.
var locales = []schema.SelectOption{form.Option("en", "English"), form.Option("vi", "Vietnamese")}

// editions returns the newsletter's editions as options.
func editions() []schema.SelectOption {
	options := make([]schema.SelectOption, len(models.Editions))
	for i, edition := range models.Editions {
		options[i] = form.Option(edition.Key, edition.Label)
	}

	return options
}

// statusLabels returns the label of each reader's status, by its value.
func statusLabels() []schema.ValueLabel {
	labels := make([]schema.ValueLabel, len(subscriberStatuses))
	for i, status := range subscriberStatuses {
		labels[i] = table.ValueLabel(status.Value, status.Label)
	}

	return labels
}
