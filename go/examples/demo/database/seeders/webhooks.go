package seeders

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"time"
	"uuid"

	webhooks "github.com/halogenhq/halogen-webhooks/go"
	webhookclient "github.com/spatie/laravel-webhook-client-go"
	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"demo/events"
	"demo/models"
)

// The Forge's two syndication partners and The Anvil's one: Dev Digest heard
// of the last post, and Code Weekly went off with the post before it, after
// its site had been down for two days. The newsletter's provider says that
// the mail of two readers came back, and the queue was down for the second,
// so the magazine still writes to that address.
func partners(ctx context.Context) error {
	forge, err := title(ctx, "forge")
	if err != nil {
		return err
	}
	anvil, err := title(ctx, "anvil")
	if err != nil {
		return err
	}
	out, err := model.Query[models.Post]().
		WhereEq("publication_id", forge.ID).
		WhereEq("published", true).
		WhereEq("visibility", models.VisibilityPublic).
		OrderByDesc("published_at").
		Limit(2).
		Get(ctx)
	if err != nil {
		return err
	}
	if len(out) != 2 {
		return errors.New("the seed has two public posts")
	}

	digest, err := partner(ctx, forge, "Dev Digest", "https://hooks.devdigest.example/the-forge")
	if err != nil {
		return err
	}
	if err := deliver(ctx, digest, "019b2f6a-5e10-7c3a-9a41-6f2d0c8e2a01", out[0], webhooks.DeliveryDelivered, http.StatusOK, `{"received":true}`, time.Second); err != nil {
		return err
	}

	weekly, err := partner(ctx, forge, "Code Weekly", "https://codeweekly.example/webhooks/the-forge")
	if err != nil {
		return err
	}
	// The waits before each try but the first.
	tries := []time.Duration{0, 10 * time.Second, 110 * time.Second, 1_110 * time.Second, 11_110 * time.Second}
	if err := deliver(ctx, weekly, "019b2f6a-5e10-7c3a-9a41-6f2d0c8e2a02", out[1], webhooks.DeliveryFailed, http.StatusServiceUnavailable, "Service Unavailable", tries...); err != nil {
		return err
	}
	sent := *out[1].PublishedAt
	if err := model.Update(ctx, weekly, db.Values{
		"is_active": false, "failures": 10, "failing_since": sent.Add(-48 * time.Hour), "disabled_at": sent.Add(tries[len(tries)-1]),
	}); err != nil {
		return err
	}

	if _, err := partner(ctx, anvil, "Solder Weekly", "https://solderweekly.example/hooks"); err != nil {
		return err
	}

	return bounces(ctx, forge)
}

func partner(ctx context.Context, publication models.Publication, name, url string) (*webhooks.Endpoint, error) {
	endpoint := &webhooks.Endpoint{
		Tenant:    new(fmt.Sprintf("Publication:%d", publication.ID)),
		Name:      name,
		URL:       url,
		Events:    db.NewJSON([]string{events.PostPublished{}.WebhookName(), events.PostWithdrawn{}.WebhookName()}),
		Secret:    crypt.NewEncrypted("a-secret-of-the-seed"),
		IsActive:  true,
		CreatedAt: at(ctx, -60, 3, 0),
	}

	return endpoint, model.Create(ctx, endpoint)
}

// deliver keeps the delivery of a post that came out, whose tries each came
// as long after it as tries say, and had the same answer.
func deliver(ctx context.Context, endpoint *webhooks.Endpoint, id string, post models.Post, status webhooks.DeliveryStatus, code int, answer string, tries ...time.Duration) error {
	sent := post.PublishedAt.UTC()
	event := events.PostPublished{Post: post}
	data, err := event.WebhookPayload(ctx)
	if err != nil {
		return err
	}
	body, err := json.Marshal(struct {
		Type      string `json:"type"`
		Timestamp string `json:"timestamp"`
		Data      any    `json:"data"`
	}{event.WebhookName(), sent.Format(time.RFC3339), data})
	if err != nil {
		return err
	}
	delivery := webhooks.Delivery{
		ID:             uuid.MustParse(id),
		EndpointID:     endpoint.ID,
		Event:          event.WebhookName(),
		Payload:        webhooks.Body(body),
		Status:         status,
		Attempts:       int64(len(tries)),
		ResponseStatus: new(int32(code)),
		CreatedAt:      sent,
		FinishedAt:     new(sent.Add(tries[len(tries)-1])),
	}
	if err := model.Create(ctx, &delivery); err != nil {
		return err
	}
	for i, after := range tries {
		attempt := webhooks.DeliveryAttempt{
			DeliveryID:     delivery.ID,
			Number:         int64(i + 1),
			ResponseStatus: delivery.ResponseStatus,
			ResponseBody:   &answer,
			DurationMS:     180,
			CreatedAt:      sent.Add(after),
		}
		if status == webhooks.DeliveryFailed {
			attempt.Error = new(fmt.Sprintf("httpclient: the request to %s returned %d %s", endpoint.URL, code, http.StatusText(code)))
		}
		if err := model.Create(ctx, &attempt); err != nil {
			return err
		}
	}

	return nil
}

func bounces(ctx context.Context, forge models.Publication) error {
	for _, bounce := range []struct {
		status  models.SubscriberStatus
		failure string
		minute  int
	}{
		{models.SubscriberStatusBounced, "", 10},
		{models.SubscriberStatusSubscribed, "the queue doesn't answer", 25},
	} {
		reader, err := model.Query[models.Subscriber]().
			WhereEq("publication_id", forge.ID).
			WhereEq("status", bounce.status).
			OrderBy("id").
			First(ctx)
		if err != nil {
			return err
		}
		received := at(ctx, -1, 6, bounce.minute)
		call := webhookclient.WebhookCall{
			Name:      "newsletter",
			URL:       "https://theforge.example/webhooks/newsletter",
			Headers:   db.NewJSON(http.Header{}),
			Payload:   db.NewJSON(map[string]any{"type": "bounce", "email": reader.Email, "reason": "550 No such mailbox"}),
			CreatedAt: received,
			UpdatedAt: received,
		}
		if bounce.failure != "" {
			call.Exception = new(db.NewJSON(webhookclient.Exception{Message: bounce.failure}))
		}
		if err := model.Create(ctx, &call); err != nil {
			return err
		}
	}

	return nil
}
