package halogen

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

func TestAListKeepsAMissingImageAsItIsStored(t *testing.T) {
	r := &resource{model: rows.ModelOf[story](), records: tableRecords{}, users: users.Of[storyUser](), resolved: resolution{routeKey: "id"}}
	r.resolved.list.Images = []bind.ImageColumn{{Name: "cover", Storage: files.Storage{Disk: "public"}}}
	missing := []string{`null`, `""`, `[]`}
	var rows []schema.ResourceRecord
	for i, value := range missing {
		rows = append(rows, schema.ResourceRecord{"id": jsontext.Value(strconv.Itoa(i + 1)), "cover": jsontext.Value(value)})
	}
	records := &schema.Records{Simple: &schema.SimplePaginator{Data: rows}}

	if err := r.imageURLs(context.Background(), records, nil); err != nil {
		t.Fatal(err)
	}

	for i, value := range missing {
		if got := string(records.Simple.Data[i]["cover"]); got != value {
			t.Errorf("a cover of %s reads %s, want it kept", value, got)
		}
	}
}

func TestAListReadsTheAbilitiesOfARecordWithALargeKey(t *testing.T) {
	r := &resource{model: rows.ModelOf[story](), records: tableRecords{}, users: users.Of[storyUser](), resolved: resolution{routeKey: "id"}}
	r.resolved.list.Images = []bind.ImageColumn{{Name: "cover", Storage: files.Storage{Disk: "local"}}}
	row := schema.ResourceRecord{"id": jsontext.Value(`1234567`), "cover": jsontext.Value(`""`)}
	records := &schema.Records{Simple: &schema.SimplePaginator{Data: []schema.ResourceRecord{row}}}

	if err := r.imageURLs(context.Background(), records, map[string]bool{"1234567": true}); err != nil {
		t.Fatal(err)
	}

	if got := string(row["cover"]); got != `""` {
		t.Errorf("the private cover of a record that the user may view reads %s, as if they may not", got)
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

	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } })
	if problems := panel.engine.filesDiskProblems(filesystems); len(problems) != 0 {
		t.Errorf("the default local disk fails the boot: %v", problems)
	}
	panel.FilesDisk("public")
	if problems := panel.engine.filesDiskProblems(filesystems); len(problems) != 1 || !strings.Contains(problems[0].Error(), "the panel's files disk is public, a public disk") {
		t.Errorf("the problems are %v", problems)
	}
	if problems := panel.AllowPublicFilesDisk().engine.filesDiskProblems(filesystems); len(problems) != 0 {
		t.Errorf("the opt-in leaves %v", problems)
	}
	if problems := panel.FilesDisk("archive").engine.filesDiskProblems(filesystems); len(problems) != 1 || !strings.Contains(problems[0].Error(), "archive, which the configuration's Filesystems.Disks doesn't have") {
		t.Errorf("the problems are %v", problems)
	}
}

func TestAPanicInADisksReadIsTheListsError(t *testing.T) {
	r := &resource{model: rows.ModelOf[story](), records: tableRecords{}, users: users.Of[storyUser](), resolved: resolution{routeKey: "id"}}
	r.resolved.list.Images = []bind.ImageColumn{{Name: "cover", Storage: files.Storage{Disk: "public"}}}
	records := &schema.Records{Simple: &schema.SimplePaginator{Data: []schema.ResourceRecord{{"id": jsontext.Value(`1`), "cover": jsontext.Value(`"covers/a.png"`)}}}}

	// The storage panics without an application on the context.
	err := r.imageURLs(context.Background(), records, nil)

	if _, ok := errors.AsType[*web.PanicError](err); !ok {
		t.Errorf("the list answers %v", err)
	}
}
