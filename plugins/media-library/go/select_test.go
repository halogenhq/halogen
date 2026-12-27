package medialibrary_test

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	medialibrary "github.com/halogenhq/halogen-media-library/go"
)

// A select of records that have files, as the records of a shared library do.

func withTalks(_ testing.TB, options *laravel.Options) {
	options.Packages = []laravel.Package{library(), panel(medialibrary.New[user]()).Resources(talks())}
}

func TestTheSelectsTableShowsTheThumbnails(t *testing.T) {
	client := newApp(t, medialibrary.New[user](), laraveltest.OptionFunc(withTalks))
	b := browser(client, &ada)
	harbour := createWithPhotos(t, client, b, "boat.png")

	table := halogentest.ReadSelectTable(t, b.GetJSON("/admin/talks/fields/meetup_id/table"))
	if len(table.Options) != 1 || table.Options[0].Label != harbour.Title {
		t.Fatalf("the table offers %v", table.Options)
	}
	shown := string(table.Records.Paginator.Data[0]["thumbnails"])
	if !strings.Contains(shown, `"name":"boat.png"`) || !strings.Contains(shown, `"url":"`) {
		t.Errorf("the row's thumbnails are %s", shown)
	}
}

func TestTheSelectsCreateFormUploadsTheFiles(t *testing.T) {
	client := newApp(t, medialibrary.New[user](), laraveltest.OptionFunc(withTalks))
	b := browser(client, &ada)
	shown := b.GetJSON("/admin/talks/fields/meetup_id/option-form").AssertOK().JSON[struct {
		Form struct {
			Components []struct {
				Component string `json:"component"`
			} `json:"components"`
		} `json:"form"`
	}]()
	if fields := shown.Form.Components; len(fields) != 3 || fields[1].Component != "MediaUpload" {
		t.Fatalf("the form's fields are %v", fields)
	}

	writer(b).PostJSON("/admin/talks/fields/meetup_id/option-form", map[string]any{
		"title":  "Harbour night",
		"photos": uploads(t, b, "photos", 0, "boat.png"),
		"scans":  []any{},
	}).AssertFound()
	harbour := latestMeetup(t, client)
	if found := media(t, client, harbour, "photos"); harbour.Title != "Harbour night" || len(found) != 1 || found[0].Name != "boat.png" {
		t.Errorf("the select created %q with %d files", harbour.Title, len(found))
	}
}
