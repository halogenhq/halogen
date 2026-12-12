package posts

import (
	"context"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin/widgets"
	"demo/models"
	"demo/tests"
)

// published returns the posts that a chart counts, across its weeks and
// sections.
func published(chart schema.Chart) float64 {
	var sum float64
	for _, dataset := range chart.Datasets {
		for _, week := range dataset.Data {
			sum += week
		}
	}

	return sum
}

// publishNow publishes a new post of writer, filed in no section.
func publishNow(t *testing.T, ctx context.Context, writer *models.User, title string) {
	t.Helper()
	post := models.Post{
		PublicationID: forgeID(t, ctx), UserID: writer.ID, Title: title, Slug: models.Slug(title),
		Published: true, PublishedAt: new(date.Now(ctx).UTC().Add(-time.Minute)),
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
}

func forgeID(t *testing.T, ctx context.Context) int64 {
	t.Helper()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return forge.ID
}

func firstWith(t *testing.T, client *laraveltest.Client, role models.Role) *models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return &user
}

func TestTheChartCountsThePostsTheListShows(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	as := halogentest.ActAsFirst[models.User](t, ctx, "role")
	editor, author := as(client.Client.NewBrowser(), "editor"), as(client.Client.NewBrowser(), "author")
	index := editor.Get("/admin/forge/posts").AssertOK().
		AssertProp("headerWidgets.0.heading", "Published per week").
		AssertProp("headerWidgets.0.whenVisible", true).
		AssertProp("footerWidgets", []any{}).
		AssertPropMissing("widget:posts-per-week")
	before := halogentest.ChartData[widgets.PostsPerWeek](t, index)
	if before.Type != schema.ChartTypeBar || before.Stacked == nil || !*before.Stacked || before.Interval != schema.IntervalWeek || len(before.Labels) != 8 {
		t.Errorf("the chart is a %s over %d %s buckets", before.Type, len(before.Labels), before.Interval)
	}
	// This week is still in progress.
	if before.Partial == nil || !*before.Partial {
		t.Error("the chart's last week isn't partial")
	}
	mineBefore := published(halogentest.ChartData[widgets.PostsPerWeek](t, editor.Get("/admin/forge/posts?filter[mine]=1").AssertOK()))
	theirsBefore := published(halogentest.ChartData[widgets.PostsPerWeek](t, author.Get("/admin/forge/posts").AssertOK()))

	publishNow(t, ctx, firstWith(t, client, models.RoleEditor), "The editor's week")
	publishNow(t, ctx, firstWith(t, client, models.RoleAuthor), "The author's week")

	after := halogentest.ChartData[widgets.PostsPerWeek](t, editor.Get("/admin/forge/posts").AssertOK())
	if got := published(after) - published(before); got != 2 {
		t.Errorf("the chart counts %v more posts, not 2", got)
	}
	if last := after.Datasets[len(after.Datasets)-1]; last.Label != "No section" {
		t.Errorf("the unfiled posts show as %s", last.Label)
	}
	// The "My posts" toggle narrows the chart as it narrows the list.
	if got := published(halogentest.ChartData[widgets.PostsPerWeek](t, editor.Get("/admin/forge/posts?filter[mine]=1").AssertOK())) - mineBefore; got != 1 {
		t.Errorf("the editor's own chart counts %v more posts, not 1", got)
	}
	// A writer's chart counts their own posts alone.
	if got := published(halogentest.ChartData[widgets.PostsPerWeek](t, author.Get("/admin/forge/posts").AssertOK())) - theirsBefore; got != 1 {
		t.Errorf("the author's chart counts %v more posts, not 1", got)
	}
}

func TestTheChartStaysAboveTheList(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	post, err := model.Query[models.Post]().WhereEq("publication_id", forgeID(t, ctx)).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	key := strconv.FormatInt(post.ID, 10)

	// A post's own pages are about the post: they neither list the chart
	// nor compute it, even when a reload asks for it.
	for _, url := range []string{"/admin/forge/posts/" + key + "/edit", "/admin/forge/posts/" + key} {
		editor.Get(url).AssertOK().
			AssertProp("headerWidgets", []any{}).
			AssertPropMissing("widget:posts-per-week").
			ReloadOnly("widget:posts-per-week").AssertOK().
			AssertPropMissing("widget:posts-per-week")
	}
}
