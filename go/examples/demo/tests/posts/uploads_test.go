package posts

import (
	"context"
	"encoding/json/v2"
	"net/url"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/str"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func uploadCover(t *testing.T, browser *webtest.Client, width, height int) string {
	t.Helper()
	response := browser.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads?"+url.Values{"resource": {"posts"}, "field": {"cover"}}.Encode(), nil, webtest.FakeImage("file", "cover.png", width, height)).
		AssertOK()

	return response.JSON[map[string]string]()["token"]
}

// They wait on the local disk.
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
	author := tests.As(t, client, models.RoleAuthor)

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
	author := tests.As(t, client, models.RoleAuthor)
	token := uploadCover(t, author, 640, 360)

	// Another session of the same writer, or another post's stored cover,
	// is no cover of this save.
	tests.As(t, client, models.RoleAuthor).PostJSON("/admin/forge/posts", map[string]any{"title": "Elsewhere", "cover": token, "cover_licensed": true}).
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
	author := tests.As(t, client, models.RoleAuthor)

	author.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads?"+url.Values{"resource": {"posts"}, "field": {"cover"}}.Encode(), nil, webtest.FakeImage("file", "thumbnail.png", 320, 180)).
		AssertUnprocessable().
		AssertInvalidMessage("file", "The cover field must be at least 640 pixels wide.")
	author.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads?"+url.Values{"resource": {"posts"}, "field": {"title"}}.Encode(), nil, webtest.FakeImage("file", "cover.png", 640, 360)).
		AssertNotFound()
}

// A cover cut off inside its file, which the server refuses with a 400 once
// it reads it.
const cutOff = "--halogen\r\nContent-Disposition: form-data; name=\"file\"; filename=\"cover.png\"\r\n\r\nPNG"

func TestAViewerIsRefusedBeforeTheUploadReadsTheirFile(t *testing.T) {
	client := tests.New(t)
	upload := func(role models.Role) *webtest.Response {
		return tests.As(t, client, role).WithHeader("Accept", "application/json").
			PostBody("/admin/forge/uploads?resource=posts&field=cover", "multipart/form-data; boundary=halogen", []byte(cutOff))
	}

	// The viewer's refusal comes before the body, which the author's upload
	// reads and finds cut off.
	upload(models.RoleViewer).AssertForbidden()
	upload(models.RoleAuthor).AssertStatus(400)
}

func TestTheListShowsALicensedCoverOnlyToWhomMayViewThePost(t *testing.T) {
	client := tests.New(t)
	cover := func(role models.Role) any {
		rows := tests.As(t, client, role).Get("/admin/forge/posts?search=" + url.QueryEscape(client.Find[models.Post](22).Title)).
			AssertOK().
			Prop[[]map[string]any]("records.data")
		for _, row := range rows {
			if row["id"] == float64(22) {
				return row["cover"]
			}
		}
		t.Fatalf("the %s's list has no post 22", role)
		return nil
	}

	client.TravelTo(time.Date(2026, time.December, 28, 9, 1, 12, 0, time.UTC))
	shown, ok := cover(models.RoleEditor).(string)
	if !ok || !strings.Contains(shown, "covers/postgres-tuning.jpg") {
		t.Errorf("the editor's list shows the cover at %v, not its signed URL", shown)
	}
	// A list that loads again keeps the URL, and with it the browser's image.
	client.Travel(3 * time.Minute)
	if again := cover(models.RoleEditor); again != shown {
		t.Errorf("the cover moved from %s to %v", shown, again)
	}
	if url := cover(models.RoleContributor); url != nil {
		t.Errorf("the contributor's list shows the licensed cover at %v", url)
	}
	// The View page shows the cover by its signed URL too, once its file is
	// on the disk.
	if err := storage.Use("local").Put(client.Context(), "covers/postgres-tuning.jpg", []byte("pixels")); err != nil {
		t.Fatal(err)
	}
	shown = tests.As(t, client, models.RoleEditor).Get("/admin/forge/posts/22").AssertOK().Prop[string]("record.cover")
	if !strings.Contains(shown, "covers/postgres-tuning.jpg") || !strings.Contains(shown, "signature=") {
		t.Errorf("the View page shows the cover at %q", shown)
	}
}

func TestDeletingAPostTakesItsCoverAndLeavesItsImagesToTheLibrary(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := tests.As(t, client, models.RoleAuthor)
	token := uploadCover(t, author, 640, 360)
	author.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Withdrawn", "cover": token, "cover_licensed": true}).AssertFound()
	post := titled(t, ctx, "Withdrawn")
	image := "posts/" + str.Random(40) + ".png"
	if err := storage.Use("local").Put(ctx, image, []byte("image")); err != nil {
		t.Fatal(err)
	}
	if err := model.Update(ctx, &post, db.Values{"content": `<p>The kernel.</p><img src="" data-id="` + image + `">`}); err != nil {
		t.Fatal(err)
	}
	client.Disk("local").AssertExists(*post.Cover)

	author.WithoutRedirects().PostJSON("/admin/forge/posts/"+strconv.FormatInt(post.ID, 10)+"/actions/delete", map[string]any{}).AssertFound()
	client.Disk("local").AssertMissing(*post.Cover).AssertExists(image)
}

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
	author := tests.As(t, client, models.RoleAuthor)
	content := halogentest.ReadFormPage(t, author.Get("/admin/forge/posts/create").AssertOK()).Field("content")
	tools, _ := json.Marshal(content["toolbarButtons"])
	if content["component"] != "RichEditor" || strings.Contains(string(tools), `"h1"`) || !strings.Contains(string(tools), `"h2"`) {
		t.Errorf("the content is a %v with the tools %s", content["component"], tools)
	}

	image := author.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads?"+url.Values{"resource": {"posts"}, "field": {"content"}}.Encode(), nil, webtest.FakeImage("file", "diagram.png", 64, 48)).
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
			WithHeader("If-Match", "*").PatchJSON(other, map[string]any{"title": "Other", "content": `<img data-id="` + id + `">`}).
			AssertUnprocessable().
			AssertInvalidMessage("content", "The selected content is invalid.")
	}
	author.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(edit, map[string]any{"title": "Illustrated", "content": "<p>Gone</p>"}).
		AssertRedirect(edit + "/edit")
	client.Disk("local").AssertMissing(path)
}
