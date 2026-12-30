package files

import (
	"encoding/hex"
	"encoding/json/v2"
	"net/http"
	"os"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

func TestAFilesFirstBytesSayHowItShows(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/file-types.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []struct {
			Name   string             `json:"name"`
			Bytes  string             `json:"bytes"`
			Type   *string            `json:"type"`
			Viewer *schema.FileViewer `json:"viewer"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("no cases")
	}
	for _, c := range vectors.Cases {
		head, err := hex.DecodeString(c.Bytes)
		if err != nil {
			t.Fatalf("%s: %v", c.Name, err)
		}
		var wantKind string
		var wantViewer schema.FileViewer
		if c.Type != nil {
			wantKind, wantViewer = *c.Type, *c.Viewer
		}
		if kind, viewer := viewedAs(head); kind != wantKind || viewer != wantViewer {
			t.Errorf("%s shows as %q in the %q viewer, not as %q in the %q viewer", c.Name, kind, viewer, wantKind, wantViewer)
		}
	}
}

func TestALinkEndsOnAMultipleOfFiveMinutes(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/file-links.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []struct {
			Now       time.Time `json:"now"`
			ExpiresAt time.Time `json:"expiresAt"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("no cases")
	}
	for _, c := range vectors.Cases {
		if end := linkEnd(c.Now); !end.Equal(c.ExpiresAt) {
			t.Errorf("a link signed at %s ends at %s, not at %s", c.Now, end, c.ExpiresAt)
		}
	}
}

func TestAPanicInADisksReadFailsTheRequestAlone(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Routes: laravel.Routes{Health: "/up", Web: func(route *routing.Router, _ *config.Config) {
		route.Get("/files", func(r *web.Request) *web.Response {
			// The storage panics over a disk that the application doesn't have.
			details, err := Storage{Disk: "archive"}.AllDetails(r, []Named{{Path: "covers/a.pdf"}, {Path: "covers/b.pdf"}})
			if err != nil {
				return web.Fail(err)
			}
			return web.JSON(details)
		})
	}}})

	client.Get("/files").AssertStatus(http.StatusInternalServerError)
	client.Get("/up").AssertOK()
}
