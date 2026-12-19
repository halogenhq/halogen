package events

import (
	"maps"
	"net/url"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// A PDF, as the slides' rules check by its content.
func deck(name string) webtest.File {
	return webtest.File{Field: "file", Name: name, Content: []byte("%PDF-1.4\n1 0 obj << >> endobj\n%%EOF\n")}
}

func night(t *testing.T, client *laraveltest.Client, title string, slides map[string]string) *models.Meetup {
	t.Helper()
	meetup := models.Meetup{Title: title, StartsAt: time.Date(2027, time.March, 4, 11, 0, 0, 0, time.UTC)}
	meetup.Slides = db.NewJSON(slices.Sorted(maps.Keys(slides)))
	meetup.SlideNames = db.NewJSON(slides)
	if err := model.Create(client.Context(), &meetup); err != nil {
		t.Fatal(err)
	}

	return &meetup
}

func uploadFor(browser *webtest.Client, meetup *models.Meetup, action, field string, file webtest.File) *webtest.Response {
	return browser.WithHeader("Accept", "application/json").Upload("/admin/forge/uploads?"+url.Values{
		"resource": {"meetups"},
		"record":   {itoa(meetup.ID)},
		"action":   {action},
		"field":    {field},
	}.Encode(), nil, file)
}

func token(response *webtest.Response) string {
	return response.AssertOK().JSON[map[string]string]()["token"]
}

func TestUploadedSlidesJoinTheMeetupsUnderTheirOwnNames(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator)
	rust := night(t, client, "Rust night", map[string]string{"slides/intro.pdf": "Intro.pdf"})

	slides := token(uploadFor(organiser, rust, "upload-slides", "slides", deck("Async Rust.pdf")))
	halogentest.CallAction(organiser.WithoutRedirects(), "/admin/forge/meetups/"+itoa(rust.ID), "upload-slides", map[string]any{"slides": []string{slides}}).
		AssertFound()

	saved := client.Find[models.Meetup](rust.ID)
	if len(saved.Slides.V) != 2 || saved.Slides.V[0] != "slides/intro.pdf" {
		t.Fatalf("the meetup holds the decks %v", saved.Slides.V)
	}
	path := saved.Slides.V[1]
	if !strings.HasPrefix(path, "slides/") || !strings.HasSuffix(path, ".pdf") {
		t.Fatalf("the deck is stored at %s", path)
	}
	client.Disk("public").AssertExists(path)
	if want := map[string]string{"slides/intro.pdf": "Intro.pdf", path: "Async Rust.pdf"}; !maps.Equal(saved.SlideNames.V, want) {
		t.Errorf("the decks' names are %v", saved.SlideNames.V)
	}

	// The disk keeps the deck under a random name, and its download has the
	// speaker's.
	edit := organiser.Get("/admin/forge/meetups/" + itoa(rust.ID) + "/edit").AssertOK()
	link := func(prop string) string { return edit.Prop[map[string]map[string]string](prop)["slides"][path] }
	client.Get(link("downloadUrls")).AssertOK().AssertDownload("Async Rust.pdf").AssertHeader("Content-Type", "application/pdf")
	client.Get(link("fileUrls")).AssertOK().AssertHeaderContains("Content-Disposition", "inline")
}

func TestAnActionsUploadServesThatActionAlone(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator)
	rust := night(t, client, "Rust night", map[string]string{})
	page := "/admin/forge/meetups/" + itoa(rust.ID)

	// The meetup's own form, whose slides field takes the same files,
	// refuses the action's token.
	slides := token(uploadFor(organiser, rust, "upload-slides", "slides", deck("Async Rust.pdf")))
	organiser.PatchJSON(page, map[string]any{"title": "Rust night", "starts_at": "2027-03-04T11:00:00Z", "ends_at": "2027-03-04T14:00:00Z", "slides": []string{slides}}).
		AssertUnprocessable().
		AssertInvalidMessage("slides", "Slide trình bày đã chọn không hợp lệ.")

	// And the action refuses the form's.
	formSlides := token(organiser.WithHeader("Accept", "application/json").Upload("/admin/forge/uploads?"+url.Values{
		"resource": {"meetups"},
		"record":   {itoa(rust.ID)},
		"field":    {"slides"},
	}.Encode(), nil, deck("Async Rust.pdf")))
	halogentest.CallAction(organiser.WithHeader("Accept", "application/json"), page, "upload-slides", map[string]any{"slides": []string{formSlides}}).
		AssertUnprocessable().
		AssertInvalidMessage("slides", "Slide trình bày đã chọn không hợp lệ.")

	saved := client.Find[models.Meetup](rust.ID)
	if len(saved.Slides.V) != 0 {
		t.Errorf("a refused token reached the meetup: %v", saved.Slides.V)
	}
}

func TestOnlyWhoeverRunsTheActionUploadsForIt(t *testing.T) {
	client := tests.New(t)
	rust := night(t, client, "Rust night", map[string]string{})
	viewer := tests.As(t, client, models.RoleViewer)
	uploadFor(viewer, rust, "upload-slides", "slides", deck("Async Rust.pdf")).AssertForbidden()

	organiser := tests.As(t, client, models.RoleModerator)
	// An action without such a field, and no such action.
	for _, action := range []string{"edit", "publish"} {
		uploadFor(organiser, rust, action, "slides", deck("Async Rust.pdf")).AssertNotFound()
	}
	// The field's rules take PDFs alone.
	uploadFor(organiser, rust, "upload-slides", "slides", webtest.FakeImage("file", "photo.png", 16, 16)).
		AssertUnprocessable().
		AssertInvalid("file")
}

func TestTheFormOffersEachDeckUnderItsName(t *testing.T) {
	client := tests.New(t)
	rust := night(t, client, "Rust night", map[string]string{})
	page := halogentest.ReadFormPage(t, tests.As(t, client, models.RoleModerator).Get("/admin/forge/meetups/"+itoa(rust.ID)+"/edit").AssertOK())
	slides := page.Field("slides")
	if slides["fileNamesField"] != "slide_names" || slides["downloadable"] != true || slides["maxSize"] != 20_480.0 {
		t.Errorf("the slides are %v", slides)
	}
	if names := page.Field("slide_names"); names["component"] != "Hidden" {
		t.Errorf("the decks' names are %v", names)
	}
}

func TestASpeakersDeckUploadsUpToTheSlidesMaxSizeAndNoFurther(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator).WithHeader("Accept", "application/json")
	sized := func(megabytes int) webtest.File {
		file := deck("talk.pdf")
		file.Content = append(file.Content, make([]byte, megabytes<<20)...)
		return file
	}
	fields := url.Values{"resource": {"meetups"}, "field": {"slides"}}

	// A deck over Laravel for Go's 16 MiB for a request with files, within
	// the slides' 20 MiB.
	token(organiser.Upload("/admin/forge/uploads?"+fields.Encode(), nil, sized(18)))

	organiser.Upload("/admin/forge/uploads?"+fields.Encode(), nil, sized(21)).AssertStatus(413)
}
