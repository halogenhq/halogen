package halogen_test

import (
	"context"
	"encoding/json/v2"
	"io"
	"net/http"
	"net/url"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func TestTheUploadRouteTakesARelatedFieldsFilesByItsRules(t *testing.T) {
	workshops := halogen.For[staffer]().NewResource[workshop]().Policy(workshopPolicy()).
		Form(func(w *workshop) *form.Form {
			return form.New(
				form.NewTextInput(&w.Title).Required(),
				form.NewRelatedCustomField[workshop](&w.Topics, "TopicsInput", workshopTopics{}).
					Uploads(form.NewFileRules().Image().MaxSize(1)),
			)
		}).
		Table(func(w *workshop) *table.Table { return table.New(table.NewTextColumn(&w.Title)) })
	panel := halogen.NewPanel("admin", staffersOnly).
		Renderer(halogentest.NewFixtureRenderer()).
		AssetModules(testModule(halogen.CustomElements{}).Components("TopicsInput")).
		Resources(workshops)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.FakeDisk("local"))
	editor := client.ActingAs(&staffer{ID: 1}).WithHeader("Accept", "application/json")
	upload := func(field string, file webtest.File) *webtest.Response {
		return editor.Upload("/admin/uploads?"+url.Values{"resource": {"workshops"}, "field": {field}}.Encode(), nil, file)
	}

	upload("topics", webtest.FakeImage("file", "topic.png", 16, 16)).AssertOK().
		AssertJSONPathWhere("token", func(token string) bool { return token != "" })
	upload("topics", webtest.FakeFile("file", "topic.pdf", 2)).AssertInvalid("file")
	upload("title", webtest.FakeImage("file", "title.png", 16, 16)).AssertNotFound()
}

type signing struct {
	Scan   string `json:"scan"`
	Closed bool   `json:"closed"`
}

// signBulletin reads the scan that its modal uploads, and refuses it while the bulletin is closed.
type signBulletin struct{ read *[]string }

func (signBulletin) Definition(d *action.Definition[struct{}, signing]) *action.Definition[struct{}, signing] {
	return d.Schema(func(in *signing) []form.Component {
		return []form.Component{
			form.NewCustomField(&in.Scan, "TopicsInput").Uploads(form.NewFileRules().Image()),
			form.NewToggle(&in.Closed),
		}
	})
}

func (signBulletin) Authorize(context.Context, *staffer) error { return nil }

func (s signBulletin) Handle(ctx context.Context, _ *staffer, in signing) (*action.Result, error) {
	scan, err := form.TakeUpload(ctx, in.Scan)
	if err != nil {
		return nil, err
	}
	file, err := scan.Open(ctx)
	if err != nil {
		return nil, err
	}
	defer func() { _ = file.Close() }()
	if _, err := io.Copy(io.Discard, file); err != nil {
		return nil, err
	}
	*s.read = append(*s.read, scan.Name())
	if in.Closed {
		var invalid validation.Errors
		invalid.Add("closed", "Open the bulletin first.")
		return nil, &web.InputError{Fields: invalid}
	}

	return action.Success("Signed."), nil
}

func TestAnActionTakesTheFilesOfItsModalsCustomField(t *testing.T) {
	var read []string
	allStaff := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", allStaff).
		Renderer(halogentest.NewFixtureRenderer()).
		AssetModules(testModule(halogen.CustomElements{}).Components("TopicsInput")).
		Pages(halogen.NewPage[preferences]("Bulletin", allStaff).HeaderActions(action.NewPageAction(signBulletin{&read})))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.FakeDisk("local"))
	editor := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) }).
		WithHeader("Accept", "application/json")
	waiting := func() int {
		count := 0
		for _, err := range client.Disk("local").AllFiles(client.Context(), "halogen-tmp") {
			if err != nil {
				t.Fatal(err)
			}
			count++
		}
		return count
	}
	editor.Get("/admin/bulletin").AssertOK()
	response := editor.Upload("/admin/uploads?"+url.Values{"page": {"bulletin"}, "action": {"sign-bulletin"}, "field": {"scan"}}.Encode(), nil,
		webtest.FakeImage("file", "scan.png", 16, 16)).AssertOK()
	var uploaded struct {
		Token string `json:"token"`
	}
	if err := json.Unmarshal([]byte(response.Body), &uploaded); err != nil {
		t.Fatal(err)
	}
	sign := func(token string, closed bool) *webtest.Response {
		return editor.WithoutRedirects().PostJSON("/admin/bulletin/actions/sign-bulletin", map[string]any{"scan": token, "closed": closed})
	}

	sign("another session's", false).AssertInvalid("scan")
	if len(read) != 0 || waiting() != 1 {
		t.Fatalf("a token that names no upload read %v", read)
	}
	sign(uploaded.Token, true).AssertInvalid("closed")
	if waiting() != 1 {
		t.Fatal("a run that fails leaves no upload to run again with")
	}
	sign(uploaded.Token, false).AssertStatus(http.StatusFound)
	if len(read) != 2 || read[1] != "scan.png" || waiting() != 0 {
		t.Errorf("the run read %v and left %d uploads", read, waiting())
	}
}

func TestAnUploadIsTakenInARunThatUploadsAlone(t *testing.T) {
	if _, err := form.TakeUpload(t.Context(), "token"); err == nil || !strings.Contains(err.Error(), "no such action runs on this context") {
		t.Errorf("outside a run, TakeUpload answers %v", err)
	}
	err := hooks(books().ToolbarActions(action.NewBulkAction(signBooks{}))).Boot()
	if want := "whose modal uploads files: a bulk action takes no uploads"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a bulk action whose custom field uploads boots with %v", err)
	}
}

type signBooks struct{}

func (signBooks) Definition(d *action.Definition[book, signing]) *action.Definition[book, signing] {
	return d.Schema(func(in *signing) []form.Component {
		return []form.Component{form.NewCustomField(&in.Scan, "TopicsInput").Uploads(form.NewFileRules())}
	})
}

func (signBooks) Authorize(context.Context, *user, *book) error { return nil }

func (signBooks) Handle(context.Context, *book, *user, signing) error { return nil }
