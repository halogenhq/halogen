package comments

import (
	"fmt"
	"slices"
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/model"
	"go.laravel.com/storage"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/stores"
	"demo/tests"
)

func TestThePhotoDeskUsesTheFileNameToBreakTiesAcrossPages(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	for i := range 27 {
		if err := storage.Use("local").Put(ctx, fmt.Sprintf("posts/slide-%02d.PNG", i), []byte("slide")); err != nil {
			t.Fatal(err)
		}
	}
	for _, name := range []string{".slide.jpg", "slide.txt", "drafts/slide.jpg"} {
		if err := storage.Use("local").Put(ctx, "posts/"+name, []byte("slide")); err != nil {
			t.Fatal(err)
		}
	}
	for i, title := range []string{"forge", "anvil"} {
		page := editor.Get(fmt.Sprintf("/admin/%s/media?sort=-size&search=%%20SLIDE%%20&per_page=3&page=%d", title, i+1)).AssertOK()
		rows := page.Prop[[]stores.MediaFile]("records.data")
		if page.Prop[int]("records.total") != 27 || len(rows) != min(25, 27-25*i) {
			t.Fatalf("page %d: %v", i+1, rows)
		}
		for j, row := range rows {
			if row.Name != fmt.Sprintf("slide-%02d.PNG", i*25+j) || row.Size != 5 {
				t.Errorf("row %d: %+v", j, row)
			}
		}
	}
}

func TestThePhotoDeskWeighsTheFilesThatItsSearchFinds(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	slides := func(from, to int) {
		t.Helper()
		for i := from; i < to; i++ {
			if err := storage.Use("local").Put(ctx, fmt.Sprintf("posts/slide-%02d.PNG", i), []byte("slide")); err != nil {
				t.Fatal(err)
			}
		}
	}
	const list = "/admin/forge/media?search=SLIDE&per_page=25"

	// One page holds the three slides, which the footer weighs once.
	slides(0, 3)
	whole := editor.Get(list).AssertOK().AssertProp("pageSummaries", nil)
	if got := whole.ReloadOnly("allSummaries").Prop[float64]("allSummaries.size.sum"); got != 15 {
		t.Errorf("the slides weigh %v bytes", got)
	}

	// The store pages 27 slides, so the footer weighs the first page's 25
	// alone, and none of the rest, which the store sums up nowhere.
	slides(3, 27)
	paged := editor.Get(list).AssertOK()
	if got := paged.Prop[float64]("pageSummaries.size.sum"); got != 125 {
		t.Errorf("the page's slides weigh %v bytes", got)
	}
	paged.ReloadOnly("allSummaries").AssertProp("allSummaries", nil)
}

func TestAnEditorRenamesAnImageFromItsEditPage(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	const edit = "/admin/forge/media/hanoi-meetup-room.jpg/edit"

	page := editor.Get(edit).AssertOK().AssertInertia("Halogen/Resources/Edit").AssertProp("record.name", "hanoi-meetup-room.jpg")
	version := page.Prop[string]("record.$version")
	editor.Get("/admin/forge/media/hanoi-meetup-room.jpg").AssertNotFound()
	editor.Get("/admin/forge/media/create").AssertNotFound()

	editor.From(edit).WithoutRedirects().WithHeader("If-Match", version).PatchJSON("/admin/forge/media/hanoi-meetup-room.jpg", map[string]any{"name": "hanoi-meetup-hall.jpg"}).
		AssertRedirect("/admin/forge/media/hanoi-meetup-hall.jpg/edit")
	client.Disk("local").AssertMissing("posts/hanoi-meetup-room.jpg").AssertExists("posts/hanoi-meetup-hall.jpg")
	// An image has no page of its own, so its entry has no link.
	log := tests.As(t, client, models.RoleAdmin).Get("/admin/forge/activity?filter[resource][]=media").AssertOK().AssertProp("records.data.0.record_key", "hanoi-meetup-hall.jpg")
	if url, listed := log.Prop[schema.RecordURLs]("recordUrls")[log.Prop[string]("records.data.0.id")]; !listed || url != nil {
		t.Errorf("the entry links to %v", url)
	}
	renamed := editor.Get("/admin/forge/media/hanoi-meetup-hall.jpg/edit").AssertOK().Prop[string]("record.$version")
	editor.From("/admin/forge/media/hanoi-meetup-hall.jpg/edit").WithHeader("If-Match", renamed).PatchJSON("/admin/forge/media/hanoi-meetup-hall.jpg", map[string]any{"name": "hanoi-meetup-crowd.jpg"}).
		AssertUnprocessable().AssertInvalid("name")
}

func TestARenameFromAPageThatAReplacedImageOvertookIsStale(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	const edit = "/admin/forge/media/hanoi-meetup-room.jpg/edit"
	version := editor.Get(edit).AssertOK().Prop[string]("record.$version")

	// A colleague replaces the photo with a larger one.
	if err := storage.Use("local").Put(ctx, "posts/hanoi-meetup-room.jpg", []byte("a larger photo of the room")); err != nil {
		t.Fatal(err)
	}
	editor.From(edit).WithHeader("If-Match", version).PatchJSON("/admin/forge/media/hanoi-meetup-room.jpg", map[string]any{"name": "hanoi-meetup-hall.jpg"}).
		AssertOK().
		AssertFlash("conflict.theirs.name", "hanoi-meetup-room.jpg")
	client.Disk("local").AssertExists("posts/hanoi-meetup-room.jpg").AssertMissing("posts/hanoi-meetup-hall.jpg")
}

func TestAnEditorDeletesOnlyAnImageThatNoArticleShows(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	events := eventtest.New(client)
	editor := tests.As(t, client, models.RoleEditor)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	article := `<p>The crowd.</p><img alt="The crowd" data-id="posts/hanoi-meetup-crowd.jpg">`
	if err := model.Create(ctx, &models.Post{PublicationID: forge.ID, UserID: 3, Title: "The Hanoi meetup's crowd", Content: &article}); err != nil {
		t.Fatal(err)
	}
	const list = "/admin/forge/media"
	library := editor.From(list).WithoutRedirects()

	halogentest.CallAction(library, list+"/hanoi-meetup-crowd.jpg", "delete", nil).AssertForbidden()
	client.Disk("local").AssertExists("posts/hanoi-meetup-crowd.jpg")
	halogentest.CallAction(library, list+"/hanoi-meetup-room.jpg", "delete", nil).AssertFound()
	client.Disk("local").AssertMissing("posts/hanoi-meetup-room.jpg")
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordDeleted) bool {
		return e.Resource == "media" && e.Key == "hanoi-meetup-room.jpg"
	})
}

func TestTheActivityPageListsTheDeletionOfAnImageThatIsGone(t *testing.T) {
	client := tests.New(t)
	const list = "/admin/forge/media"
	halogentest.CallAction(tests.As(t, client, models.RoleEditor).From(list).WithoutRedirects(), list+"/hanoi-meetup-room.jpg", "delete", nil).AssertFound()

	log := tests.As(t, client, models.RoleAdmin).Get("/admin/forge/activity?filter[resource][]=media&filter[event][]=deleted").AssertOK().
		AssertProp("records.data.0.record_key", "hanoi-meetup-room.jpg").
		AssertProp("records.data.0.entry.kind", "deleted")
	if url, listed := log.Prop[schema.RecordURLs]("recordUrls")[log.Prop[string]("records.data.0.id")]; !listed || url != nil {
		t.Errorf("the entry links to %v", url)
	}
}

func TestTheBoardBrowsesTheLibraryAndWritersDont(t *testing.T) {
	client := tests.New(t)

	board := tests.As(t, client, models.RoleViewer)
	board.Get("/admin/forge/media").AssertOK().AssertProp("records.total", 2)
	board.Get("/admin/forge/media/hanoi-meetup-room.jpg/edit").AssertForbidden()
	// A refused save goes back with its denial as a toast.
	board.From("/admin/forge/media").WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/forge/media/hanoi-meetup-room.jpg", map[string]any{"name": "hanoi-meetup-hall.jpg"}).AssertFound()
	client.Disk("local").AssertExists("posts/hanoi-meetup-room.jpg")
	for _, writer := range []models.Role{models.RoleAuthor, models.RoleContributor, models.RoleModerator} {
		tests.As(t, client, writer).Get("/admin/forge/media").AssertForbidden()
	}
}

func TestAnEditorsAgentListsTheImagesAndAWritersIsRefused(t *testing.T) {
	client := tests.New(t)
	fillTheFolder(t, client.Context())
	mcp := agentOf(t, client, models.RoleEditor)

	mcp.Tool("describe-resources", map[string]any{"resource": "media"}).AssertOK().
		AssertStructured(map[string]any{"resources": []any{map[string]any{"resource": "media"}}})
	var titles []string
	for _, image := range mcp.Tool("list-records", map[string]any{"resource": "media", "sort": "name", "per_page": 50}).AssertOK().Structured[struct {
		Records []struct {
			Title string `json:"title"`
		} `json:"records"`
	}]().Records {
		titles = append(titles, image.Title)
	}
	if !slices.IsSorted(titles) || !slices.Contains(titles, "hanoi-meetup-room.jpg") || !slices.Contains(titles, "hanoi-room-copy.jpg") {
		t.Errorf("the agent lists %v", titles)
	}
	for _, hidden := range []string{"notes.txt", ".hidden.jpg", "rust-release.jpg"} {
		if slices.Contains(titles, hidden) {
			t.Errorf("the agent lists %s", hidden)
		}
	}

	// A writer's client is refused as the writer is.
	agentOf(t, client, models.RoleAuthor).Tool("list-records", map[string]any{"resource": "media"}).AssertToolError("forbidden")
}

func TestThePhotoDeskWeighsAnImageInKilobytes(t *testing.T) {
	client := tests.New(t)
	tests.As(t, client, models.RoleEditor).Get("/admin/forge/media").AssertOK().
		AssertProp("resource.table.columns.2.name", "size").
		AssertProp("resource.table.columns.2.numeric.divideBy", 1000)
}
