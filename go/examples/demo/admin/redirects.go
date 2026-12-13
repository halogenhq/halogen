package admin

import (
	"context"

	"go.laravel.com/model"

	"demo/models"
)

// postLinks is the magazine's side of the Redirects plugin: the website
// serves a post at the slug of its headline, as the post's model hooks
// write it.
type postLinks struct{}

func (postLinks) TitleField() string { return "title" }

func (postLinks) Slug(title string) string { return models.Slug(title) }

func (postLinks) Slugs(ctx context.Context) ([]string, error) {
	return model.Query[models.Post]().Pluck[string](ctx, "slug")
}
