// Package webhookstest asserts what an application sends to its webhooks.
package webhookstest

import (
	"go.laravel.com/queuetest"

	webhooks "github.com/halogenhq/halogen-webhooks/go"
)

// AssertWebhookSent asserts that the application dispatched the event E,
// which the plugin queued for the webhooks:
//
//	queue := queuetest.New(client)
//	publish(client.Context(), post)
//	webhookstest.AssertWebhookSent[events.PostPublished](queue)
func AssertWebhookSent[E webhooks.Event](queue *queuetest.Fake) {
	var event E
	queue.AssertPushed(func(job queuetest.Job[webhooks.SendEvent]) bool { return job.Job.Event == event.WebhookName() })
}
