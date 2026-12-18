package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// ViewAnyComments lets the staff read the queue.
func ViewAnyComments() auth.Ability[models.User] { return allow }

// CreateComment lets the moderation team write a comment.
func CreateComment() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role.CanModerate() {
			return nil
		}
		return auth.Deny(models.Records.Message(ctx, "refusals.moderate_comments"))
	}
}

// ModerateComment governs changes to a comment in the queue.
func ModerateComment(*models.Comment) auth.Ability[models.User] { return CreateComment() }

// RestoreComment lets an editor reverse a moderation decision.
func RestoreComment(*models.Comment) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error { return auth.Allow(user.Role.CanEdit()) }
}

// ForceDeleteComment reserves permanent erasure for admins.
func ForceDeleteComment(*models.Comment) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error { return auth.Allow(user.IsAdmin()) }
}
