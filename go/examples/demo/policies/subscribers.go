package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// ManageSubscribers lets the moderators and the editors look readers up and
// change them, and denies the rest.
func ManageSubscribers() auth.Ability[models.User] {
	return manages
}

// ManageSubscriber lets the moderators and the editors change or delete a
// reader.
func ManageSubscriber(*models.Subscriber) auth.Ability[models.User] {
	return manages
}

// ViewSubscriber lets the moderators and the editors open a reader's
// record, with no reason for the rest.
func ViewSubscriber(*models.Subscriber) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role.CanModerate())
	}
}

// manages allows whoever moderates, since readers' addresses are private.
func manages(_ context.Context, user *models.User) error {
	if user.Role.CanModerate() {
		return nil
	}

	return auth.Deny("Readers' addresses are private.")
}

// ExportSubscribers lets the admins and the moderators export the mailing
// list, which leaves the panel for the mailing service and the sponsors.
func ExportSubscribers() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin || user.Role == models.RoleModerator {
			return nil
		}

		return auth.Deny("Only admins and moderators export the mailing list.")
	}
}
