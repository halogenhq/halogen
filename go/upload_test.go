package halogen

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/config"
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

func TestAPublicFilesDiskStopsTheBootWithoutItsOptIn(t *testing.T) {
	filesystems := config.Filesystems{Default: "local", Disks: map[string]config.Disk{
		"local":     config.LocalDisk{Root: "storage/app/private"},
		"public":    config.LocalDisk{Root: "storage/app/public", Public: true},
		"bucket":    config.CloudDisk{Bucket: "forge", URL: "https://files.example.com"},
		"moving":    config.ReadThroughDisk{Primary: "local", Fallback: "public"},
		"s3":        config.S3Disk{Bucket: "forge", URL: "https://cdn.example.com"},
		"itself":    config.ReadThroughDisk{Primary: "itself", Fallback: "itself"},
		"privately": config.CloudDisk{Bucket: "forge"},
	}}
	for disk, public := range map[string]bool{"local": false, "public": true, "bucket": true, "moving": true, "s3": false, "itself": false, "privately": false} {
		if isPublicDisk(filesystems, disk, 0) != public {
			t.Errorf("the %s disk is public: %t, want %t", disk, !public, public)
		}
	}

	panel := NewPanel("admin", func(context.Context, *storyUser) error { return nil })
	if problems := panel.filesDiskProblems(filesystems); len(problems) != 0 {
		t.Errorf("the default local disk fails the boot: %v", problems)
	}
	panel.FilesDisk("public")
	if problems := panel.filesDiskProblems(filesystems); len(problems) != 1 || !strings.Contains(problems[0].Error(), "the panel's files disk is public, a public disk") {
		t.Errorf("the problems are %v", problems)
	}
	if problems := panel.AllowPublicFilesDisk().filesDiskProblems(filesystems); len(problems) != 0 {
		t.Errorf("the opt-in leaves %v", problems)
	}
	if problems := panel.FilesDisk("archive").filesDiskProblems(filesystems); len(problems) != 1 || !strings.Contains(problems[0].Error(), "archive, which the configuration's Filesystems.Disks doesn't have") {
		t.Errorf("the problems are %v", problems)
	}
}
