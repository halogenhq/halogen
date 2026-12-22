package posts

import (
	"fmt"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/model"

	"demo/models"
	"demo/tests"
)

func TestTheSectionsListDrawsTheirPostsPerWeekInOneQuery(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	ctx := client.Context()
	forge, editor := tests.Forge(t, ctx), tests.Staff(t, ctx, models.RoleEditor)
	section := func(slug string, published ...time.Time) models.Category {
		category := models.Category{PublicationID: forge.ID, Name: slug, Slug: slug}
		if err := model.Create(ctx, &category); err != nil {
			t.Fatal(err)
		}
		for n, at := range published {
			post := models.Post{
				PublicationID: forge.ID, UserID: editor.ID, CategoryID: &category.ID, Title: fmt.Sprintf("%s %d", slug, n),
				Stage: models.StageReady, Published: true, PublishedAt: &at,
			}
			if err := model.Create(ctx, &post); err != nil {
				t.Fatal(err)
			}
		}

		return category
	}
	now, week := time.Now(), 7*24*time.Hour
	busy := section("busy", now, now, now.Add(-2*week), now.Add(-40*week))
	trashed := section("trashed", now)
	if _, err := model.Query[models.Post]().WhereEq("category_id", trashed.ID).Delete(ctx); err != nil {
		t.Fatal(err)
	}
	log.take()

	rows := tests.As(t, client, models.RoleEditor).Get("/admin/forge/categories").AssertOK().Prop[[]struct {
		Slug  string    `json:"slug"`
		Posts []float64 `json:"posts_trend_published_at"`
	}]("records.data")
	drawn := map[string][]float64{}
	for _, row := range rows {
		drawn[row.Slug] = row.Posts
	}
	if got := drawn[busy.Slug]; !slices.Equal(got, []float64{0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 2}) {
		t.Errorf("the busy section draws %v", got)
	}
	if got := drawn[trashed.Slug]; !slices.Equal(got, make([]float64, 12)) {
		t.Errorf("a section draws %v of a post in the trash", got)
	}
	trends := 0
	for _, sql := range log.take() {
		if strings.Contains(sql, "halogen_buckets") {
			trends++
		}
	}
	if trends != 1 {
		t.Errorf("the list reads its sections' posts per week in %d queries, not 1", trends)
	}
}
