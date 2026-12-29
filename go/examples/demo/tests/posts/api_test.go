package posts

import (
	"context"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/eventtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// The posts through the newsroom's HTTP API: the weekly digest's list of the
// week's published posts by section, the search-engine script's rewrite of a
// post's SEO title, which carries the post's ETag so that it never overwrites
// an editor's save, and the writers' fees, which no script reads, sorts,
// filters or sums, an admin's included.

const forgeAPI = "/admin/forge/api"

// digested stores a published post of The Forge's called title, filed under
// category, which paid its writer fee.
func digested(t *testing.T, ctx context.Context, title string, category *models.Category, fee int64) models.Post {
	t.Helper()
	post := models.Post{
		PublicationID: tests.Forge(t, ctx).ID, UserID: tests.Staff(t, ctx, models.RoleAuthor).ID, Title: title, Slug: models.Slug(title),
		Published: true, PublishedAt: new(date.Now(ctx).UTC().Add(-time.Hour)), Fee: &fee,
	}
	if category != nil {
		post.CategoryID = &category.ID
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	return post
}

// filedUnder stores The Forge's section called name.
func filedUnder(t *testing.T, ctx context.Context, name string) *models.Category {
	t.Helper()
	category := models.Category{PublicationID: tests.Forge(t, ctx).ID, Name: name, Slug: strings.ToLower(name)}
	if err := model.Create(ctx, &category); err != nil {
		t.Fatal(err)
	}

	return &category
}

func etagOf(t *testing.T, api *halogentest.API, post models.Post) string {
	t.Helper()
	etag := api.Get("posts", post.ID).AssertOK().Header.Get("ETag")
	if etag == "" {
		t.Fatal("the post has no ETag")
	}

	return etag
}

func TestTheSEOScriptRewritesATitleOnlyOverTheVersionItRead(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := digested(t, ctx, "Zephyr 1.92 lands", nil, 0)
	api := halogentest.NewAPI(t, client, "admin", forgeAPI, tests.Staff(t, ctx, models.RoleEditor)).Scopes(ai.ScopeRead, ai.ScopeWrite)
	events := eventtest.New(client)
	etag := etagOf(t, api, post)

	// Without the version it read, the write could overwrite a save that it
	// never saw.
	halogentest.AssertPreconditionRequired(t, api.Patch("posts", post.ID, map[string]any{"seo_title": "Zephyr 1.92: what changes"}))

	saved := api.WithHeader("If-Match", etag).Patch("posts", post.ID, map[string]any{"seo_title": "Zephyr 1.92: what changes"}).AssertOK()
	if got := saved.JSON[map[string]any]()["seo_title"]; got != "Zephyr 1.92: what changes" {
		t.Errorf("the saved post's SEO title is %v", got)
	}
	// The script's save is the edit page's: its hooks, its event and its log.
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool {
		return e.Resource == "posts" && e.Origin.Kind == schema.ActivityOriginKindAPI && e.Origin.Client != "" && e.Origin.Token != "" &&
			slices.ContainsFunc(e.Changes, func(change halogen.FieldChange) bool { return change.Field == "seo_title" })
	})
	current := saved.Header.Get("ETag")
	if current == etag {
		t.Error("the save kept the ETag")
	}
	if got := client.Find[models.Post](post.ID).SEOTitle; got == nil || *got != "Zephyr 1.92: what changes" {
		t.Errorf("the post's SEO title is %v", got)
	}

	// A second run of the script still holds the old version: it reads the
	// post again first.
	stale := api.WithHeader("If-Match", etag).Patch("posts", post.ID, map[string]any{"seo_title": "Something else"})
	halogentest.AssertPreconditionFailed(t, stale)
	stale.AssertHeader("ETag", current)
	record := stale.JSON[struct {
		Record map[string]any `json:"record"`
	}]().Record
	if _, ok := record["fee"]; ok || record["seo_title"] != "Zephyr 1.92: what changes" {
		t.Errorf("the 412 carries the post as %v", record)
	}
	if got := client.Find[models.Post](post.ID).SEOTitle; got == nil || *got != "Zephyr 1.92: what changes" {
		t.Errorf("the stale write left the SEO title %v", got)
	}
}
