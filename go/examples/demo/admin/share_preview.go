package admin

import (
	"context"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/feature"
	"go.laravel.com/lang"
	"go.laravel.com/urls"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"demo/features"
	"demo/models"
	"demo/policies"
)

// SharePreview makes a signed link to an unpublished post that works for a
// week, which its writer sends to whoever they interviewed to check their
// quotes. The link shows once, in a dialog that copies it, and no log keeps
// it: whoever holds it reads the post, so a writer makes one once the
// editor-in-chief opened shared previews to them.
type SharePreview struct{}

// Definition shows the action on an unpublished post, and lets it reveal the
// link.
func (SharePreview) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Share preview").PastLabel("Shared a preview").
		Icon(schema.IconLink).
		VisibleFunc(func(post *models.Post) bool { return !post.Published }).
		Reveals()
}

// Authorize lets whoever edits the post share it, where the flag is on for
// them.
func (SharePreview) Authorize(ctx context.Context, user *models.User, post *models.Post) error {
	if err := policies.UpdatePost(post)(ctx, user); err != nil {
		return err
	}
	open, err := feature.For(user).Active(ctx, features.SharedPreviews)
	if err != nil {
		return err
	}
	if !open {
		return auth.Deny(lang.Get(ctx, "The editor-in-chief hasn't opened shared previews to you"))
	}

	return nil
}

// Handle makes the link.
func (SharePreview) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) (*action.Result, error) {
	link, err := urls.TemporarySignedRoute(ctx, "posts.preview", 7*24*time.Hour, post.ID)
	if err != nil {
		return nil, err
	}

	return action.Reveal(action.NewRevealedValues("Preview link").
		Description("Anyone with the link can read the post for a week").
		Value("Link", link)), nil
}
