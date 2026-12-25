package admin

import (
	"context"

	"go.laravel.com/db"

	"demo/models"
)

// The website serves a post under the slug of its title and that of its headline, as the post's model hooks write it.
type postLinks struct{}

func (postLinks) TitleField() string { return "title" }

func (postLinks) LinkEnding(ctx context.Context, id int64, title string) (string, error) {
	publication, err := db.Table("posts").Join("publications", "publications.id", "=", "posts.publication_id").
		WhereEq("posts.id", id).Value[string](ctx, "publications.slug")

	return publication + "/" + models.Slug(title), err
}

func (postLinks) LinkEndings(ctx context.Context) ([]string, error) {
	posts, err := db.Table("posts").Join("publications", "publications.id", "=", "posts.publication_id").
		Select("publications.slug as publication", "posts.slug as slug").Get[struct{ Publication, Slug string }](ctx)
	endings := make([]string, len(posts))
	for i, post := range posts {
		endings[i] = post.Publication + "/" + post.Slug
	}

	return endings, err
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
