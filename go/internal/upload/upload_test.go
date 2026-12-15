package upload

import (
	"context"
	"errors"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/files"
)

func TestAWriteThatFailsAfterTheDatabaseTookItsFilesKeepsThem(t *testing.T) {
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
		ctx       context.Context
		wrote     bool
		keepsCopy bool
	}{
		"before-the-write":        {ctx: ctx},
		"after-a-durable-write":   {ctx: ctx, wrote: true, keepsCopy: true},
		"after-a-rolled-back-one": {ctx: context.WithValue(ctx, writeTransaction{}, true), wrote: true},
	} {
		stored := &Stored{stored: []File{put("covers/" + name + ".png")}, uploads: []File{put("halogen-tmp/" + name)}}
		if test.wrote {
			stored.Hold(test.ctx)
		}

		if err := stored.Settle(test.ctx, failed); !errors.Is(err, failed) {
			t.Fatalf("%s: the write's failure is %v", name, err)
		}

		if copied, _ := disk.Use(ctx).Exists(ctx, "covers/"+name+".png"); copied != test.keepsCopy {
			t.Errorf("%s: the stored copy exists %v", name, copied)
		}
		if waiting, _ := disk.Use(ctx).Exists(ctx, "halogen-tmp/"+name); waiting == test.keepsCopy {
			t.Errorf("%s: the upload waits %v", name, waiting)
		}
	}
}
