package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// DiscussPost lets a post's writer and the editors talk it over in its
// review thread. The board and the moderators read the thread but write in
// it no more than in the post.
var DiscussPost = ability.NewRecord("PostPolicy", "discuss", func(ctx context.Context, user *models.User, post *models.Post) error {
	if writes(user, post) {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "The post's writer and the editors discuss it."))
})
