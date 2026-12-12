package posts

import (
	"context"
	"encoding/json/v2"
	"net/url"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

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
	// The View page shows the cover by its signed URL too.
	shown := as(client.Client.NewBrowser(), "editor").Get("/admin/forge/posts/22").AssertOK().Prop[string]("record.cover")
	if !strings.Contains(shown, "covers/postgres-tuning.jpg") || !strings.Contains(shown, "signature=") {
		t.Errorf("the View page shows the cover at %q", shown)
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

// attached returns the IDs of the images that html holds.
func attached(html string) []string {
	var ids []string
	for _, rest := range strings.Split(html, `data-id="`)[1:] {
		ids = append(ids, rest[:strings.Index(rest, `"`)])
	}

	return ids
}

func TestTheContentHasNoH1AndKeepsItsImagesPrivate(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author")
	content := halogentest.ReadFormPage(t, author.Get("/admin/forge/posts/create").AssertOK()).Field("content")
	tools, _ := json.Marshal(content["toolbarButtons"])
	if content["component"] != "RichEditor" || strings.Contains(string(tools), `"h1"`) || !strings.Contains(string(tools), `"h2"`) {
		t.Errorf("the content is a %v with the tools %s", content["component"], tools)
	}

	image := author.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads", url.Values{"resource": {"posts"}, "field": {"content"}}, webtest.FakeImage("file", "diagram.png", 64, 48)).
		AssertOK().
		JSON[map[string]string]()["token"]
	author.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{
		"title":   "Illustrated",
		"content": `<p onclick="steal()">See:<script>alert(1)</script></p><img src="blob:preview" alt="Diagram" data-id="` + image + `">`,
	}).AssertFound()
	post := titled(t, ctx, "Illustrated")
	ids := attached(*post.Content)
	if len(ids) != 1 || !strings.HasPrefix(ids[0], "posts/") || !strings.HasSuffix(ids[0], ".png") {
		t.Fatalf("the content holds the images %v: %s", ids, *post.Content)
	}
	path := ids[0]
	// Scripts and handlers are stripped, and a private image keeps no URL,
	// which would expire.
	if want := `<p>See:</p><img alt="Diagram" data-id="` + path + `">`; *post.Content != want {
		t.Errorf("the content is %s, not %s", *post.Content, want)
	}
	client.Disk("local").AssertExists(path)

	edit := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	urls := author.Get(edit + "/edit").AssertOK().Prop[map[string]map[string]string]("fileUrls")
	if signed := urls["content"][path]; !strings.Contains(signed, "signature=") {
		t.Errorf("the image's URL is %q", signed)
	}

	// Another post's image, or a forged ID, is refused; an image the content
	// drops is deleted.
	author.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Other"}).AssertFound()
	other := "/admin/forge/posts/" + strconv.FormatInt(titled(t, ctx, "Other").ID, 10)
	for _, id := range []string{path, "forged"} {
		author.WithHeader("Accept", "application/json").
			PatchJSON(other, map[string]any{"title": "Other", "content": `<img data-id="` + id + `">`}).
			AssertUnprocessable().
			AssertInvalidMessage("content", "The selected content is invalid.")
	}
	author.WithoutRedirects().PatchJSON(edit, map[string]any{"title": "Illustrated", "content": "<p>Gone</p>"}).
		AssertRedirect(edit + "/edit")
	client.Disk("local").AssertMissing(path)
}

func postTitle(t *testing.T, ctx context.Context, id int64) string {
	t.Helper()
	post, err := model.Query[models.Post]().WhereEq("id", id).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post.Title
}

func TestASaveOverTheServersLimitSaysHowLargeAnImageMayBe(t *testing.T) {
	client := tests.New(t)
	author := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "author")

	toast := author.Get("/admin/forge/posts/create").AssertOK().Prop[schema.ErrorNotification]("panel.errorNotifications.413")
	if toast.Title != "Too large to save" || toast.Body == nil || *toast.Body != "Images must be under 16 MB: export a smaller one and try again." {
		t.Errorf("a save over the limit shows %+v", toast)
	}
}
