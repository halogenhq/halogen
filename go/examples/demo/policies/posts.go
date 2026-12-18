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
	return func(ctx context.Context, user *models.User) error {
		if user.Role.CanEdit() || user.Role.IsWriter() {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.no_posts"))
	}
}

// UpdatePost lets the editors edit any post, and a writer their own.
func UpdatePost(post *models.Post) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if writes(user, post) {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.edit_own_posts"))
	}
}

// DeletePost lets the editors delete any post, and a writer their own, once
// it's unpublished.
func DeletePost(post *models.Post) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		switch {
		case post.Published:
			return auth.Deny(models.Records.Message(ctx, "refusals.unpublish_first"))
		case writes(user, post):
			return nil
		default:
			return auth.Deny(models.Records.Message(ctx, "refusals.delete_own_posts"))
		}
	}
}

// PublishPosts lets the editors publish the posts they reach, and an author
// their own: the form's publishing fields are read-only to anyone else.
func PublishPosts() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		switch user.Role {
		case models.RoleAdmin, models.RoleEditor, models.RoleAuthor:
			return nil
		case models.RoleContributor:
			return auth.Deny(models.Records.Message(ctx, "refusals.editor_publishes"))
		default:
			return auth.Deny(models.Records.Message(ctx, "refusals.publish_own_posts"))
		}
	}
}

// PublishPost lets the editors publish post, and an author their own.
func PublishPost(post *models.Post) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if err := PublishPosts()(ctx, user); err != nil {
			return err
		}
		if !user.Role.CanEdit() && post.UserID != user.ID {
			return auth.Deny(models.Records.Message(ctx, "refusals.publish_own_posts"))
		}

		return nil
	}
}

// ChangeAuthor lets the editors hand a post to another writer.
func ChangeAuthor(*models.Post) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role.CanEdit() {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.editor_hands_over"))
	}
}

// FeaturePosts lets the editors pin a post to the home page.
func FeaturePosts() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role.CanEdit())
	}
}

// ReadPostsOnly holds for the board's viewers, who read the posts list
// without acting on it.
func ReadPostsOnly() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleViewer)
	}
}

// AssignReviewer lets the editors choose a post's reviewer.
func AssignReviewer() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if !user.Role.CanEdit() {
			return auth.Deny(models.Records.Message(ctx, "refusals.editor_chooses_reviewer"))
		}
		return nil
	}
}

// ShareViewsOfPosts lets the editors share their views of the posts with
// the newsroom, such as the week's tutorials that the desk works through.
func ShareViewsOfPosts() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role.CanEdit())
	}
}

// ViewFee lets the admins see what the magazine pays for a post.
func ViewFee() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.IsAdmin())
	}
}

func writes(user *models.User, post *models.Post) bool {
	return user.Role.CanEdit() || (user.Role.IsWriter() && post.UserID == user.ID)
}

// SyncPartnerFeed lets the editors file the syndication partners' new
// articles as drafts.
func SyncPartnerFeed() auth.Ability[models.User] {
	return editors("refusals.editor_syncs_feed")
}
