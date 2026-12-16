// Package subscriptions holds the page that a reader confirms their
// subscription on.
package subscriptions

import (
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"demo/models"
)

// Confirm subscribes a pending reader who opens the link of the double
// opt-in mail, GET /subscriptions/{subscriber}/confirm, whose signature
// shows that the mail sent it. A reader who has since unsubscribed or
// bounced keeps their status.
func Confirm(r *web.Request) *web.Response {
	subscriber, err := model.FromRoute[models.Subscriber](r)
	if err != nil {
		return web.Fail(err)
	}
	if subscriber.Status == models.SubscriberStatusPending {
		if err := model.Update(r, &subscriber, db.Values{"status": models.SubscriberStatusSubscribed, "confirmed_at": date.Now(r)}); err != nil {
			return web.Fail(err)
		}
	}

	return web.Text("Thanks: your subscription to The Forge is confirmed.")
}
