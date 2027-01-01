package webhooks

import (
	"context"
	"fmt"
	"io"
	"net/http"
	"uuid"

	webhookserver "github.com/spatie/laravel-webhook-server-go"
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

// Handle calls the address, unless the webhook is gone with its deliveries.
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
	settings, err := installedIn(ctx).of(delivery.Endpoint.tenant())
	if err != nil {
		return err
	}

	return j.CallWebhookJob.Handle(context.WithValue(ctx, callKey{}, settings))
}

// Signs the delivery's body with the webhook's secret and queues the call.
func queueCall(ctx context.Context, endpoint *Endpoint, delivery *Delivery, tries int) error {
	call := webhookserver.From(ctx).Call(endpoint.URL).
		Header("Content-Type", "application/json").
		RawBody([]byte(delivery.Payload)).
		Secret(endpoint.Secret.Value).
		WithID(delivery.ID.String()).
		Meta(map[string]string{"event": delivery.Event}).
		UseJob(jobName).
		Configure(func(o *webhookserver.Options) {
			o.Method = http.MethodPost
			o.Tries = tries
			o.UseTimestamp, o.Jitter, o.RespectRetryAfter, o.ThrowOnFailure = false, false, false, false
			o.RetryableStatuses = nil
		})
	if _, err := call.Prepare(); err != nil {
		return fmt.Errorf("webhooks: the delivery isn't queued, which an application that lists webhookserver.New itself needs webhooks.Configure for: %w", err)
	}
	_, err := call.Dispatch(ctx)

	return err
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
