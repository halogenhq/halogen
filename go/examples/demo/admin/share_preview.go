package admin

import (
	"context"
	"time"

	"go.laravel.com/urls"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// SharePreview makes a signed link to an unpublished post that works for a
// week, which its writer sends to whoever they interviewed to check their
// quotes. The link shows once, in a dialog that copies it, and no log keeps
// it: whoever holds it reads the post.
type SharePreview struct{}

// Definition shows the action on an unpublished post, and lets it reveal the
// link.
func (SharePreview) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Share preview").PastLabel("Shared a preview").
		Icon(schema.IconLink).
		VisibleFunc(func(post *models.Post) bool { return !post.Published }).
		Reveals()
}

// Authorize lets whoever edits the post share it.
func (SharePreview) Authorize(ctx context.Context, user *models.User, post *models.Post) error {
	return policies.UpdatePost(post)(ctx, user)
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
