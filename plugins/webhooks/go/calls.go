package webhooks

import (
	"context"
	"encoding/json/v2"
	"errors"
	"slices"
	"strconv"
	"strings"
	"time"

	webhookclient "github.com/spatie/laravel-webhook-client-go"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// Sender is a system whose calls the application receives through Spatie's
// webhook client.
type Sender struct {
	name         string
	label        i18n.Label
	eventAt      string
	searchableAt []string
	processor    *webhookclient.Processor[webhookclient.WebhookCall]
}

// NewSender returns the sender that processor's configuration names, whose
// calls processor processes, as the route that receives them does.
func NewSender(processor *webhookclient.Processor[webhookclient.WebhookCall]) *Sender {
	return &Sender{name: processor.Config.Name, label: i18n.LabelOf(processor.Config.Name), processor: processor}
}

// Label sets what the panel calls the sender, in place of its name.
func (s *Sender) Label[T i18n.Words](label T) *Sender {
	s.label = i18n.LabelOf(label)

	return s
}

// EventAt sets where the JSON holds the event's name, such as type or
// data.event.
func (s *Sender) EventAt(path string) *Sender {
	s.eventAt = path

	return s
}

// SearchableAt sets the places of the JSON that the list searches:
//
//	SearchableAt("email", "order.number")
func (s *Sender) SearchableAt(paths ...string) *Sender {
	s.searchableAt = append(s.searchableAt, paths...)

	return s
}

func (s *Sender) eventOf(payload map[string]any) *string {
	if s.eventAt == "" {
		return nil
	}
	var value any = payload
	for key := range strings.SplitSeq(s.eventAt, ".") {
		object, _ := value.(map[string]any)
		value = object[key]
	}
	switch value := value.(type) {
	case nil:
		return nil
	case string:
		return &value
	}
	text, err := json.Marshal(value)
	if err != nil {
		return nil
	}

	return new(string(text))
}

// The column of a place of the JSON, such as payload->order->number for order.number.
func columnAt(path string) string { return "payload->" + strings.ReplaceAll(path, ".", "->") }

// ReceivedCallStatus is what happened to a received call.
type ReceivedCallStatus string

// The states of a received call.
const (
	CallReceived ReceivedCallStatus = "received"
	// CallFailed is a call whose job couldn't be queued, or said that it
	// failed.
	CallFailed ReceivedCallStatus = "failed"
)

var callStatuses = []ReceivedCallStatus{CallReceived, CallFailed}

// Label returns the state's label.
func (s ReceivedCallStatus) Label() string {
	return map[ReceivedCallStatus]string{CallReceived: "Received", CallFailed: "Failed"}[s]
}

// Color returns the color of the state's badge.
func (s ReceivedCallStatus) Color() schema.Color {
	return map[ReceivedCallStatus]schema.Color{CallReceived: schema.ColorSuccess, CallFailed: schema.ColorDanger}[s]
}

// ReceivedCall is a call that the application received and stored.
type ReceivedCall struct {
	ID string `json:"id"`
	// Name is the sender's name in Spatie's configuration.
	Name   string `json:"name"`
	Sender string `json:"sender"`
	// IsKnown is whether the plugin knows the sender, without which it can't
	// process the call again.
	IsKnown   bool                       `json:"is_known"`
	Event     *string                    `json:"event"`
	Status    ReceivedCallStatus         `json:"status"`
	Payload   db.JSON[map[string]any]    `json:"payload"`
	Headers   db.JSON[map[string]string] `json:"headers"`
	Error     *string                    `json:"error"`
	CreatedAt time.Time                  `json:"created_at"`
}

func (s *settings) receivedCall(ctx context.Context, call webhookclient.WebhookCall) ReceivedCall {
	headers := make(map[string]string, len(call.Headers.V))
	for name, values := range call.Headers.V {
		headers[name] = strings.Join(values, ", ")
	}
	received := ReceivedCall{
		ID: strconv.FormatInt(call.ID, 10), Name: call.Name, Sender: call.Name, Status: CallReceived,
		Payload: call.Payload, Headers: db.NewJSON(headers), CreatedAt: call.CreatedAt,
	}
	if sender := s.senderNamed(call.Name); sender != nil {
		received.Sender, received.IsKnown, received.Event = sender.label.Message(ctx), true, sender.eventOf(call.Payload.V)
	}
	if call.Exception != nil {
		received.Status, received.Error = CallFailed, &call.Exception.V.Message
	}

	return received
}

// ReceivedCalls lists and reads Spatie's stored calls, newest first.
type ReceivedCalls[U User] struct{ settings *settings }

// Capabilities returns what the list sorts, searches and filters by.
func (ReceivedCalls[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id", "created_at"}, Searchable: true, Filterable: []string{"name", "status"}}
}

// Records returns the page of calls that query asks for.
func (c ReceivedCalls[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[ReceivedCall], error) {
	page := halogen.SourcePage[ReceivedCall]{Total: new(0)}
	calls := model.Query[webhookclient.WebhookCall]()
	if query.Search != "" {
		var found bool
		if calls, found = c.settings.searched(calls, query.Search); !found {
			return page, nil
		}
	}
	if name := query.Filters["name"].Value; name != "" {
		calls = calls.WhereEq("name", name)
	}
	switch ReceivedCallStatus(query.Filters["status"].Value) {
	case CallFailed:
		calls = calls.WhereNotNull("exception")
	case CallReceived:
		calls = calls.WhereNull("exception")
	}
	total, err := calls.Count(ctx)
	if err != nil {
		return page, err
	}
	for _, level := range query.Sort {
		if level.Descending {
			calls = calls.OrderByDesc(level.Name)
		} else {
			calls = calls.OrderBy(level.Name)
		}
	}
	stored, err := calls.Offset(query.Offset()).Limit(query.PerPage).Get(ctx)
	if err != nil {
		return page, err
	}
	page.Total = new(total)
	for _, call := range stored {
		page.Rows = append(page.Rows, c.settings.receivedCall(ctx, call))
	}

	return page, nil
}

// The calls that hold search in a place that their sender names, and whether any sender names one.
func (s *settings) searched(calls *model.Builder[webhookclient.WebhookCall], search string) (*model.Builder[webhookclient.WebhookCall], bool) {
	type builder = model.Builder[webhookclient.WebhookCall]
	found := false
	calls = calls.WhereGroup(func(places *builder) *builder {
		for _, sender := range s.senders {
			for _, path := range sender.searchableAt {
				found = true
				places = places.OrWhereGroup(func(call *builder) *builder {
					return call.WhereEq("name", sender.name).WhereContains(columnAt(path), search)
				})
			}
		}

		return places
	})

	return calls, found
}

// Find returns the call whose ID is key, or nil.
func (c ReceivedCalls[U]) Find(ctx context.Context, key string, _ *U) (*ReceivedCall, error) {
	call, err := storedCall(ctx, key)
	if call == nil || err != nil {
		return nil, err
	}

	return new(c.settings.receivedCall(ctx, *call)), nil
}

func storedCall(ctx context.Context, key string) (*webhookclient.WebhookCall, error) {
	id, err := strconv.ParseInt(key, 10, 64)
	if err != nil {
		return nil, nil
	}
	call, err := model.Find[webhookclient.WebhookCall](ctx, id)
	if db.IsNotFound(err) {
		return nil, nil
	}

	return &call, err
}

func (p *Plugin[U]) receivedCallsResource() *halogen.StoreResource[ReceivedCall, U] {
	again := func() *action.RecordAction[ReceivedCall, U, struct{}] {
		return action.NewRecordAction(ProcessAgain[U]{&p.settings})
	}

	return halogen.NewStoreResource(ReceivedCalls[U]{&p.settings}, func(c *ReceivedCall) *string { return &c.ID }).
		Slug("received-webhooks").
		ModelLabel("received call").
		PluralModelLabel("received calls").
		NavigationLabel("Received calls").
		NavigationIcon(schema.IconInbox).
		NavigationSort(9).
		RecordTitleAttribute(func(c *ReceivedCall) *string { return &c.Sender }).
		WithoutCreatePage().
		WithoutEditPage().
		Policy(callPolicy[ReceivedCall](p.viewCalls)).
		// What a call carries is a customer's as often as not, so no model reads it.
		AI(func(*ReceivedCall) *ai.Access { return ai.NewAccess() }).
		Table(func(c *ReceivedCall) *table.Table {
			// The source looks in the senders' places, so the list has a search where a sender names one.
			var searched []any
			if slices.ContainsFunc(p.settings.senders, func(s *Sender) bool { return len(s.searchableAt) > 0 }) {
				searched = append(searched, &c.Sender)
			}

			return table.New(
				table.NewTextColumn(&c.Sender).Label("Sender"),
				table.NewTextColumn(&c.Event).Label("Event").Placeholder("Unnamed"),
				table.NewTextColumn(&c.Status).
					Label("Status").
					Badge().
					EnumLabels(callStatuses...).
					EnumColors(callStatuses...),
				table.NewTextColumn(&c.CreatedAt).Label("Time").Since().DateTimeTooltip().Sortable(),
			).
				Searchable(searched...).
				Filters(
					table.NewSelectFilter(&c.Name).Label("Sender").OptionsFunc(func(ctx context.Context, _ *U) ([]schema.SelectOption, error) {
						options := make([]schema.SelectOption, len(p.settings.senders))
						for i, sender := range p.settings.senders {
							options[i] = schema.SelectOption{Value: sender.name, Label: sender.label.Message(ctx)}
						}

						return options, nil
					}),
					table.NewSelectFilter(&c.Status).Label("Status").EnumOptions(callStatuses...),
				).
				DefaultSort(&c.CreatedAt, table.SortDirectionDesc).
				SearchPlaceholder("Search what the calls carry").
				EmptyStateHeading("No received calls").
				EmptyStateDescription("A call from a sender shows here as soon as your application stores it.").
				EmptyStateIcon(schema.IconInbox).
				Paginated(25, 50, 100)
		}).
		Infolist(func(c *ReceivedCall) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&c.Sender).Label("Sender"),
				entries.NewTextEntry(&c.Event).Label("Event").Placeholder("Unnamed"),
				entries.NewTextEntry(&c.Status).
					Label("Status").
					Badge().
					EnumLabels(callStatuses...).
					EnumColors(callStatuses...),
				entries.NewTextEntry(&c.CreatedAt).Label("Time").DateTime(),
				entries.NewTextEntry(&c.Error).Label("Error").Placeholder("None").ColumnSpanFull(),
				entries.NewCodeEntry(&c.Payload).Label("Received").Language(schema.LanguageJSON).Copyable().ColumnSpanFull(),
				entries.NewKeyValueEntry(&c.Headers).
					Label("Headers").
					KeyLabel("Header").
					ValueLabel("Value").
					Placeholder("None are stored").
					ColumnSpanFull(),
			)
		}).
		RecordActions(action.NewViewAction(), again()).
		ViewHeaderActions(again()).
		ToolbarActions(action.NewBulkAction(ProcessSelectedAgain[U]{&p.settings}))
}

var (
	errUnknownSender = errors.New("webhooks: no sender of that name is set up")
	errCallGone      = errors.New("webhooks: the received call is gone")
	errNotQueued     = errors.New("webhooks: the received call wasn't queued again")
)

func (s *settings) process(ctx context.Context, received *ReceivedCall) error {
	sender := s.senderNamed(received.Name)
	if sender == nil {
		return errUnknownSender
	}
	call, err := storedCall(ctx, received.ID)
	if err != nil {
		return err
	}
	if call == nil {
		return errCallGone
	}
	if !queued(ctx, sender.processor.Dispatch(ctx, call)) {
		return errNotQueued
	}

	return nil
}

// ProcessAgain queues the sender's job again for a stored call.
type ProcessAgain[U User] struct{ settings *settings }

// Definition labels the action.
func (ProcessAgain[U]) Definition(d *action.Definition[ReceivedCall, struct{}]) *action.Definition[ReceivedCall, struct{}] {
	return d.Label("Process again").
		Icon(schema.IconRotateCcw).
		RequiresConfirmation().
		ModalDescription("The job runs again for this call, even if it has already done its work.").
		VisibleFunc(func(c *ReceivedCall) bool { return c.IsKnown }).
		// In a transaction, Laravel queues the job after the commit, too late to say that it couldn't.
		WithoutDatabaseTransactions()
}

// Authorize lets the users who change the webhooks process the call.
func (ProcessAgain[U]) Authorize(ctx context.Context, user *U, _ *ReceivedCall) error {
	return Manage[U]()(ctx, user)
}

// Handle queues the job.
func (a ProcessAgain[U]) Handle(ctx context.Context, call *ReceivedCall, _ *U, _ struct{}) (*action.Result, error) {
	switch err := a.settings.process(ctx, call); {
	case errors.Is(err, errUnknownSender):
		return action.Danger(lang.Get(ctx, "No sender of that name is set up.")), nil
	case errors.Is(err, errCallGone):
		return action.Danger(lang.Get(ctx, "The call is gone.")), nil
	case errors.Is(err, errNotQueued):
		return action.Danger(lang.Get(ctx, "It wasn't queued. The log has the error.")), nil
	case err != nil:
		return nil, err
	}

	return action.Success(lang.Get(ctx, "The call is queued again.")), nil
}

// ProcessSelectedAgain queues the senders' jobs again for the selected calls.
type ProcessSelectedAgain[U User] struct{ settings *settings }

// Definition labels the action.
func (ProcessSelectedAgain[U]) Definition(d *action.Definition[ReceivedCall, struct{}]) *action.Definition[ReceivedCall, struct{}] {
	return d.Label("Process again").
		Icon(schema.IconRotateCcw).
		RequiresConfirmation().
		ModalDescription("The job runs again for each call, even if it has already done its work.").
		WithoutDatabaseTransactions()
}

// Authorize lets the users who change the webhooks process the calls.
func (ProcessSelectedAgain[U]) Authorize(ctx context.Context, user *U, _ *ReceivedCall) error {
	return Manage[U]()(ctx, user)
}

// Handle queues the job of one call. One that can't be queued leaves the
// others to theirs.
func (a ProcessSelectedAgain[U]) Handle(ctx context.Context, call *ReceivedCall, _ *U, _ struct{}) error {
	err := a.settings.process(ctx, call)
	switch {
	case errors.Is(err, errUnknownSender):
		return action.Skip(lang.Get(ctx, "No sender of that name is set up."))
	case errors.Is(err, errCallGone):
		return action.Skip(lang.Get(ctx, "The call is gone."))
	case errors.Is(err, errNotQueued):
		return action.Fail(lang.Get(ctx, "It wasn't queued. The log has the error."))
	}

	return err
}
