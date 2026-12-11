package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// ViewAnyPosts lets every staff member list the posts.
func ViewAnyPosts() auth.Ability[models.User] {
	return allow
}

// ViewPost lets the staff but contributors open a post's View page, which
// would show a contributor a licensed cover they may not use.
func ViewPost(*models.Post) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role != models.RoleContributor)
	}
}

// CreatePost lets the editors and the writers write a post.
func CreatePost() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role.CanEdit() || user.Role.IsWriter() {
			return nil
		}

		return auth.Deny("You don't write posts.")
	}
}

// UpdatePost lets the editors edit any post, and a writer their own.
func UpdatePost(post *models.Post) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if writes(user, post) {
			return nil
		}

		return auth.Deny("You can only edit your own posts.")
	}
}

// DeletePost lets the editors delete any post, and a writer their own, once
// it's unpublished.
func DeletePost(post *models.Post) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		switch {
		case post.Published:
			return auth.Deny("Unpublish the post before deleting it.")
		case writes(user, post):
			return nil
		default:
			return auth.Deny("You can only delete your own posts.")
		}
	}
}

// writes reports whether user edits post: an editor any, and a writer their
// own.
func writes(user *models.User, post *models.Post) bool {
	return user.Role.CanEdit() || (user.Role.IsWriter() && post.UserID == user.ID)
}
