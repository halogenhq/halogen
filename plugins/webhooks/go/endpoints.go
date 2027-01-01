package webhooks

import (
	"context"
	"errors"
	"slices"
	"strconv"
	"time"

	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/str"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/publicnetwork"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/tenancy"
)

// Endpoint is an address that receives the events that it names, for the
// tenant that it belongs to.
type Endpoint struct {
	model.Model

	ID int64 `json:"id"`
	// Tenant is the tenant's model and key, as Publication:3, or nil in a
	// panel without tenants.
	Tenant *string                 `json:"tenant"`
	Name   string                  `json:"name"`
	URL    string                  `json:"url"`
	Events db.JSON[[]string]       `json:"events"`
	Secret crypt.Encrypted[string] `json:"-"`
	// IsActive is whether the webhook is sent to.
	IsActive bool `json:"is_active"`
	// Failures is how many deliveries in a row failed.
	Failures int64 `json:"failures"`
	// FailingSince is when the first of them failed.
	FailingSince *time.Time `json:"failing_since"`
	// DisabledAt is when the plugin turned the webhook off, or nil when a
	// user did.
	DisabledAt *time.Time `json:"disabled_at"`
	CreatedAt  time.Time  `json:"created_at"`
	UpdatedAt  time.Time  `json:"updated_at"`

	Deliveries             []Delivery `json:"deliveries,omitzero" model:"has_many"`
	DeliveriesMaxCreatedAt *time.Time `json:"deliveries_max_created_at,omitzero" model:"max=deliveries.created_at"`
	// EventNames are the events that the form offers.
	EventNames []string `json:"event_names" db:"-"`
}

// TableName returns the plugin's table of webhooks.
func (Endpoint) TableName() string { return "halogen_webhook_endpoints" }

// Status returns whether the webhook is sent to.
func (e *Endpoint) Status() EndpointStatus {
	switch {
	case e.IsActive:
		return EndpointOn
	case e.DisabledAt == nil:
		return EndpointOff
	}

	return EndpointFailing
}

func (e *Endpoint) tenant() string {
	if e.Tenant == nil {
		return ""
	}

	return *e.Tenant
}

// The webhooks of tenant, or those of no tenant.
func endpointsOf(query *model.Builder[Endpoint], tenant string) *model.Builder[Endpoint] {
	if tenant == "" {
		return query.WhereNull("tenant")
	}

	return query.WhereEq("tenant", tenant)
}

func ownEndpoints(ctx context.Context, query *model.Builder[Endpoint]) *model.Builder[Endpoint] {
	tenant, _ := tenancy.ID(ctx)

	return endpointsOf(query, tenant)
}

// EndpointStatus is whether a webhook is sent to.
type EndpointStatus string

// The states of a webhook.
const (
	EndpointOn  EndpointStatus = "on"
	EndpointOff EndpointStatus = "off"
	// EndpointFailing is off since its deliveries kept failing.
	EndpointFailing EndpointStatus = "failing"
)

var endpointStatuses = []EndpointStatus{EndpointOn, EndpointOff, EndpointFailing}

// Label returns the state's label.
func (s EndpointStatus) Label() string {
	return map[EndpointStatus]string{EndpointOn: "On", EndpointOff: "Off", EndpointFailing: "Off after failures"}[s]
}

// Color returns the color of the state's badge.
func (s EndpointStatus) Color() schema.Color {
	return map[EndpointStatus]schema.Color{
		EndpointOn: schema.ColorSuccess, EndpointOff: schema.ColorGray, EndpointFailing: schema.ColorDanger,
	}[s]
}

// The events that the application declares, as the webhook's form offers them.
type endpointEvents struct{ settings *settings }

func (endpointEvents) Load(_ context.Context, endpoints []*Endpoint) ([][]string, error) {
	events := make([][]string, len(endpoints))
	for i, endpoint := range endpoints {
		events[i] = endpoint.Events.V
	}

	return events, nil
}

func (e endpointEvents) Options(ctx context.Context, endpoint *Endpoint) (schema.CheckboxListOptions, error) {
	var options schema.CheckboxListOptions
	for _, event := range e.settings.events {
		options.Options = append(options.Options, schema.SelectOption{
			Value: event.name, Label: i18n.LabelOf(event.label).Message(ctx), Description: new(event.name),
		})
	}
	if endpoint == nil {
		return options, nil
	}
	// An event that the application no longer declares stays listed while the webhook holds it.
	for _, name := range endpoint.Events.V {
		if !e.settings.declares(name) {
			options.Options = append(options.Options, schema.SelectOption{Value: name, Label: name})
		}
	}

	return options, nil
}

func (endpointEvents) Save(ctx context.Context, endpoint *Endpoint, value []string, _ *form.Save) (*form.Change, error) {
	stored := endpoint.Events.V
	if slices.Equal(stored, value) {
		return nil, nil
	}
	if err := model.Update(ctx, endpoint, db.Values{"events": db.NewJSON(value)}); err != nil {
		return nil, err
	}

	return &form.Change{Old: stored, New: value}, nil
}

func (p *Plugin[U]) checkURL(ctx context.Context, data *form.FormData[Endpoint]) error {
	address, _ := data.Get(&data.Record().URL)
	problem := publicnetwork.Check(address, p.settings.privateHosts...)
	if problem == nil {
		return nil
	}
	message := lang.Get(ctx, "The address isn't a valid URL.")
	switch {
	case errors.Is(problem, publicnetwork.ErrNotHTTPS):
		message = lang.Get(ctx, "The address must start with https://.")
	case errors.Is(problem, publicnetwork.ErrUserInfo):
		message = lang.Get(ctx, "The address can't hold a user name or a password.")
	case errors.Is(problem, publicnetwork.ErrNotPublic):
		message = lang.Get(ctx, "The address is a private one. Your application can allow its host.")
	}
	var invalid validation.Errors
	invalid.Add("url", message)

	return &web.InputError{Fields: invalid}
}

func (p *Plugin[U]) endpointsResource(deliveries *halogen.Resource[Delivery, U]) *halogen.Resource[Endpoint, U] {
	return halogen.For[U]().NewResource[Endpoint]().
		Slug("webhooks").
		ModelLabel("webhook").
		PluralModelLabel("webhooks").
		NavigationLabel("Webhooks").
		NavigationIcon(schema.IconWebhook).
		NavigationSort(7).
		NavigationBadgeFunc(failingBadge[U]).
		RecordTitleAttribute(func(e *Endpoint) *string { return &e.Name }).
		WithoutTenantScope().
		Policy(policy[U]()).
		QueryFunc(func(ctx context.Context, query *model.Builder[Endpoint], _ *U) (*model.Builder[Endpoint], error) {
			return ownEndpoints(ctx, query), nil
		}).
		Form(func(e *Endpoint) *form.Form {
			return form.New(
				form.NewTextInput(&e.Name).Label("Name").Required().MaxLength(255),
				form.NewTextInput(&e.URL).
					Label("Address").
					URL().
					Required().
					MaxLength(2048).
					Placeholder("https://example.com/webhooks"),
				form.NewRelatedCheckboxList[Endpoint](&e.EventNames, endpointEvents{&p.settings}).
					Label("Events").
					Required().
					BulkToggleable().
					ColumnSpanFull(),
				form.NewToggle(&e.IsActive).
					Label("On").
					Default(true).
					HelperText("While it's off, its events aren't kept and aren't sent later."),
			)
		}).
		Table(func(e *Endpoint) *table.Table {
			return table.New(
				table.NewTextColumn(&e.Name).Label("Name").Searchable().Sortable(),
				table.NewTextColumn(&e.URL).Label("Address").Searchable(),
				table.NewTextColumn(&e.Events).Label("Events").Badge().List().LimitList(3),
				table.NewComputedTextColumn("status", statusOf).
					Label("Status").
					Badge().
					EnumLabels(endpointStatuses...).
					EnumColors(endpointStatuses...),
				table.NewMaxTextColumn(&e.Deliveries, func(d *Delivery) *time.Time { return &d.CreatedAt }).
					Label("Last delivery").
					Since().
					Placeholder("None yet"),
			).
				Filters(table.NewTernaryFilter(&e.IsActive).Label("On")).
				DefaultSort(&e.Name, table.SortDirectionAsc).
				EmptyStateHeading("No webhooks").
				EmptyStateDescription("Add one to tell another system when something happens here.").
				EmptyStateIcon(schema.IconWebhook)
		}).
		Infolist(func(e *Endpoint) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&e.Name).Label("Name"),
				entries.NewTextEntry(&e.URL).Label("Address").Copyable(),
				entries.NewComputedTextEntry("status", statusOf).
					Label("Status").
					Badge().
					EnumLabels(endpointStatuses...).
					EnumColors(endpointStatuses...),
				entries.NewTextEntry(&e.Events).Label("Events").Badge(),
			)
		}).
		RecordActions(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()).
		ViewHeaderActions(
			action.NewRecordAction(SendTest[U]{}),
			action.NewRecordAction(ShowSecret[U]{}),
			action.NewRecordAction(ChangeSecret[U]{}),
			action.NewEditAction(),
			action.NewDeleteAction(),
		).
		RelationManagers(p.deliveriesRelationManager(deliveries)).
		RecordHeadingFunc(endpointHeading[U]).
		MutateBeforeCreate(p.checkURL).
		MutateBeforeSave(func(ctx context.Context, data *form.FormData[Endpoint], _ *Endpoint) error {
			return p.checkURL(ctx, data)
		}).
		CreateRecordFunc(func(ctx context.Context, endpoint *Endpoint) (*Endpoint, error) {
			if tenant, ok := tenancy.ID(ctx); ok {
				endpoint.Tenant = &tenant
			}
			endpoint.Events = db.NewJSON([]string{})
			endpoint.Secret = crypt.NewEncrypted(newSecret())

			return endpoint, model.Create(ctx, endpoint)
		}).
		AfterSave(clearFailures).
		CreatePageRedirectFunc(func(*Endpoint) halogen.RedirectPage { return halogen.RedirectPageView })
}

func statusOf(_ context.Context, e *Endpoint) EndpointStatus { return e.Status() }

// Who turns the webhook on again starts its count of failures afresh.
func clearFailures(ctx context.Context, endpoint *Endpoint) error {
	if !endpoint.IsActive || endpoint.DisabledAt == nil {
		return nil
	}

	return model.Update(ctx, endpoint, db.Values{"failures": 0, "failing_since": nil, "disabled_at": nil})
}

func failingBadge[U User](ctx context.Context, _ *U) (*schema.NavigationBadge, error) {
	count, err := ownEndpoints(ctx, model.Query[Endpoint]()).WhereEq("is_active", false).WhereNotNull("disabled_at").Count(ctx)
	if err != nil || count == 0 {
		return nil, err
	}

	return &schema.NavigationBadge{Label: strconv.Itoa(count), Color: schema.ColorDanger}, nil
}

func endpointHeading[U User](ctx context.Context, operation schema.Operation, _ *U, endpoint *Endpoint) (schema.PageHeading, error) {
	if operation != schema.OperationView || endpoint.Status() != EndpointFailing {
		return schema.PageHeading{}, nil
	}

	return schema.PageHeading{Subheading: new(lang.Get(ctx,
		"Turned off :when, after :count deliveries in a row failed. Its events aren't kept while it's off.",
		"when", date.ForHumans(ctx, *endpoint.DisabledAt), "count", endpoint.Failures,
	))}, nil
}

func newSecret() string { return str.Random(40) }

func secretToast(ctx context.Context, endpoint *Endpoint) *action.Result {
	return action.Notify(halogen.NewNotification(lang.Get(ctx, "The secret of :name", "name", endpoint.Name)).
		Status(schema.StatusInfo).
		Body(endpoint.Secret.Value).
		Persistent())
}

// ShowSecret shows the secret that signs what is sent, once the user confirms
// their password.
type ShowSecret[U User] struct{}

// Definition labels the action.
func (ShowSecret[U]) Definition(d *action.Definition[Endpoint, struct{}]) *action.Definition[Endpoint, struct{}] {
	return d.Label("Show secret").Icon(schema.IconKey).RequiresPasswordConfirmation()
}

// Authorize lets the users who change the webhooks read the secret.
func (ShowSecret[U]) Authorize(ctx context.Context, user *U, _ *Endpoint) error {
	return Manage[U]()(ctx, user)
}

// Handle shows the secret in the toast, since a modal's values load before
// the user confirms the password.
func (ShowSecret[U]) Handle(ctx context.Context, endpoint *Endpoint, _ *U, _ struct{}) (*action.Result, error) {
	return secretToast(ctx, endpoint), nil
}

// ChangeSecret gives the webhook another secret and shows it.
type ChangeSecret[U User] struct{}

// Definition labels the action.
func (ChangeSecret[U]) Definition(d *action.Definition[Endpoint, struct{}]) *action.Definition[Endpoint, struct{}] {
	return d.Label("Change secret").
		Icon(schema.IconRefreshCw).
		Destructive().
		RequiresConfirmation().
		RequiresPasswordConfirmation().
		ModalDescription("The receiver refuses what is sent until it has the secret that you get here.")
}

// Authorize lets the users who change the webhooks change the secret.
func (ChangeSecret[U]) Authorize(ctx context.Context, user *U, _ *Endpoint) error {
	return Manage[U]()(ctx, user)
}

// Handle stores the secret, and says so in the activity log without it.
func (ChangeSecret[U]) Handle(ctx context.Context, endpoint *Endpoint, _ *U, _ struct{}) (*action.Result, error) {
	old, secret := endpoint.Secret.Value, newSecret()
	if err := model.Update(ctx, endpoint, db.Values{"secret": secret}); err != nil {
		return nil, err
	}
	if err := action.Changed(ctx, action.NewChange("secret", "Secret", old, secret).Secret()); err != nil {
		return nil, err
	}

	return secretToast(ctx, endpoint), nil
}

// SendTest sends a ping to the webhook, on or off.
type SendTest[U User] struct{}

// Definition labels the action.
func (SendTest[U]) Definition(d *action.Definition[Endpoint, struct{}]) *action.Definition[Endpoint, struct{}] {
	return d.Label("Send test").
		Icon(schema.IconSend).
		// In a transaction, Laravel queues the call after the commit, too late to say that it couldn't.
		WithoutDatabaseTransactions()
}

// Authorize lets the users who change the webhooks send a test.
func (SendTest[U]) Authorize(ctx context.Context, user *U, _ *Endpoint) error {
	return Manage[U]()(ctx, user)
}

// Handle queues the test, which is tried once.
func (SendTest[U]) Handle(ctx context.Context, endpoint *Endpoint, _ *U, _ struct{}) (*action.Result, error) {
	body, err := bodyOf(ctx, ping, struct{}{})
	if err != nil {
		return nil, err
	}
	delivery, err := store(ctx, endpoint, ping, body)
	if err != nil {
		return nil, err
	}
	if !queued(ctx, queueCall(ctx, endpoint, &delivery, calls{tries: 1, isAsked: true}, unsent(ctx))) {
		return action.Danger(lang.Get(ctx, "The test wasn't queued. The log has the error.")), nil
	}

	return action.Success(lang.Get(ctx, "The test is on its way. Its answer shows below.")), nil
}
