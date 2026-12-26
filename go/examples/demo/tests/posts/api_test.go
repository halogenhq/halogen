package posts

import (
	"context"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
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

// digestPage is what the digest reads of a page of posts.
type digestPage struct {
	Data []struct {
		Title string `json:"title"`
	} `json:"data"`
	CurrentPage  int    `json:"current_page"`
	Total        int    `json:"total"`
	FirstPageURL string `json:"first_page_url"`
	Groups       []any  `json:"groups"`
	Summaries    any    `json:"summaries"`
}

func etagOf(t *testing.T, api *halogentest.API, post models.Post) string {
	t.Helper()
	etag := api.Get("posts", post.ID).AssertOK().Header.Get("ETag")
	if etag == "" {
		t.Fatal("the post has no ETag")
	}

	return etag
}

func TestTheWeeklyDigestListsThePublishedPostsBySectionWithoutTheirFees(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	if dialect := db.From(ctx).Dialect(); dialect == db.MySQL || dialect == db.MariaDB {
		t.Skip("InnoDB's full-text index finds committed rows alone, and each test runs in a transaction that never commits")
	}
	admin := tests.Staff(t, ctx, models.RoleAdmin)
	news, reviews := filedUnder(t, ctx, "Zephyr news"), filedUnder(t, ctx, "Zephyr reviews")
	digested(t, ctx, "Zephyr 1.92 lands", news, 2_000_000)
	digested(t, ctx, "A week with Zephyr", reviews, 3_000_000)
	still := models.Post{PublicationID: tests.Forge(t, ctx).ID, UserID: admin.ID, Title: "Zephyr is still a draft", Slug: "zephyr-draft", Fee: new(int64(1_000_000))}
	if err := model.Create(ctx, &still); err != nil {
		t.Fatal(err)
	}
	api := halogentest.NewAPI(t, client, "admin", forgeAPI, admin)

	query := "filter%5Bpublished%5D=true&search=Zephyr&sort=-published_at&group=category__name&summaries=true"
	response := api.Request(http.MethodGet, "/posts?"+query, nil).AssertOK().AssertHeader("Cache-Control", "private, no-cache")
	page := response.JSON[digestPage]()
	var titles []string
	for _, post := range page.Data {
		titles = append(titles, post.Title)
	}
	slices.Sort(titles)
	if !slices.Equal(titles, []string{"A week with Zephyr", "Zephyr 1.92 lands"}) {
		t.Errorf("the digest lists %q", titles)
	}
	// The framework's paginator, as it is, with the sections beside it.
	if page.CurrentPage != 1 || page.Total != 2 {
		t.Errorf("the page is %d of a total of %d", page.CurrentPage, page.Total)
	}
	for parameter := range strings.SplitSeq(query, "&") {
		if !strings.Contains(page.FirstPageURL, parameter) {
			t.Errorf("the first page %s leaves out %s", page.FirstPageURL, parameter)
		}
	}
	if len(page.Groups) != 2 {
		t.Errorf("the page has %d sections: %s", len(page.Groups), response.Body)
	}
	// An admin budgets the fees in the panel, never through a script: there
	// is nothing to sum.
	if page.Summaries != nil {
		t.Errorf("the page sums %v", page.Summaries)
	}
	for _, kept := range []string{"fee", "$title"} {
		if strings.Contains(response.Body, kept) {
			t.Errorf("the page names %s: %s", kept, response.Body)
		}
	}
}

func TestAScriptCantSortFilterOrGroupPostsByTheirFees(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	api := halogentest.NewAPI(t, client, "admin", forgeAPI, tests.Staff(t, ctx, models.RoleAdmin))

	for _, query := range []string{"sort=fee", "filter%5Bfee%5D=100", "group=fee", "tab=archive", "lens=archive", "tab=drafts&lens=by-editors"} {
		response := api.Request(http.MethodGet, "/posts?"+query, nil)
		halogentest.AssertProblemStatus(t, response, http.StatusUnprocessableEntity)
		// A query string's parameter has no JSON Pointer: the detail names it.
		if strings.Contains(response.Body, `"pointer"`) {
			t.Errorf("%s: %s", query, response.Body)
		}
	}
	post := digested(t, ctx, "Zephyr 1.92 lands", filedUnder(t, ctx, "Zephyr news"), 2_000_000)
	read := api.Get("posts", post.ID).AssertOK().JSON[map[string]any]()
	if _, ok := read["fee"]; ok || read["title"] != "Zephyr 1.92 lands" {
		t.Errorf("the post reads %v", read)
	}
}

func TestAPostAnswersItsVersionAsItsETagAnd304WhileItHolds(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := digested(t, ctx, "Zephyr 1.92 lands", nil, 0)
	api := halogentest.NewAPI(t, client, "admin", forgeAPI, tests.Staff(t, ctx, models.RoleEditor))

	read := api.Get("posts", post.ID).AssertOK()
	etag := read.Header.Get("ETag")
	if !strings.HasPrefix(etag, `"`) || !strings.HasSuffix(etag, `"`) {
		t.Errorf("the ETag %s isn't a strong tag", etag)
	}
	if _, ok := read.JSON[map[string]any]()["version"]; ok {
		t.Error("the post carries its version beside the ETag")
	}

	again := api.WithHeader("If-None-Match", etag).Get("posts", post.ID).AssertNotModified().AssertHeader("ETag", etag)
	if again.Body != "" {
		t.Errorf("the 304 has a body: %s", again.Body)
	}
	api.WithHeader("If-None-Match", `"another"`).Get("posts", post.ID).AssertOK()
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

func TestAnInvalidTitleAndAFeeAreEachNamedByTheirPointer(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := digested(t, ctx, "Zephyr 1.92 lands", nil, 0)
	api := halogentest.NewAPI(t, client, "admin", forgeAPI, tests.Staff(t, ctx, models.RoleEditor)).Scopes(ai.ScopeRead, ai.ScopeWrite)
	versioned := api.WithHeader("If-Match", etagOf(t, api, post))

	halogentest.AssertProblem(t, versioned.Patch("posts", post.ID, map[string]any{"seo_title": strings.Repeat("x", 256)}), http.StatusUnprocessableEntity, "/seo_title")
	// The fee is no field of a script's write, whatever it sends.
	halogentest.AssertProblem(t, versioned.Patch("posts", post.ID, map[string]any{"fee": 1}), http.StatusUnprocessableEntity, "/fee")
	if fee := client.Find[models.Post](post.ID).Fee; fee == nil || *fee != 0 {
		t.Errorf("the post's fee is %v", fee)
	}
}

func TestTheAPICreatesAndDeletesNoPostAndAReadTokenWritesNone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	post := digested(t, ctx, "Zephyr 1.92 lands", nil, 0)
	api := halogentest.NewAPI(t, client, "admin", forgeAPI, editor).Scopes(ai.Scopes()...)

	halogentest.AssertProblemStatus(t, api.Post("posts", map[string]any{"title": "From a script"}), http.StatusNotFound)
	halogentest.AssertProblemStatus(t, api.WithHeader("If-Match", "*").Delete("posts", post.ID), http.StatusNotFound)
	put := api.Request(http.MethodPut, "/posts/"+strconv.FormatInt(post.ID, 10), map[string]any{})
	halogentest.AssertProblemStatus(t, put, http.StatusMethodNotAllowed)
	put.AssertHeader("Allow", "GET, HEAD, PATCH, DELETE")

	reader := halogentest.NewAPI(t, client, "admin", forgeAPI, editor)
	refused := reader.WithHeader("If-Match", "*").Patch("posts", post.ID, map[string]any{"seo_title": "Nope"})
	halogentest.AssertProblemStatus(t, refused, http.StatusForbidden)
	if challenge := refused.Header.Get("WWW-Authenticate"); !strings.Contains(challenge, `error="insufficient_scope"`) || !strings.Contains(challenge, `scope="write"`) {
		t.Errorf("the refusal challenges with %q", challenge)
	}
	if got := client.Find[models.Post](post.ID).SEOTitle; got != nil {
		t.Errorf("the refused write left the SEO title %q", *got)
	}
}
