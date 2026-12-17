package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"demo/models"
)

// The website serves a post at the slug of its headline, as the post's model hooks write it.
type postLinks struct{}

func (postLinks) TitleField() string { return "title" }

func (postLinks) Slug(title string) string { return models.Slug(title) }

func (postLinks) Slugs(ctx context.Context) ([]string, error) {
	return model.Query[models.Post]().Pluck[string](ctx, "slug")
}

// The titles alone: a model's query would read each post's article too.
func (postLinks) Titles(ctx context.Context, ids []int64) (map[int64]string, error) {
	posts, err := db.Table("posts").Select("id", "title").WhereIn("id", ids).Get[struct {
		ID    int64
		Title string
	}](ctx)
	if err != nil {
		return nil, err
	}
	titles := make(map[int64]string, len(posts))
	for _, post := range posts {
		titles[post.ID] = post.Title
	}

	return titles, nil
}
