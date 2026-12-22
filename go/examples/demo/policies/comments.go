package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewAnyComments lets the staff read the queue.
var ViewAnyComments = ability.New("CommentPolicy", "view_any", allow)

// CreateComment lets the moderation team write a comment.
var CreateComment = ability.New("CommentPolicy", "create", func(ctx context.Context, user *models.User) error {
	if user.Role.CanModerate() {
		return nil
	}
	return auth.Deny(lang.Get(ctx, "Only moderators and editors moderate comments."))
})

// ModerateComment governs changes to a comment in the queue.
var ModerateComment = ability.NewRecord("CommentPolicy", "moderate", func(ctx context.Context, user *models.User, _ *models.Comment) error {
	return CreateComment()(ctx, user)
})

// RestoreComment lets an editor reverse a moderation decision.
var RestoreComment = ability.NewRecord("CommentPolicy", "restore", func(_ context.Context, user *models.User, _ *models.Comment) error {
	return auth.Allow(user.Role.CanEdit())
})

// ForceDeleteComment reserves permanent erasure for admins.
var ForceDeleteComment = ability.NewRecord("CommentPolicy", "force_delete", func(_ context.Context, user *models.User, _ *models.Comment) error {
	return auth.Allow(user.IsAdmin())
})
