package admin

import (
	"context"
	"strings"

	webhooks "github.com/halogenhq/halogen-webhooks/go"
	webhookclient "github.com/spatie/laravel-webhook-client-go"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/model"

	"demo/events"
	"demo/models"
)

// Newsletter takes the calls of the newsletter's provider, which says whose
// address refuses mail. WEBHOOK_CLIENT_SECRET is the secret that it signs
// them with, and without one the website refuses them.
var Newsletter = webhookclient.NewProcessor(
	webhookclient.NewWebhookConfig("newsletter", ""),
	webhookclient.DatabaseWebhookCallModel{},
	webhookclient.NewQueuedJob(func(call webhookclient.WebhookCall) ProcessNewsletterCall {
		return ProcessNewsletterCall{CallID: call.ID}
	}),
)

// The webhooks and their deliveries of each title, and the provider's calls,
// in the Operations cluster. One provider sends the newsletter of both
// titles, and the same editors run both, so either one's see them all.
func partnerWebhooks() *webhooks.Plugin[models.User] {
	return webhooks.New[models.User]().
		Event[events.PostPublished]().
		Event[events.PostWithdrawn]().
		Sender(webhooks.NewSender(Newsletter).Label("Newsletter provider").EventAt("type").SearchableAt("email")).
		AcrossTenants().
		Cluster(Operations)
}

// ProcessNewsletterCall stops the newsletter to an address that the provider
// says refuses mail, in each title that it subscribes to. The editors may run
// it again for the same call.
type ProcessNewsletterCall struct {
	CallID int64 `json:"call_id"`
}

// Handle marks the address's subscribers as bounced.
func (j ProcessNewsletterCall) Handle(ctx context.Context) error {
	call, err := model.Find[webhookclient.WebhookCall](ctx, j.CallID)
	if db.IsNotFound(err) {
		return nil
	}
	if err != nil {
		return err
	}
	email, ok := call.Payload.V["email"].(string)
	if !ok || call.Payload.V["type"] != "bounce" {
		return nil
	}
	_, err = model.Query[models.Subscriber]().WhereEq("email", strings.ToLower(email)).
		Update(ctx, db.Values{"status": models.SubscriberStatusBounced})

	return err
}

// The partners hear of a post that an editor publishes as they write it.
func announceNewPost(ctx context.Context, e model.Created[models.Post]) error {
	if !isOut(e.Model.Published, e.Model.Visibility) {
		return nil
	}

	return event.Dispatch(ctx, events.PostPublished{Post: e.Model})
}

// The partners hear as a post comes out and as it's taken back, whether by
// the form, an action or a colleague's page.
func announcePost(ctx context.Context, e model.Updated[models.Post]) error {
	published, visibility := e.Model.Published, e.Model.Visibility
	if change, ok := e.Changed("published"); ok {
		published = change.Old.(bool)
	}
	if change, ok := e.Changed("visibility"); ok {
		visibility = change.Old.(models.Visibility)
	}
	switch was, is := isOut(published, visibility), isOut(e.Model.Published, e.Model.Visibility); {
	case is && !was:
		return event.Dispatch(ctx, events.PostPublished{Post: e.Model})
	case was && !is:
		return event.Dispatch(ctx, events.PostWithdrawn{Post: e.Model})
	}

	return nil
}

// Partners hear of what every reader may see.
func isOut(published bool, visibility models.Visibility) bool {
	return published && visibility == models.VisibilityPublic
}
