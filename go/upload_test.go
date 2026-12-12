package halogen

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

func TestAListKeepsAMissingImageAsItIsStored(t *testing.T) {
	r := &Resource[story, storyUser]{routeKey: "id"}
	r.list.Images = []bind.ImageColumn{{Name: "cover", Storage: files.Storage{Disk: "public"}}}
	missing := []string{`null`, `""`, `[]`}
	var rows []schema.ResourceRecord
	for i, value := range missing {
		rows = append(rows, schema.ResourceRecord{"id": jsontext.Value(strconv.Itoa(i + 1)), "cover": jsontext.Value(value)})
	}
	records := &schema.Records{Simple: &schema.SimplePaginator{Data: rows}}

	if err := r.imageURLs(context.Background(), records, schema.RecordAbilities{}); err != nil {
		t.Fatal(err)
	}

	for i, value := range missing {
		if got := string(records.Simple.Data[i]["cover"]); got != value {
			t.Errorf("a cover of %s reads %s, want it kept", value, got)
		}
	}
}

func TestAWriteThatFailsAfterTheDatabaseTookItsFilesKeepsThem(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{}, laraveltest.FakeDisk("local"))
	ctx := client.Context()
	disk := files.Storage{Disk: "local"}
	put := func(path string) storedFile {
		if err := disk.Use(ctx).Put(ctx, path, []byte("png")); err != nil {
			t.Fatal(err)
		}
		return storedFile{storage: disk, path: path}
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
		stored := &storedFiles{stored: []storedFile{put("covers/" + name + ".png")}, uploads: []storedFile{put("halogen-tmp/" + name)}}
		if test.wrote {
			stored.hold(test.ctx)
		}

		if err := stored.settle(test.ctx, failed); !errors.Is(err, failed) {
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
