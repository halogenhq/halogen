package webhooks

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"slices"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/queue"
)

// The event that Send test sends.
const ping = "ping"

// Event is an event of the application that the panel's webhooks may
// receive. The application dispatches it as any event of its own, and the
// plugin sends it once the transaction around it commits.
type Event interface {
	// WebhookName returns the type of the body, such as post.published.
	// Receivers and the stored webhooks keep it, so don't change it. The
	// plugin reads it and the label from an empty event.
	WebhookName() string
	// WebhookLabel returns what the webhook's form calls it, such as "A
	// post is published", in English.
	WebhookLabel() string
	// WebhookPayload returns the data of the body, which encodes as JSON.
	WebhookPayload(ctx context.Context) (any, error)
}

// TenantEvent is an [Event] of a panel with tenants.
type TenantEvent interface {
	Event
	// WebhookTenant returns the tenant whose webhooks receive it, as
	// Publication:3: the model's name and its key, as tenancy.ID writes
	// them.
	WebhookTenant() string
}

type declaredEvent struct {
	name, label string
	listener    func() laravel.Listener
}

func declare[E Event]() declaredEvent {
	var event E

	return declaredEvent{name: event.WebhookName(), label: event.WebhookLabel(), listener: func() laravel.Listener {
		return laravel.Listen(queueEvent[E])
	}}
}

func queueEvent[E Event](ctx context.Context, event E) error {
	payload, err := event.WebhookPayload(ctx)
	if err != nil {
		return err
	}
	body, err := bodyOf(ctx, event.WebhookName(), payload)
	if err != nil {
		return err
	}
	job := SendEvent{Event: event.WebhookName(), Body: body}
	if event, ok := any(event).(TenantEvent); ok {
		job.Tenant = event.WebhookTenant()
	}
	_, err = queue.Dispatch(ctx, job)

	return err
}

func bodyOf(ctx context.Context, event string, data any) (string, error) {
	body, err := json.Marshal(struct {
		Type      string `json:"type"`
		Timestamp string `json:"timestamp"`
		Data      any    `json:"data"`
	}{event, date.Now(ctx).UTC().Format(time.RFC3339), data}, json.Deterministic(true))

	return string(body), err
}

// SendEvent is the job that finds an event's webhooks and makes a delivery
// for each.
type SendEvent struct {
	Event string `json:"event"`
	// Tenant is "" for an event of no tenant.
	Tenant string `json:"tenant"`
	Body   string `json:"body"`
}

// JobName names the job on the queue.
func (SendEvent) JobName() string { return "halogen.webhooks.send" }

// JobOptions tries the job 3 times.
func (SendEvent) JobOptions() queue.Options {
	return queue.Options{Tries: 3, Backoff: []time.Duration{10 * time.Second, time.Minute}}
}

// Handle stores the deliveries and queues their calls.
func (j SendEvent) Handle(ctx context.Context) error {
	panels := installedIn(ctx)
	if j.Tenant == "" && !panels.hasOneWithoutTenants() {
		laravel.Report(ctx, fmt.Errorf("webhooks: the event %q names no tenant, and only panels with tenants have webhooks: give it a WebhookTenant method", j.Event))

		return nil
	}
	settings, err := panels.of(j.Tenant)
	if err != nil {
		return err
	}
	endpoints, err := endpointsOf(model.Query[Endpoint](), j.Tenant).WhereEq("is_active", true).Get(ctx)
	if err != nil {
		return err
	}
	endpoints = slices.DeleteFunc(endpoints, func(e Endpoint) bool { return !slices.Contains(e.Events.V, j.Event) })
	// The deliveries are stored together before the first is queued, so a try of this job that fails has sent none of
	// them.
	deliveries := make([]Delivery, len(endpoints))
	if err := db.Transaction(ctx, func(ctx context.Context) error {
		for i := range endpoints {
			delivery, err := store(ctx, &endpoints[i], j.Event, j.Body)
			if err != nil {
				return err
			}
			deliveries[i] = delivery
		}

		return nil
	}); err != nil {
		return err
	}
	for i := range deliveries {
		if err := queueCall(ctx, &endpoints[i], &deliveries[i], calls{tries: settings.tries}, unsent(ctx)); err != nil {
			laravel.Report(ctx, err)
		}
	}

	return nil
}
