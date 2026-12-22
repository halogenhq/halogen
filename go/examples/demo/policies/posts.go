package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewAnyPosts lets every staff member list the posts.
var ViewAnyPosts = ability.New("PostPolicy", "view_any", allow)

// ViewPost lets the staff but contributors open a post's View page, which
// would show a contributor a licensed cover they may not use.
var ViewPost = ability.NewRecord("PostPolicy", "view", func(_ context.Context, user *models.User, _ *models.Post) error {
	return auth.Allow(user.Role != models.RoleContributor)
})

// CreatePost lets the editors and the writers write a post.
var CreatePost = ability.New("PostPolicy", "create", func(ctx context.Context, user *models.User) error {
	if user.Role.CanEdit() || user.Role.IsWriter() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "You don't write posts."))
})

// UpdatePost lets the editors edit any post, and a writer their own.
var UpdatePost = ability.NewRecord("PostPolicy", "update", func(ctx context.Context, user *models.User, post *models.Post) error {
	if writes(user, post) {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "You can only edit your own posts."))
})

// DeletePost lets the editors delete any post, and a writer their own, once
// it's unpublished.
var DeletePost = ability.NewRecord("PostPolicy", "delete", func(ctx context.Context, user *models.User, post *models.Post) error {
	switch {
	case post.Published:
		return auth.Deny(lang.Get(ctx, "Unpublish the post before deleting it."))
	case writes(user, post):
		return nil
	default:
		return auth.Deny(lang.Get(ctx, "You can only delete your own posts."))
	}
})

// PublishPosts lets the editors publish the posts they reach, and an author
// their own: the form's publishing fields are read-only to anyone else.
var PublishPosts = ability.New("PostPolicy", "publish_posts", func(ctx context.Context, user *models.User) error {
	switch user.Role {
	case models.RoleAdmin, models.RoleEditor, models.RoleAuthor:
		return nil
	case models.RoleContributor:
		return auth.Deny(lang.Get(ctx, "An editor publishes your posts."))
	default:
		return auth.Deny(lang.Get(ctx, "You can only publish your own posts."))
	}
})

// PublishPost lets the editors publish post, and an author their own.
var PublishPost = ability.NewRecord("PostPolicy", "publish", func(ctx context.Context, user *models.User, post *models.Post) error {
	if err := PublishPosts()(ctx, user); err != nil {
		return err
	}
	if !user.Role.CanEdit() && post.UserID != user.ID {
		return auth.Deny(lang.Get(ctx, "You can only publish your own posts."))
	}

	return nil
})

// ChangeAuthor lets the editors hand a post to another writer.
var ChangeAuthor = ability.NewRecord("PostPolicy", "change_author", func(ctx context.Context, user *models.User, _ *models.Post) error {
	if user.Role.CanEdit() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "An editor hands posts over."))
})

// FeaturePosts lets the editors pin a post to the home page.
var FeaturePosts = ability.New("PostPolicy", "feature", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role.CanEdit())
})

// ReadPostsOnly holds for the board's viewers, who read the posts list
// without acting on it.
func ReadPostsOnly() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleViewer)
	}
}

// AssignReviewer lets the editors choose a post's reviewer.
var AssignReviewer = ability.New("PostPolicy", "assign_reviewer", func(ctx context.Context, user *models.User) error {
	if !user.Role.CanEdit() {
		return auth.Deny(lang.Get(ctx, "An editor chooses the reviewer."))
	}
	return nil
})

// ShareViewsOfPosts lets the editors share their views of the posts with
// the newsroom, such as the week's tutorials that the desk works through.
var ShareViewsOfPosts = ability.New("PostPolicy", "share_views", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role.CanEdit())
})

// ViewFee lets the admins see what the magazine pays for a post.
var ViewFee = ability.New("PostPolicy", "view_fee", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.IsAdmin())
})

func writes(user *models.User, post *models.Post) bool {
	return user.Role.CanEdit() || (user.Role.IsWriter() && post.UserID == user.ID)
}

// SyncPartnerFeed lets the editors file the syndication partners' new
// articles as drafts.
var SyncPartnerFeed = ability.New("PostPolicy", "sync_partner_feed", editors("An editor syncs the partner feed."))
