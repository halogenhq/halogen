package webhooks

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"time"
	"uuid"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// DeliveryStatus is what happened to a delivery.
type DeliveryStatus string

// The states of a delivery.
const (
	// DeliveryPending waits for its first try or for the next one.
	DeliveryPending   DeliveryStatus = "pending"
	DeliveryDelivered DeliveryStatus = "delivered"
	// DeliveryFailed is a delivery whose last try failed.
	DeliveryFailed DeliveryStatus = "failed"
)

var deliveryStatuses = []DeliveryStatus{DeliveryPending, DeliveryDelivered, DeliveryFailed}

// Label returns the state's label.
func (s DeliveryStatus) Label() string {
	return map[DeliveryStatus]string{DeliveryPending: "Pending", DeliveryDelivered: "Delivered", DeliveryFailed: "Failed"}[s]
}

// Color returns the color of the state's badge.
func (s DeliveryStatus) Color() schema.Color {
	return map[DeliveryStatus]schema.Color{
		DeliveryPending: schema.ColorInfo, DeliveryDelivered: schema.ColorSuccess, DeliveryFailed: schema.ColorDanger,
	}[s]
}

// Body is a delivery's body as it was signed, which encodes as the JSON that
// it holds, so that the page indents it.
type Body string

// MarshalJSON returns the body itself, or its text when it isn't JSON.
func (b Body) MarshalJSON() ([]byte, error) {
	if jsontext.Value(b).IsValid() {
		return []byte(b), nil
	}

	return json.Marshal(string(b))
}

// Delivery is an event that was sent to a webhook.
type Delivery struct {
	model.Model

	// ID is what the Webhook-Id header holds.
	ID             uuid.UUID      `json:"id"`
	EndpointID     int64          `json:"endpoint_id"`
	Event          string         `json:"event"`
	Payload        Body           `json:"payload"`
	Status         DeliveryStatus `json:"status"`
	Attempts       int64          `json:"attempts"`
	ResponseStatus *int32         `json:"response_status"`
	CreatedAt      time.Time      `json:"created_at"`
	FinishedAt     *time.Time     `json:"finished_at"`

	Endpoint *Endpoint `json:"endpoint,omitzero" model:"belongs_to"`
	// Tries are the calls of the webhook's address.
	Tries []DeliveryAttempt `json:"tries,omitzero" model:"has_many"`
}

// TableName returns the plugin's table of deliveries.
func (Delivery) TableName() string { return "halogen_webhook_deliveries" }

// DeliveryAttempt is one try of a delivery, with the start of the answer.
type DeliveryAttempt struct {
	ID             int64     `json:"id"`
	DeliveryID     uuid.UUID `json:"delivery_id"`
	Number         int64     `json:"number"`
	ResponseStatus *int32    `json:"response_status"`
	ResponseBody   *string   `json:"response_body"`
	Error          *string   `json:"error"`
	DurationMS     int64     `json:"duration_ms" db:"duration_ms"`
	CreatedAt      time.Time `json:"created_at"`
}

// TableName returns the plugin's table of tries.
func (DeliveryAttempt) TableName() string { return "halogen_webhook_attempts" }

func store(ctx context.Context, endpoint *Endpoint, event, body string) (Delivery, error) {
	delivery := Delivery{EndpointID: endpoint.ID, Event: event, Payload: Body(body), Status: DeliveryPending, CreatedAt: date.Now(ctx)}
	err := model.Create(ctx, &delivery)

	return delivery, err
}

func (p *Plugin[U]) deliveriesResource() *halogen.Resource[Delivery, U] {
	return halogen.For[U]().NewResource[Delivery]().
		Slug("webhook-deliveries").
		ModelLabel("delivery").
		PluralModelLabel("deliveries").
		NavigationLabel("Deliveries").
		NavigationIcon(schema.IconSend).
		NavigationSort(8).
		RecordTitleFunc(func(ctx context.Context, d *Delivery) string {
			if label := p.settings.labelOf(ctx, d.Event); label != "" {
				return label
			}

			return d.Event
		}).
		WithoutTenantScope().
		WithoutCreatePage().
		WithoutEditPage().
		Policy(callPolicy[Delivery](p.viewCalls)).
		// What a call carries is a customer's as often as not, so no model reads it.
		AI(func(*Delivery) *ai.Access { return ai.NewAccess() }).
		QueryFunc(func(ctx context.Context, query *model.Builder[Delivery], _ *U) (*model.Builder[Delivery], error) {
			return query.HasWhere("endpoint", func(endpoints *model.Builder[Endpoint]) *model.Builder[Endpoint] {
				return ownEndpoints(ctx, endpoints)
			}), nil
		}).
		Table(func(d *Delivery) *table.Table {
			return table.New(
				p.eventColumn(d),
				table.NewTextColumn(&d.Endpoint.Name).Label("Webhook"),
				statusColumn(d),
				table.NewTextColumn(&d.ResponseStatus).Label("Answer").Placeholder("None"),
				table.NewTextColumn(&d.Attempts).Label("Attempts"),
				table.NewTextColumn(&d.CreatedAt).Label("Time").Since().DateTimeTooltip().Sortable(),
			).
				Filters(
					table.NewRelationshipSelectFilter(&d.Endpoint, &d.Endpoint.Name).Label("Webhook"),
					table.NewSelectFilter(&d.Event).Label("Event").OptionsFunc(func(ctx context.Context, _ *U) ([]schema.SelectOption, error) {
						options := make([]schema.SelectOption, 0, len(p.settings.events)+1)
						for _, event := range p.settings.events {
							options = append(options, schema.SelectOption{Value: event.name, Label: p.settings.labelOf(ctx, event.name)})
						}

						return append(options, schema.SelectOption{Value: ping, Label: p.settings.labelOf(ctx, ping)}), nil
					}),
					table.NewSelectFilter(&d.Status).Label("Status").EnumOptions(deliveryStatuses...),
					table.NewDateFilter(&d.CreatedAt).Label("Time"),
				).
				SearchFunc(func(_ context.Context, query *model.Builder[Delivery], _ *U, search string) (*model.Builder[Delivery], error) {
					// Text that isn't an ID finds nothing.
					id, err := uuid.Parse(search)
					if err != nil {
						id = uuid.Nil()
					}

					return query.WhereEq("id", id), nil
				}).
				SearchPlaceholder("Search by delivery ID").
				DefaultSort(&d.CreatedAt, table.SortDirectionDesc).
				Poll(10*time.Second).
				EmptyStateHeading("No deliveries").
				EmptyStateDescription("An event that a webhook asked for shows here once it happens.").
				EmptyStateIcon(schema.IconSend).
				Paginated(25, 50, 100)
		}).
		Infolist(func(d *Delivery) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&d.Event).Label("Event"),
				entries.NewTextEntry(&d.Endpoint.Name).Label("Webhook"),
				entries.NewTextEntry(&d.Status).
					Label("Status").
					Badge().
					EnumLabels(deliveryStatuses...).
					EnumColors(deliveryStatuses...),
				entries.NewTextEntry(&d.CreatedAt).Label("Time").DateTime(),
				entries.NewTextEntry(&d.ID).Label("Delivery ID").Copyable(),
				entries.NewCodeEntry(&d.Payload).Label("Body").Language(schema.LanguageJSON).Copyable().ColumnSpanFull(),
				entries.NewRelationshipRepeatableEntry(&d.Tries).
					Label("Attempts").
					Placeholder("None yet").
					Schema(func(a *DeliveryAttempt) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&a.Number),
							entries.NewTextEntry(&a.CreatedAt).DateTime(),
							entries.NewTextEntry(&a.DurationMS).Suffix(" ms"),
							entries.NewTextEntry(&a.ResponseStatus).Placeholder("None"),
							entries.NewTextEntry(&a.Error).Placeholder("None"),
							entries.NewTextEntry(&a.ResponseBody).Placeholder("Empty"),
						}
					}).
					Table(
						entries.NewTableColumn("Attempt"),
						entries.NewTableColumn("Time"),
						entries.NewTableColumn("Duration"),
						entries.NewTableColumn("Answer"),
						entries.NewTableColumn("Error"),
						entries.NewTableColumn("Start of the answer"),
					).
					ColumnSpanFull(),
			)
		}).
		RecordActions(action.NewViewAction(), action.NewRecordAction(SendAgain[U]{})).
		ViewHeaderActions(action.NewRecordAction(SendAgain[U]{})).
		ToolbarActions(action.NewBulkAction(SendSelectedAgain[U]{}))
}

func (p *Plugin[U]) deliveriesRelationManager(deliveries *halogen.Resource[Delivery, U]) *halogen.RelationManager[Endpoint, Delivery, U] {
	return halogen.For[U]().NewRelationManager(func(e *Endpoint) *[]Delivery { return &e.Deliveries }).
		Title("Deliveries").
		Table(func(d *Delivery) *table.Table {
			return table.New(
				p.eventColumn(d),
				statusColumn(d),
				table.NewTextColumn(&d.ResponseStatus).Label("Answer").Placeholder("None"),
				table.NewTextColumn(&d.Attempts).Label("Attempts"),
				table.NewTextColumn(&d.CreatedAt).Label("Time").Since().DateTimeTooltip().Sortable(),
			).
				Filters(table.NewSelectFilter(&d.Status).Label("Status").EnumOptions(deliveryStatuses...)).
				RecordURLFunc(deliveries.ViewURL).
				DefaultSort(&d.CreatedAt, table.SortDirectionDesc).
				Poll(10 * time.Second).
				EmptyStateHeading("No deliveries").
				EmptyStateDescription("Send a test, or wait for one of its events.").
				EmptyStateIcon(schema.IconSend)
		}).
		RecordActions(action.NewRecordAction(SendAgain[U]{}))
}

func (p *Plugin[U]) eventColumn(d *Delivery) *table.TextColumn {
	return table.NewTextColumn(&d.Event).Label("Event").DescriptionFunc(func(ctx context.Context, d *Delivery) string {
		return p.settings.labelOf(ctx, d.Event)
	})
}

func statusColumn(d *Delivery) *table.TextColumn {
	return table.NewTextColumn(&d.Status).
		Label("Status").
		Badge().
		EnumLabels(deliveryStatuses...).
		EnumColors(deliveryStatuses...)
}

// Reports whether a job was queued, and its error when it wasn't.
func queued(ctx context.Context, err error) bool {
	if err != nil {
		laravel.Report(ctx, err)
	}

	return err == nil
}

func sendAgain(ctx context.Context, delivery *Delivery) error {
	endpoint, err := model.Find[Endpoint](ctx, delivery.EndpointID)
	if err != nil {
		return err
	}
	settings, err := installedIn(ctx).of(endpoint.tenant())
	if err != nil {
		return err
	}
	before := outcome{delivery.Status, delivery.FinishedAt}
	if err := model.Update(ctx, delivery, db.Values{"status": DeliveryPending, "finished_at": nil}); err != nil {
		return err
	}

	return queueCall(ctx, &endpoint, delivery, calls{settings.tries, true}, before)
}

// SendAgain sends a delivery again, with the same body and the same ID.
type SendAgain[U User] struct{}

// Definition labels the action.
func (SendAgain[U]) Definition(d *action.Definition[Delivery, struct{}]) *action.Definition[Delivery, struct{}] {
	return d.Label("Send again").
		Icon(schema.IconRotateCcw).
		RequiresConfirmation().
		ModalDescription("The body and the ID stay the same, so the receiver can tell that it has seen it.").
		// In a transaction, Laravel queues the call after the commit, too late to say that it couldn't.
		WithoutDatabaseTransactions()
}

// Authorize lets the users who change the webhooks send the delivery.
func (SendAgain[U]) Authorize(ctx context.Context, user *U, _ *Delivery) error {
	return Manage[U]()(ctx, user)
}

// Handle queues the call.
func (SendAgain[U]) Handle(ctx context.Context, delivery *Delivery, _ *U, _ struct{}) (*action.Result, error) {
	if !queued(ctx, sendAgain(ctx, delivery)) {
		return action.Danger(lang.Get(ctx, "It wasn't queued. The log has the error.")), nil
	}

	return action.Success(lang.Get(ctx, "It is on its way again.")), nil
}

// SendSelectedAgain sends the selected deliveries again, as after a receiver
// was down.
type SendSelectedAgain[U User] struct{}

// Definition labels the action.
func (SendSelectedAgain[U]) Definition(d *action.Definition[Delivery, struct{}]) *action.Definition[Delivery, struct{}] {
	return d.Label("Send again").
		Icon(schema.IconRotateCcw).
		RequiresConfirmation().
		ModalDescription("Each body and its ID stay the same, so the receiver can tell what it has seen.").
		WithoutDatabaseTransactions()
}

// Authorize lets the users who change the webhooks send the deliveries.
func (SendSelectedAgain[U]) Authorize(ctx context.Context, user *U, _ *Delivery) error {
	return Manage[U]()(ctx, user)
}

// Handle queues one call. One that can't be queued leaves the others to
// theirs.
func (SendSelectedAgain[U]) Handle(ctx context.Context, delivery *Delivery, _ *U, _ struct{}) error {
	if !queued(ctx, sendAgain(ctx, delivery)) {
		return action.Fail(lang.Get(ctx, "It wasn't queued. The log has the error."))
	}

	return nil
}
