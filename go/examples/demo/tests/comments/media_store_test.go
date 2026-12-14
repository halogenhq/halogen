package comments

import (
	"bytes"
	"context"
	"net/http"
	"sync"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/stores"
	"demo/tests"
)

// fillTheFolder leaves the folder as writers do, beside the seed's two
// photos of the Hanoi meetup: the room's photo attached twice under two
// names, which tie on their size, and files that aren't the library's
// images.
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

// editor returns the seeded section editor.
func editor(t *testing.T, ctx context.Context) *models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", models.RoleEditor).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return &user
}

// renamed returns the form's data that renames an image to name.
func renamed(name string) *form.FormData[stores.MediaFile] {
	data := form.NewFormData(&stores.MediaFile{})
	data.Set(&data.Record().Name, name)

	return data
}

func TestTheMediaStoreConforms(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fillTheFolder(t, ctx)

	fixtures := halogentest.NewStoreFixtures(editor(t, ctx), func(f *stores.MediaFile) *string { return &f.Name },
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
	store, user := stores.MediaStore{}, editor(t, ctx)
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

func TestTwoRenamesToOneNameKeepBothImages(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	store, user, disk := stores.MediaStore{}, editor(t, ctx), storage.Use("local")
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

	if _, err := (stores.MediaStore{}).Update(ctx, "hanoi-meetup-room.jpg", "", renamed("hanoi-meetup-hall.jpg"), editor(t, ctx)); err != nil {
		t.Fatal(err)
	}
	now, err := model.Find[models.Post](ctx, shown.ID)
	if err != nil {
		t.Fatal(err)
	}
	if want := `<p>The room filled early.</p><img alt="The room" data-id="posts/hanoi-meetup-hall.jpg">`; now.Content == nil || *now.Content != want {
		t.Errorf("the article shows %v", now.Content)
	}
	if now.LockVersion != shown.LockVersion+1 {
		t.Errorf("the article's version is %d: an edit page opened before the rename must save a stale version", now.LockVersion)
	}
	untouched, err := model.Find[models.Post](ctx, other.ID)
	if err != nil || *untouched.Content != near || untouched.LockVersion != other.LockVersion {
		t.Errorf("another article changed: %+v, %v", untouched, err)
	}
}
