package webhooks

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"io"
	"net/http"
	"time"
	"uuid"

	webhookserver "github.com/spatie/laravel-webhook-server-go"
	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/httpclient"
	"go.laravel.com/model"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen/publicnetwork"
)

// The plugin's job among those of Spatie's configuration.
const jobName = "halogen.webhooks"

// How much of an answer is read and kept.
const answerLimit = 16 * 1024

// Configure lets Spatie's webhook server send the plugin's deliveries. The
// plugin passes it to the package that it installs. An application that
// lists webhookserver.New itself passes it too, after its own options, since
// it also keeps the calls off private addresses:
//
//	webhookserver.New(configure, webhooks.Configure)
func Configure(cfg *webhookserver.Config) {
	cfg.Jobs[jobName] = webhookserver.Job(func(d webhookserver.Delivery) CallWebhook {
		return CallWebhook{webhookserver.CallWebhookJob{Delivery: d}}
	})
	others := cfg.Client
	cfg.Client = func(ctx context.Context, d webhookserver.Delivery, client *httpclient.Client) (*httpclient.Client, error) {
		settings, ok := ctx.Value(callKey{}).(*settings)
		if !ok {
			if others == nil {
				return client, nil
			}

			return others(ctx, d, client)
		}
		if err := publicnetwork.Check(d.URL, settings.privateHosts...); err != nil {
			return nil, err
		}

		return client.Transport(settings.transport).CheckRedirect(publicnetwork.NoRedirect), nil
	}
}

// Holds the settings of the webhook that CallWebhook calls.
type callKey struct{}

// CallWebhook is the job that calls a webhook's address once, and queues the
// next try.
type CallWebhook struct{ webhookserver.CallWebhookJob }

// JobName names the job on the queue.
func (CallWebhook) JobName() string { return "halogen.webhooks.call" }

// JobOptions waits before it tries again what failed before the call, such as
// a read of the database.
func (j CallWebhook) JobOptions() queue.Options {
	options := j.CallWebhookJob.JobOptions()
	options.Backoff = []time.Duration{10 * time.Second, time.Minute, 10 * time.Minute}

	return options
}

// Handle calls the address, unless the webhook is gone with its deliveries or
// was turned off.
func (j CallWebhook) Handle(ctx context.Context) error {
	id, err := uuid.Parse(j.Delivery.ID)
	if err != nil {
		return queue.Delete()
	}
	delivery, err := model.Query[Delivery]().With("endpoint").WhereEq("id", id).First(ctx)
	if db.IsNotFound(err) || err == nil && delivery.Endpoint == nil {
		return queue.Delete()
	}
	if err != nil {
		return err
	}
	var meta callMeta
	if err := json.Unmarshal(j.Delivery.Meta, &meta); err != nil {
		return err
	}
	if !delivery.Endpoint.IsActive && !meta.IsAsked {
		if err := settle(ctx, id, unsent(ctx)); err != nil {
			return err
		}

		return queue.Delete()
	}
	settings, err := installedIn(ctx).of(delivery.Endpoint.tenant())
	if err != nil {
		return err
	}
	// The address and the secret may have changed since the last try.
	j.Delivery, err = callOf(ctx, delivery.Endpoint, &delivery, calls{j.Delivery.Tries, meta.IsAsked}).Prepare()
	if err != nil {
		return err
	}

	return j.CallWebhookJob.Handle(context.WithValue(ctx, callKey{}, settings))
}

// Failed ends a delivery that still waits for a call.
func (j CallWebhook) Failed(ctx context.Context, _ error) error {
	id, err := uuid.Parse(j.Delivery.ID)
	if err != nil {
		return err
	}

	return settle(ctx, id, unsent(ctx))
}

// How a delivery is called.
type calls struct {
	tries int
	// Whether a user asked for it, who may send to a webhook that is off.
	isAsked bool
}

type callMeta struct {
	Event   string `json:"event"`
	IsAsked bool   `json:"is_asked"`
}

type outcome struct {
	status     DeliveryStatus
	finishedAt *time.Time
}

// The outcome of a delivery that is over without a call.
func unsent(ctx context.Context) outcome { return outcome{DeliveryFailed, new(date.Now(ctx))} }

// Ends a delivery that waits for a call. The outcome of one that was called stands.
func settle(ctx context.Context, id uuid.UUID, ended outcome) error {
	_, err := model.Query[Delivery]().WhereEq("id", id).WhereEq("status", DeliveryPending).
		Update(ctx, db.Values{"status": ended.status, "finished_at": ended.finishedAt})

	return err
}

// Queues the delivery's call. One that the queue refuses gets the outcome refused, since no call is on its way.
func queueCall(ctx context.Context, endpoint *Endpoint, delivery *Delivery, how calls, refused outcome) error {
	call := callOf(ctx, endpoint, delivery, how)
	_, err := call.Prepare()
	if err != nil {
		err = fmt.Errorf("webhooks: the delivery isn't queued, which an application that lists webhookserver.New itself needs webhooks.Configure for: %w", err)
	} else {
		_, err = call.Dispatch(ctx)
	}
	if err != nil {
		if err := settle(ctx, delivery.ID, refused); err != nil {
			laravel.Report(ctx, err)
		}
	}

	return err
}

// Signs the delivery's body for the webhook as it is.
func callOf(ctx context.Context, endpoint *Endpoint, delivery *Delivery, how calls) *webhookserver.Call {
	return webhookserver.From(ctx).Call(endpoint.URL).
		Header("Content-Type", "application/json").
		RawBody([]byte(delivery.Payload)).
		Secret(endpoint.Secret.Value).
		WithID(delivery.ID.String()).
		Meta(callMeta{delivery.Event, how.isAsked}).
		UseJob(jobName).
		Configure(func(o *webhookserver.Options) {
			o.Method = http.MethodPost
			o.Tries = how.tries
			o.UseTimestamp, o.Jitter, o.RespectRetryAfter, o.ThrowOnFailure = false, false, false, false
			o.RetryableStatuses = nil
		})
}

// firstBytes reads the start of each answer alone. The status decides, so an
// answer that stops halfway keeps the part that came.
type firstBytes struct{ http.RoundTripper }

func (t firstBytes) RoundTrip(req *http.Request) (*http.Response, error) {
	res, err := t.RoundTripper.RoundTrip(req)
	if err != nil {
		return nil, err
	}
	res.Body, res.ContentLength = &start{res.Body, answerLimit}, -1

	return res, nil
}

type start struct {
	io.ReadCloser
	left int
}

func (s *start) Read(p []byte) (int, error) {
	if s.left == 0 {
		return 0, io.EOF
	}
	n, err := s.ReadCloser.Read(p[:min(len(p), s.left)])
	s.left -= n
	if err != nil {
		err = io.EOF
	}

	return n, err
}
