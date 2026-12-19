package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// Feature pins a published post to the top of the home page, or takes it
// down: one action whose trigger reads Feature or Unfeature by the post.
// Writers see it too, and learn who features posts when they click it.
type Feature struct{}

// Definition words the trigger by whether the post is featured.
func (Feature) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label(newsroom.Words.Label("posts.feature")).
		LabelFunc(func(_ context.Context, post *models.Post) i18n.Label {
			if post.Featured {
				return newsroom.Words.Label("posts.unfeature")
			}
			return newsroom.Words.Label("posts.feature")
		}).
		IconFunc(func(post *models.Post) schema.Icon {
			if post.Featured {
				return schema.IconPinOff
			}
			return schema.IconPin
		}).
		ColorFunc(func(post *models.Post) schema.Color {
			if post.Featured {
				return schema.ColorGray
			}
			return schema.ColorPrimary
		}).
		AuthorizationNotification().
		AuthorizationMessage(newsroom.Words.Label("posts.feature_denied")).
		VisibleFunc(func(post *models.Post) bool { return post.Published || post.Featured })
}

// Authorize lets the editors feature posts.
func (Feature) Authorize(ctx context.Context, user *models.User, _ *models.Post) error {
	return policies.FeaturePosts()(ctx, user)
}

// Handle pins the post, or takes it down.
func (Feature) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) (*action.Result, error) {
	featured := !post.Featured
	if err := model.Update(ctx, post, db.Values{"featured": featured}); err != nil {
		return nil, err
	}
	if featured {
		return action.Success(newsroom.Words.Message(ctx, "posts.featured")), nil
	}

	return action.Success(newsroom.Words.Message(ctx, "posts.unfeatured")), nil
}
