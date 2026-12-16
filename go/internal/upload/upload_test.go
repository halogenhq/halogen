package upload

import (
	"errors"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/files"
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
			replaced: []File{put("covers/old-" + name + ".png")},
		}
		if test.wrote {
			stored.Hold(ctx)
		}

		if err := stored.Settle(ctx, test.err); !errors.Is(err, test.err) {
			t.Fatalf("%s: the write's outcome is %v", name, err)
		}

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
