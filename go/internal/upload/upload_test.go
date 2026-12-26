package upload

import (
	"context"
	"errors"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

// The Forge's tests hold the files of a write in a transaction, which takes a database.
func TestAWriteOutsideATransactionSettlesItsFilesByItsOutcome(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{}, laraveltest.FakeDisk("local"))
	ctx := client.Context()
	disk := files.Storage{Disk: "local"}
	put := func(path string) File {
		if err := disk.Use(ctx).Put(ctx, path, []byte("png")); err != nil {
			t.Fatal(err)
		}
		return File{Storage: disk, Path: path}
	}
	failed := errors.New("a listener failed")
	for name, test := range map[string]struct {
		wrote                     bool
		err                       error
		copied, waiting, replaced bool
	}{
		"failed-before-the-write": {err: failed, waiting: true, replaced: true},
		// The write may have named the copy before it failed.
		"failed-after-the-write": {wrote: true, err: failed, copied: true, waiting: true, replaced: true},
		"saved":                  {wrote: true, copied: true},
	} {
		stored := &Stored{
			stored:   []File{put("covers/" + name + ".png")},
			uploads:  []File{put("halogen-tmp/" + name)},
			replaced: []RecordFile{{File: put("covers/old-" + name + ".png")}},
		}
		if test.wrote {
			stored.Hold(ctx)
		}

		stored.Settle(ctx, test.err)

		for path, want := range map[string]bool{
			"covers/" + name + ".png":     test.copied,
			"halogen-tmp/" + name:         test.waiting,
			"covers/old-" + name + ".png": test.replaced,
		} {
			if exists, _ := disk.Use(ctx).Exists(ctx, path); exists != want {
				t.Errorf("%s: %s exists: %v", name, path, exists)
			}
		}
	}
}

// A related value's save takes the upload that a token names as a file field's save does.
func TestASaveFindsOnlyAnUploadOfItsFieldAndSessionThatWaitsStill(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{}, laraveltest.FakeDisk("local"))
	ctx := client.Context()
	disk := files.Storage{Disk: "local"}
	posts := files.ResourceTarget("posts")
	scans, day := posts.Binding("scans"), date.Now(ctx).Add(files.UploadLifetime).Unix()
	token := func(path string, kilobytes int, binding, session string, expires int64) string {
		if kilobytes > 0 {
			if err := disk.Use(ctx).Put(ctx, path, make([]byte, kilobytes*1024)); err != nil {
				t.Fatal(err)
			}
		}
		sealed, err := crypt.Encrypt(ctx, files.Token{Disk: "local", Path: path, Binding: binding, Name: "scan.png", Session: session, Expires: expires})
		if err != nil {
			t.Fatal(err)
		}
		return sealed
	}
	refused := "The selected scans is invalid."
	for name, test := range map[string]struct {
		token, session, problem string
	}{
		"its own":           {token: token("halogen-tmp/31/own.png", 1, scans, "s1", day), session: "s1"},
		"another field's":   {token: token("halogen-tmp/31/cover.png", 1, posts.Binding("cover"), "s1", day), session: "s1", problem: refused},
		"another form's":    {token: token("halogen-tmp/31/page.png", 1, files.PageTarget("posts").Binding("scans"), "s1", day), session: "s1", problem: refused},
		"another session's": {token: token("halogen-tmp/31/other.png", 1, scans, "s2", day), session: "s1", problem: refused},
		// An import's save has no session.
		"an import's":    {token: token("halogen-tmp/31/import.png", 1, scans, "", day), problem: refused},
		"past its day":   {token: token("halogen-tmp/31/old.png", 1, scans, "s1", date.Now(ctx).Add(-time.Minute).Unix()), session: "s1", problem: refused},
		"pruned":         {token: token("halogen-tmp/31/gone.png", 0, scans, "s1", day), session: "s1", problem: refused},
		"past the rules": {token: token("halogen-tmp/31/large.png", 3, scans, "s1", day), session: "s1", problem: "The scans field must not be greater than 2 kilobytes."},
		"a stored path":  {token: "scans/own.png", session: "s1", problem: refused},
	} {
		found, problem, err := Waiting(ctx, test.session, posts, "scans", test.token, files.Rules{MaxSize: 2}, "scans")
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if problem != test.problem || (problem == "") != (found.Name == "scan.png") {
			t.Errorf("%s: the save finds %+v with %q, not %q", name, found, problem, test.problem)
		}
	}
}

func TestAnItemsFileFieldAnswersToItsOwnAbility(t *testing.T) {
	deny := &bind.Ability{Allows: func(context.Context) (bool, error) { return false, nil }}
	inputs := []bind.Input{{Field: bind.Field{Column: "speakers"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: []bind.Input{
		{Field: bind.Field{Column: "headshot"}, Upload: &files.Upload{}, EditableFor: deny},
		{Field: bind.Field{Column: "slides"}, Upload: &files.Upload{}},
	}}}}}}

	if _, err := FieldAt(t.Context(), inputs, "speakers.slides", schema.OperationCreate); err != nil {
		t.Errorf("a file that the user may change is refused: %v", err)
	}
	if _, err := FieldAt(t.Context(), inputs, "speakers.headshot", schema.OperationCreate); err == nil {
		t.Error("a file that the user may not change is taken")
	}
}
