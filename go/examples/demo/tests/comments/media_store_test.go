package comments

import (
	"bytes"
	"context"
	"net/http"
	"slices"
	"sync"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/stores"
	"demo/tests"
)

// The room's photo is attached twice under two names, which tie on their size, and some files aren't images.
func fillTheFolder(t *testing.T, ctx context.Context) {
	t.Helper()
	disk := storage.Use("local")
	room, err := disk.Get(ctx, "posts/hanoi-meetup-room.jpg")
	if err != nil {
		t.Fatal(err)
	}
	for path, contents := range map[string][]byte{
		"posts/hanoi-room-copy.jpg": room,
		"posts/notes.txt":           []byte("Ask the venue for a second projector."),
		"posts/.hidden.jpg":         room,
		"covers/rust-release.jpg":   room,
	} {
		if err := disk.Put(ctx, path, contents); err != nil {
			t.Fatal(err)
		}
	}
}

func renamed(name string) *form.FormData[stores.MediaFile] {
	data := form.NewFormData(&stores.MediaFile{})
	data.Set(&data.Record().Name, name)

	return data
}

func TestTheMediaStoreConforms(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fillTheFolder(t, ctx)

	fixtures := halogentest.NewStoreFixtures(tests.Staff(t, ctx, models.RoleEditor), func(f *stores.MediaFile) *string { return &f.Name },
		"hanoi-meetup-room.jpg", "hanoi-meetup-crowd.jpg", "hanoi-room-copy.jpg").
		Search("ROOM", "hanoi-meetup-room.jpg", "hanoi-room-copy.jpg").
		Sort(func(f *stores.MediaFile) *int64 { return &f.Size }).
		Outside("../covers/rust-release.jpg").
		Update("hanoi-room-copy.jpg", renamed("hanoi-room-wide.jpg"))
	halogentest.AssertStoreConforms(t, ctx, stores.MediaStore{}, fixtures)

	// The renamed copy was the one deleted last; the files that aren't the
	// library's are untouched.
	client.Disk("local").
		AssertMissing("posts/hanoi-room-copy.jpg").
		AssertMissing("posts/hanoi-room-wide.jpg").
		AssertExists("posts/hanoi-meetup-room.jpg").
		AssertExists("posts/notes.txt").
		AssertExists("covers/rust-release.jpg")
}

func TestARenameKeepsTheImagesApartAndTheirExtension(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fillTheFolder(t, ctx)
	store, user := stores.MediaStore{}, tests.Staff(t, ctx, models.RoleEditor)
	room, err := store.Find(ctx, "hanoi-meetup-room.jpg", user)
	if err != nil || room == nil {
		t.Fatalf("the room's photo: %v", err)
	}
	version := store.Version(room)

	for _, name := range []string{"hanoi-meetup-crowd.jpg", "hanoi-meetup-room.png", "../hanoi-meetup-room.jpg", ".hanoi-meetup-room.jpg"} {
		_, err := store.Update(ctx, "hanoi-meetup-room.jpg", version, renamed(name), user)
		if web.StatusOf(err) != http.StatusUnprocessableEntity {
			t.Errorf("the rename to %s fails with %v", name, err)
		}
	}
	client.Disk("local").AssertExists("posts/hanoi-meetup-crowd.jpg").AssertExists("posts/hanoi-meetup-room.jpg")

	saved, err := store.Update(ctx, "hanoi-meetup-room.jpg", version, renamed(" hanoi-room-2026.JPG "), user)
	if err != nil || saved.Stale || saved.Record.Name != "hanoi-room-2026.JPG" {
		t.Fatalf("the rename saves %+v, %v", saved, err)
	}
	client.Disk("local").AssertMissing("posts/hanoi-meetup-room.jpg").AssertExists("posts/hanoi-room-2026.JPG")
}

// A script renames and deletes the images through the store, as the library's pages do, and neither reads nor sorts by
// the size that the access keeps out.
func TestAScriptKeepsTheLibraryThroughItsStore(t *testing.T) {
	library := admin.Media().API(func(f *stores.MediaFile) *api.Access {
		return api.NewReadAccess().Update().Delete().WithoutFields(&f.Size)
	})
	client := serve(t, halogen.NewPanel("desk", policies.Admin.ViewPanel).
		AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).
		API(api.New()).
		Resources(library))
	ctx := client.Context()
	fillTheFolder(t, ctx)
	scripted := halogentest.NewAPI(t, client, "desk", "/desk/api", tests.Staff(t, ctx, models.RoleEditor)).
		Scopes(ai.ScopeRead, ai.ScopeWrite, ai.ScopeDelete)

	page := scripted.Request(http.MethodGet, "/media?search=room&sort=name", nil).AssertOK().JSON[struct {
		Data []map[string]any `json:"data"`
	}]()
	var names []any
	for _, image := range page.Data {
		names = append(names, image["name"])
		if size, ok := image["size"]; ok {
			t.Errorf("the list tells the size %v", size)
		}
	}
	if !slices.Equal(names, []any{"hanoi-meetup-room.jpg", "hanoi-room-copy.jpg"}) {
		t.Errorf("the list reads %v", names)
	}
	halogentest.AssertProblemStatus(t, scripted.Request(http.MethodGet, "/media?sort=size", nil), http.StatusUnprocessableEntity)

	read := scripted.Get("media", "hanoi-room-copy.jpg").AssertOK()
	if size, ok := read.JSON[map[string]any]()["size"]; ok {
		t.Errorf("the image tells the size %v", size)
	}
	rename := map[string]any{"name": "hanoi-room-wide.jpg"}
	halogentest.AssertProblemStatus(t, scripted.Patch("media", "hanoi-room-copy.jpg", rename), http.StatusPreconditionRequired)
	halogentest.AssertProblemStatus(t, scripted.WithHeader("If-Match", `"another"`).Patch("media", "hanoi-room-copy.jpg", rename), http.StatusPreconditionFailed)
	client.Disk("local").AssertExists("posts/hanoi-room-copy.jpg")
	saved := scripted.WithHeader("If-Match", read.Header.Get("ETag")).Patch("media", "hanoi-room-copy.jpg", rename).AssertOK()
	client.Disk("local").AssertMissing("posts/hanoi-room-copy.jpg").AssertExists("posts/hanoi-room-wide.jpg")

	scripted.WithHeader("If-Match", saved.Header.Get("ETag")).Delete("media", "hanoi-room-wide.jpg").AssertNoContent()
	client.Disk("local").AssertMissing("posts/hanoi-room-wide.jpg")
}

func TestTwoRenamesToOneNameKeepBothImages(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	store, user, disk := stores.MediaStore{}, tests.Staff(t, ctx, models.RoleEditor), storage.Use("local")
	sources := []string{"hanoi-meetup-room.jpg", "hanoi-meetup-crowd.jpg"}
	contents := make([][]byte, len(sources))
	for i, name := range sources {
		var err error
		if contents[i], err = disk.Get(ctx, "posts/"+name); err != nil {
			t.Fatal(err)
		}
	}

	// Two editors give the two photos one name at once.
	errs := make([]error, len(sources))
	var renames sync.WaitGroup
	for i, name := range sources {
		renames.Go(func() {
			_, errs[i] = store.Update(ctx, name, "", renamed("hanoi-meetup-stage.jpg"), user)
		})
	}
	renames.Wait()

	won := -1
	for i, err := range errs {
		switch {
		case err == nil && won < 0:
			won = i
		case web.StatusOf(err) != http.StatusUnprocessableEntity:
			t.Fatalf("the renames end with %v", errs)
		}
	}
	if won < 0 {
		t.Fatalf("neither rename took the name: %v", errs)
	}
	lost := 1 - won
	stage, err := disk.Get(ctx, "posts/hanoi-meetup-stage.jpg")
	if err != nil || !bytes.Equal(stage, contents[won]) {
		t.Errorf("the new name holds another image than %s: %v", sources[won], err)
	}
	kept, err := disk.Get(ctx, "posts/"+sources[lost])
	if err != nil || !bytes.Equal(kept, contents[lost]) {
		t.Errorf("%s is gone: %v", sources[lost], err)
	}
}

func TestARenameFollowsTheImageIntoItsArticles(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fillTheFolder(t, ctx)
	writer, err := model.Query[models.User]().WhereEq("role", models.RoleAuthor).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	article := `<p>The room filled early.</p><img alt="The room" data-id="posts/hanoi-meetup-room.jpg">`
	// A name whose _ the LIKE pattern takes for any character names
	// another image.
	near := `<p>Next door.</p><img alt="The stage" data-id="posts/hanoi-meetup_room.jpg">`
	shown := models.Post{PublicationID: forge.ID, UserID: writer.ID, Title: "The Hanoi meetup, in pictures", Content: &article}
	other := models.Post{PublicationID: forge.ID, UserID: writer.ID, Title: "The Saigon meetup", Content: &near}
	for _, post := range []*models.Post{&shown, &other} {
		if err := model.Create(ctx, post); err != nil {
			t.Fatal(err)
		}
	}

	if _, err := (stores.MediaStore{}).Update(ctx, "hanoi-meetup-room.jpg", "", renamed("hanoi-meetup-hall.jpg"), tests.Staff(t, ctx, models.RoleEditor)); err != nil {
		t.Fatal(err)
	}
	now := client.Find[models.Post](shown.ID)
	if want := `<p>The room filled early.</p><img alt="The room" data-id="posts/hanoi-meetup-hall.jpg">`; now.Content == nil || *now.Content != want {
		t.Errorf("the article shows %v", now.Content)
	}
	if now.LockVersion != shown.LockVersion+1 {
		t.Errorf("the article's version is %d: an edit page opened before the rename must save a stale version", now.LockVersion)
	}
	untouched := client.Find[models.Post](other.ID)
	if *untouched.Content != near || untouched.LockVersion != other.LockVersion {
		t.Errorf("another article changed: %+v", untouched)
	}
}
