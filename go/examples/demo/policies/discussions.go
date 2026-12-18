package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// Discuss lets a post's writer and the editors talk it over in its
// review thread. The board and the moderators read the thread but write in
// it no more than in the post.
func (PostPolicy) Discuss(post *models.Post) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if writes(user, post) {
			return nil
		}

		return auth.Deny("The post's writer and the editors discuss it.")
	}
}
