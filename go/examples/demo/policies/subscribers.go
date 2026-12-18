package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// SubscriberPolicy says who keeps the newsletter's readers.
type SubscriberPolicy struct{}

// Subscribers is the subscribers' policy.
var Subscribers SubscriberPolicy

// ViewAny lets the moderators and the editors look readers up and
// change them, and denies the rest.
func (SubscriberPolicy) ViewAny() auth.Ability[models.User] {
	return manages
}

// Manage lets the moderators and the editors change or delete a
// reader.
func (SubscriberPolicy) Manage(*models.Subscriber) auth.Ability[models.User] {
	return manages
}

// View lets the moderators and the editors open a reader's
// record, with no reason for the rest.
func (SubscriberPolicy) View(*models.Subscriber) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role.CanModerate())
	}
}

// Readers' addresses are private.
func manages(ctx context.Context, user *models.User) error {
	if user.Role.CanModerate() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.addresses_private"))
}

// Export lets the admins and the moderators export the mailing
// list, which leaves the panel for the mailing service and the sponsors.
func (SubscriberPolicy) Export() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin || user.Role == models.RoleModerator {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.export_mailing_list"))
	}
}
