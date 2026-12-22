package events

import (
	"net/url"
	"reflect"
	"strings"
	"testing"
	"time"

	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/storage"

	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

const pdf = "%PDF-1.4\n1 0 obj << >> endobj\n%%EOF\n"

func store(t *testing.T, client *laraveltest.Client, path, contents string) {
	t.Helper()
	if err := storage.Use("public").Put(client.Context(), path, []byte(contents)); err != nil {
		t.Fatal(err)
	}
}

func TestAMeetupsFilesOpenByTheirBytesWhateverTheirNamesSay(t *testing.T) {
	client := tests.New(t)
	store(t, client, "slides/deck.pdf", pdf)
	store(t, client, "slides/page.pdf", "<html><script>alert(1)</script></html>")
	store(t, client, "slides/drawing.pdf", "<svg xmlns='http://www.w3.org/2000/svg'/>")
	meetup := night(t, client, "Rust night", map[string]string{
		"slides/deck.pdf":    "Async Rust.pdf",
		"slides/drawing.pdf": "",
		"slides/gone.pdf":    "",
		"slides/page.pdf":    "",
	})

	view := tests.As(t, client, models.RoleModerator).Get("/admin/forge/meetups/" + itoa(meetup.ID)).AssertOK()
	files := view.Prop[[]schema.FileDetails]("record.slides")
	var shown []string
	for _, file := range files {
		shown = append(shown, file.Name+" "+string(file.Viewer))
		if (file.Viewer != "") != (file.URL != nil) {
			t.Errorf("%s shows at %v in the viewer %q", file.Name, file.URL, file.Viewer)
		}
	}
	if want := []string{"Async Rust.pdf pdf", "drawing.pdf ", "gone.pdf ", "page.pdf "}; !reflect.DeepEqual(shown, want) {
		t.Fatalf("the files show as %q, not %q", shown, want)
	}
	if want := (schema.FileDetails{Name: "gone.pdf"}); !reflect.DeepEqual(files[2], want) {
		t.Errorf("a missing file shows as %+v", files[2])
	}
	// What has no viewer only downloads.
	client.Get(*files[3].DownloadURL).AssertOK().AssertDownload("page.pdf")
}

func TestAPDFsLinkServesThatPDFUntilItExpires(t *testing.T) {
	client := tests.New(t)
	store(t, client, "slides/deck.pdf", pdf)
	meetup := night(t, client, "Rust night", map[string]string{"slides/deck.pdf": "Async Rust.pdf"})
	view := tests.As(t, client, models.RoleModerator).Get("/admin/forge/meetups/" + itoa(meetup.ID)).AssertOK()
	link := *view.Prop[[]schema.FileDetails]("record.slides")[0].URL
	client.Get(link).AssertOK().AssertHeader("Content-Type", "application/pdf")

	// Another file took its path.
	store(t, client, "slides/deck.pdf", "<html></html>")
	client.Get(link).AssertNotFound()
	if err := storage.Use("public").Delete(client.Context(), "slides/deck.pdf"); err != nil {
		t.Fatal(err)
	}
	client.Get(link).AssertNotFound()
	store(t, client, "slides/deck.pdf", pdf)

	// No other value that the application encrypts names a file.
	other, err := crypt.Encrypt(client.Context(), map[string]string{"disk": "public", "path": "slides/deck.pdf"})
	if err != nil {
		t.Fatal(err)
	}
	client.Get("/admin/uploads/pdf?file=" + url.QueryEscape(other)).AssertNotFound()
	client.Get(link + "x").AssertNotFound()

	client.Travel(31 * time.Minute)
	client.Get(link).AssertNotFound()
}

func TestAVenuesPhotoOpensOnlyAsAnImage(t *testing.T) {
	client := tests.New(t)
	store(t, client, "venues/room.jpg", "\xff\xd8\xff\xe0\x00\x10JFIF")
	store(t, client, "venues/plan.jpg", "<svg xmlns='http://www.w3.org/2000/svg'/>")
	venue := models.Venue{Name: "Test Hall", City: "Hanoi", Address: "1 Trang Tien", CountryCode: "VN"}
	venue.Photos = db.NewJSON([]string{"venues/room.jpg", "venues/plan.jpg"})
	if err := model.Create(client.Context(), &venue); err != nil {
		t.Fatal(err)
	}

	view := tests.As(t, client, models.RoleViewer).Get("/admin/forge/venues/" + itoa(venue.ID)).AssertOK()
	photos := view.Prop[[]any]("record.photos")
	room, _ := photos[0].(map[string]any)
	if room["viewer"] != "image" || room["type"] != "image/jpeg" {
		t.Fatalf("the photo shows as %v", room)
	}
	shown, _ := room["url"].(string)
	client.Get(shown).AssertOK().AssertHeader("Content-Type", "image/jpeg").AssertHeaderContains("Content-Disposition", "inline")
	if plan, ok := photos[1].(string); !ok || !strings.Contains(plan, "plan.jpg") {
		t.Errorf("an SVG shows without opening, not as %v", photos[1])
	}
}
