package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// CommentPolicy says who keeps the comments' moderation queue.
type CommentPolicy struct{}

// Comments is the comments' policy.
var Comments CommentPolicy

// ViewAny lets the staff read the queue.
func (CommentPolicy) ViewAny() auth.Ability[models.User] { return allow }

// Create lets the moderation team write a comment.
func (CommentPolicy) Create() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role.CanModerate() {
			return nil
		}
		return auth.Deny(models.Records.Message(ctx, "refusals.moderate_comments"))
	}
}

// Moderate governs changes to a comment in the queue.
func (CommentPolicy) Moderate(*models.Comment) auth.Ability[models.User] { return Comments.Create() }

// Restore lets an editor reverse a moderation decision.
func (CommentPolicy) Restore(*models.Comment) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error { return auth.Allow(user.Role.CanEdit()) }
}

// ForceDelete reserves permanent erasure for admins.
func (CommentPolicy) ForceDelete(*models.Comment) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error { return auth.Allow(user.IsAdmin()) }
}
