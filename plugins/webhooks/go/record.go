package webhooks

import (
	"context"
	"strings"
	"time"
	"uuid"

	webhookserver "github.com/spatie/laravel-webhook-server-go"
	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/model"
)

// WebhookDisabled is the event that the plugin dispatches when it turns a
// webhook off, since its deliveries kept failing. Listen to it to tell
// somebody.
type WebhookDisabled struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
	URL  string `json:"url"`
	// Tenant is "" for a webhook of no tenant.
	Tenant string `json:"tenant"`
	// Failures is how many deliveries in a row failed.
	Failures int64 `json:"failures"`
}

// The address was called, so an error is reported: a listener that returned it would have the job call it again.
func recorded(ctx context.Context, err error) error {
	if err != nil {
		laravel.Report(ctx, err)
	}

	return nil
}

// Keeps a try of a delivery, which ends the count of its webhook's failures when it arrived.
func recordTry(ctx context.Context, result webhookserver.Result) error {
	return onDelivery(ctx, result, func(ctx context.Context, delivery *Delivery) error {
		now := date.Now(ctx)
		attempt := DeliveryAttempt{
			DeliveryID: delivery.ID, Number: delivery.Attempts + 1, Error: textOf(result.ErrorMessage),
			DurationMS: result.Elapsed.Milliseconds(), CreatedAt: now,
		}
		if result.Response != nil {
			attempt.ResponseStatus = new(int32(result.Response.Status))
			attempt.ResponseBody = textOf(string(result.Response.Body))
		}
		if err := model.Create(ctx, &attempt); err != nil {
			return err
		}
		values := db.Values{"attempts": attempt.Number, "response_status": attempt.ResponseStatus}
		if result.ErrorMessage == "" {
			values["status"], values["finished_at"] = DeliveryDelivered, now
		}
		if err := model.Update(ctx, delivery, values); err != nil {
			return err
		}
		if result.ErrorMessage != "" || delivery.Event == ping {
			return nil
		}
		_, err := model.Query[Endpoint]().WhereEq("id", delivery.EndpointID).WhereGt("failures", 0).
			Update(ctx, db.Values{"failures": 0, "failing_since": nil})

		return err
	})
}

// Ends a delivery whose last try failed, and counts it against its webhook.
func recordFailure(ctx context.Context, result webhookserver.Result) error {
	return onDelivery(ctx, result, func(ctx context.Context, delivery *Delivery) error {
		if err := model.Update(ctx, delivery, db.Values{"status": DeliveryFailed, "finished_at": date.Now(ctx)}); err != nil {
			return err
		}
		if delivery.Event == ping {
			return nil
		}

		return countFailure(ctx, delivery.EndpointID)
	})
}

func onDelivery(ctx context.Context, result webhookserver.Result, write func(context.Context, *Delivery) error) error {
	if result.Delivery.Job != jobName {
		return nil
	}
	id, err := uuid.Parse(result.Delivery.ID)
	if err != nil {
		return err
	}

	return db.Transaction(ctx, func(ctx context.Context) error {
		delivery, err := model.Query[Delivery]().WhereEq("id", id).LockForUpdate().First(ctx)
		if db.IsNotFound(err) {
			return nil
		}
		if err != nil {
			return err
		}

		return write(ctx, &delivery)
	})
}

// A webhook goes off once enough deliveries in a row failed over at least a day, so a short outage leaves it on however
// many events fell in it.
func countFailure(ctx context.Context, id int64) error {
	endpoint, err := model.Query[Endpoint]().WhereEq("id", id).LockForUpdate().First(ctx)
	if db.IsNotFound(err) || err == nil && !endpoint.IsActive {
		return nil
	}
	if err != nil {
		return err
	}
	settings, err := installedIn(ctx).of(endpoint.tenant())
	if err != nil {
		return err
	}
	now, failures := date.Now(ctx), endpoint.Failures+1
	since := now
	if endpoint.FailingSince != nil {
		since = *endpoint.FailingSince
	}
	values := db.Values{"failures": failures, "failing_since": since}
	disables := settings.disableAfter > 0 && failures >= int64(settings.disableAfter) && !since.After(now.Add(-24*time.Hour))
	if disables {
		values["is_active"], values["disabled_at"] = false, now
	}
	if err := model.Update(ctx, &endpoint, values); err != nil || !disables {
		return err
	}

	// Its listeners run once the transaction commits.
	return event.Dispatch(ctx, WebhookDisabled{
		ID: endpoint.ID, Name: endpoint.Name, URL: endpoint.URL, Tenant: endpoint.tenant(), Failures: failures,
	})
}

// PostgreSQL stores no NUL in text, and an answer may hold bytes that aren't text.
func textOf(answer string) *string {
	answer = strings.ReplaceAll(strings.ToValidUTF8(answer, "\uFFFD"), "\x00", "")
	if answer == "" {
		return nil
	}

	return &answer
}
