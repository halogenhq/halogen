package posts

import (
	"context"
	"net/url"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// uploadCover uploads a cover of width by height pixels for a new post as
// browser, and returns its token.
func uploadCover(t *testing.T, browser *webtest.Client, width, height int) string {
	t.Helper()
	response := browser.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads", url.Values{"resource": {"posts"}, "field": {"cover"}}, webtest.FakeImage("file", "cover.png", width, height)).
		AssertOK()

	return response.JSON[map[string]string]()["token"]
}

// waiting returns the uploads that wait on the local disk for a save.
func waiting(t *testing.T, ctx context.Context) []string {
	t.Helper()
	var paths []string
	for path, err := range storage.Use("local").AllFiles(ctx, "halogen-tmp") {
		if err != nil {
			t.Fatal(err)
		}
		paths = append(paths, path)
	}

	return paths
}

func titled(t *testing.T, ctx context.Context, title string) models.Post {
	t.Helper()
	post, err := model.Query[models.Post]().WhereEq("title", title).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post
}

func TestACoverWaitsForTheSaveThatStoresItAmongTheCovers(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author")

	token := uploadCover(t, author, 640, 360)
	if len(waiting(t, ctx)) != 1 {
		t.Fatalf("the upload waits as %v, not as one file", waiting(t, ctx))
	}
	author.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Covered", "cover": token, "cover_licensed": true}).AssertFound()

	post := titled(t, ctx, "Covered")
	if post.Cover == nil || !strings.HasPrefix(*post.Cover, "covers/") || !strings.HasSuffix(*post.Cover, ".png") {
		t.Fatalf("the post's cover is %v, not a PNG among the covers", post.Cover)
	}
	client.Disk("local").AssertExists(*post.Cover)
	if left := waiting(t, ctx); len(left) > 0 {
		t.Errorf("the save left its upload waiting: %v", left)
	}
}

func TestACoverSavesOnlyFromTheSessionThatUploadedItWithinItsDay(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	as := halogentest.ActAsFirst[models.User](t, ctx, "role")
	author := as(client.Client.NewBrowser(), "author")
	token := uploadCover(t, author, 640, 360)

	// Another session of the same writer, or another post's stored cover,
	// is no cover of this save.
	as(client.Client.NewBrowser(), "author").PostJSON("/admin/forge/posts", map[string]any{"title": "Elsewhere", "cover": token, "cover_licensed": true}).
		AssertUnprocessable().
		AssertInvalidMessage("cover", "The selected cover is invalid.")
	author.PostJSON("/admin/forge/posts", map[string]any{"title": "Borrowed", "cover": "covers/postgres-tuning.jpg", "cover_licensed": true}).
		AssertUnprocessable().
		AssertInvalidMessage("cover", "The selected cover is invalid.")

	client.Travel(25 * time.Hour)
	author.PostJSON("/admin/forge/posts", map[string]any{"title": "Late", "cover": token, "cover_licensed": true}).
		AssertUnprocessable().
		AssertInvalid("cover")
	if len(waiting(t, ctx)) != 1 {
		t.Error("a refused save took the upload")
	}
}

func TestACoverTooNarrowForTheWebsiteIsRefusedWithTheFieldsLabel(t *testing.T) {
	client := tests.New(t)
	author := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "author")

	author.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads", url.Values{"resource": {"posts"}, "field": {"cover"}}, webtest.FakeImage("file", "thumbnail.png", 320, 180)).
		AssertUnprocessable().
		AssertInvalidMessage("file", "The cover field must be at least 640 pixels wide.")
	author.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads", url.Values{"resource": {"posts"}, "field": {"title"}}, webtest.FakeImage("file", "cover.png", 640, 360)).
		AssertNotFound()
}

func TestTheListShowsALicensedCoverOnlyToWhomMayViewThePost(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	as := halogentest.ActAsFirst[models.User](t, ctx, "role")
	cover := func(persona string) any {
		rows := as(client.Client.NewBrowser(), persona).Get("/admin/forge/posts?search=" + url.QueryEscape(postTitle(t, ctx, 22))).
			AssertOK().
			Prop[[]map[string]any]("records.data")
		for _, row := range rows {
			if row["id"] == float64(22) {
				return row["cover"]
			}
		}
		t.Fatalf("the %s's list has no post 22", persona)
		return nil
	}

	if url, ok := cover("editor").(string); !ok || !strings.Contains(url, "covers/postgres-tuning.jpg") {
		t.Errorf("the editor's list shows the cover at %v, not its signed URL", url)
	}
	if url := cover("contributor"); url != nil {
		t.Errorf("the contributor's list shows the licensed cover at %v", url)
	}
}

func TestDeletingAPostTakesItsCoverOffThePrivateDisk(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author")
	token := uploadCover(t, author, 640, 360)
	author.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Withdrawn", "cover": token, "cover_licensed": true}).AssertFound()
	post := titled(t, ctx, "Withdrawn")
	client.Disk("local").AssertExists(*post.Cover)

	author.WithoutRedirects().PostJSON("/admin/forge/posts/"+strconv.FormatInt(post.ID, 10)+"/actions/delete", map[string]any{}).AssertFound()
	client.Disk("local").AssertMissing(*post.Cover)
}

func postTitle(t *testing.T, ctx context.Context, id int64) string {
	t.Helper()
	post, err := model.Query[models.Post]().WhereEq("id", id).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post.Title
}
