package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ManageSubscribers lets the moderators and the editors look readers up and
// change them, and denies the rest.
var ManageSubscribers = ability.New("SubscriberPolicy", "view_any", manages)

// ManageSubscriber lets the moderators and the editors change or delete a
// reader.
var ManageSubscriber = ability.NewRecord("SubscriberPolicy", "manage", func(ctx context.Context, user *models.User, _ *models.Subscriber) error {
	return manages(ctx, user)
})

// ViewSubscriber lets the moderators and the editors open a reader's
// record, with no reason for the rest.
var ViewSubscriber = ability.NewRecord("SubscriberPolicy", "view", func(_ context.Context, user *models.User, _ *models.Subscriber) error {
	return auth.Allow(user.Role.CanModerate())
})

// Readers' addresses are private.
func manages(ctx context.Context, user *models.User) error {
	if user.Role.CanModerate() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "Readers' addresses are private."))
}

// ExportSubscribers lets the admins and the moderators export the mailing
// list, which leaves the panel for the mailing service and the sponsors.
var ExportSubscribers = ability.New("SubscriberPolicy", "export", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleAdmin || user.Role == models.RoleModerator {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "Only admins and moderators export the mailing list."))
})
