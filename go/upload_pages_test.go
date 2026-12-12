package halogen_test

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"net/url"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
)

// The pages of these tests are fixtures: a notice board whose header action
// pins a poster, and a bulletin schema page and a home dashboard that do the
// same.

type poster struct {
	Path string `json:"path"`
}

// pinPoster keeps the path of the poster that it pins.
type pinPoster struct{ pinned *[]string }

func (pinPoster) Definition(d *action.Definition[struct{}, poster]) *action.Definition[struct{}, poster] {
	return d.Schema(func(in *poster) []form.Component {
		return []form.Component{form.NewFileUpload(&in.Path).Disk("public").Directory("posters").Required()}
	})
}

func (pinPoster) Authorize(_ context.Context, u *staffer) error { return auth.Allow(u.ID != 2) }

func (p pinPoster) Handle(_ context.Context, _ *staffer, in poster) (*action.Result, error) {
	*p.pinned = append(*p.pinned, in.Path)

	return action.Success("Pinned."), nil
}

type noticeBoard struct{}

func (noticeBoard) Component() string                         { return "NoticeBoard" }
func (noticeBoard) Slug() string                              { return "notice-board" }
func (noticeBoard) Title(context.Context) string              { return "Notice board" }
func (noticeBoard) Authorize(context.Context, *staffer) error { return nil }
func (noticeBoard) Props(context.Context, *staffer, struct{}) (struct{}, error) {
	return struct{}{}, nil
}

func TestAPageActionsModalUploadsForItsOwnRun(t *testing.T) {
	var board, bulletin, home []string
	renderer := halogentest.NewFixtureRenderer()
	allStaff := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", allStaff()).Renderer(renderer).
		CustomPages(halogen.NewCustomPage(noticeBoard{}).HeaderActions(action.NewPageAction(pinPoster{&board}))).
		Pages(halogen.NewPage[preferences, staffer]("Bulletin", allStaff).HeaderActions(action.NewPageAction(pinPoster{&bulletin}))).
		Dashboards(halogen.NewDashboard[staffer, struct{}]("").HeaderActions(action.NewPageAction(pinPoster{&home}))).
		AssetModules(testModule(renderer).Pages("NoticeBoard"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}, laraveltest.FakeDisk("local", "public"))
	as := func(who staffer) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &who) }).
			WithHeader("Accept", "application/json")
	}
	upload := func(browser *webtest.Client, page string) *webtest.Response {
		return browser.Upload("/admin/uploads", url.Values{"page": {page}, "action": {"pin-poster"}, "field": {"path"}},
			webtest.FakeImage("file", "poster.png", 16, 16))
	}
	token := func(response *webtest.Response) string {
		var body struct {
			Token string `json:"token"`
		}
		if err := json.Unmarshal([]byte(response.AssertOK().Body), &body); err != nil || body.Token == "" {
			t.Fatalf("the upload answered %s", response.Body)
		}
		return body.Token
	}

	editor := as(staffer{ID: 1})
	editor.Get("/admin/notice-board").AssertOK()
	pinned := token(upload(editor, "notice-board"))
	editor.WithoutRedirects().PostJSON("/admin/notice-board/actions/pin-poster", map[string]any{"path": pinned}).AssertStatus(http.StatusFound)
	if len(board) != 1 {
		t.Fatalf("the board pinned %v", board)
	}
	client.Disk("public").AssertExists(board[0])

	editor.WithoutRedirects().PostJSON("/admin/bulletin/actions/pin-poster", map[string]any{"path": token(upload(editor, "bulletin"))}).AssertStatus(http.StatusFound)
	if len(bulletin) != 1 {
		t.Fatalf("the bulletin pinned %v", bulletin)
	}

	// The home dashboard is the page at the panel's own path.
	editor.Get("/admin").AssertOK()
	editor.WithoutRedirects().PostJSON("/admin/actions/pin-poster", map[string]any{"path": token(upload(editor, ""))}).AssertStatus(http.StatusFound)
	if len(home) != 1 {
		t.Fatalf("the dashboard pinned %v", home)
	}

	// A token binds to the modal it was uploaded for.
	other := token(upload(editor, ""))
	editor.WithoutRedirects().PostJSON("/admin/notice-board/actions/pin-poster", map[string]any{"path": other}).AssertStatus(http.StatusUnprocessableEntity)
	var posters []string
	for path, err := range client.Disk("public").Files(client.Context(), "posters") {
		if err != nil {
			t.Fatal(err)
		}
		posters = append(posters, path)
	}
	if len(posters) != 3 || len(board) != 1 {
		t.Errorf("the posters on the disk are %v, the three pinned ones", posters)
	}

	// A user whom the action refuses uploads nothing for it, and a page
	// without the action has no field to upload to.
	upload(as(staffer{ID: 2}), "notice-board").AssertStatus(http.StatusForbidden)
	upload(editor, "notice").AssertStatus(http.StatusNotFound)
	editor.Upload("/admin/uploads", url.Values{"action": {"pin-poster"}, "field": {"path"}}, webtest.FakeImage("file", "poster.png", 16, 16)).
		AssertStatus(http.StatusNotFound)
}
