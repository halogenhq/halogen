package samples

import (
	"net/url"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	"shop/docs/resources/file-library/admin"
	"shop/docs/resources/file-library/migrations"
	library "shop/docs/resources/file-library/models"
	"shop/policies"
	"shop/tests"
)

func TestACampaignUploadsAPictureThatOthersChooseAndNoOneDeletes(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{halogen.NewPanel("admin", policies.ViewPanel).
			Renderer(react.New()).
			Resources(admin.Assets(), admin.Folders(), admin.Campaigns())}
		options.Migrations = append(options.Migrations, db.Migration{Name: "2026_12_27_000001_create_library_tables", Run: migrations.CreateLibraryTables})
	}), laraveltest.FakeDisk("public"))
	user := client.Create(factories.User)
	browser := client.ActingAs(&user).Client

	const picture = "/admin/campaigns/fields/picture_id"
	token := browser.WithHeader("Accept", "application/json").
		Upload("/admin/uploads?"+url.Values{"resource": {"assets"}, "field": {"file"}}.Encode(), nil, webtest.FakeImage("file", "sale.png", 32, 24)).
		AssertOK().JSON[map[string]string]()["token"]
	browser.WithoutRedirects().
		PostJSON(picture+"/option-form", map[string]any{"title": "Summer sale", "file": token, "folder_id": nil}).
		AssertFound()
	asset, err := model.Query[library.Asset]().First(client.Context())
	if err != nil || asset.Title != "Summer sale" || !strings.HasPrefix(asset.File, "library/") {
		t.Fatalf("the select added %+v, %v", asset, err)
	}
	client.Disk("public").AssertExists(asset.File)

	offered := halogentest.ReadSelectTable(t, browser.GetJSON(picture+"/table"))
	if len(offered.Options) != 1 || offered.Options[0].Label != "Summer sale" {
		t.Fatalf("the table offers %v", offered.Options)
	}
	if shown := string(offered.Records.Paginator.Data[0]["file"]); !strings.Contains(shown, asset.File) || !strings.Contains(shown, "/storage/") {
		t.Errorf("the table shows the picture at %s", shown)
	}

	browser.WithoutRedirects().PostJSON("/admin/campaigns", map[string]any{"name": "July letter", "picture_id": asset.ID}).AssertFound()
	browser.WithoutRedirects().PostJSON("/admin/assets/1/actions/delete", map[string]any{})
	if _, err := model.Find[library.Asset](client.Context(), asset.ID); err != nil {
		t.Errorf("the picture of a campaign is gone: %v", err)
	}
	client.Disk("public").AssertExists(asset.File)
}

func TestSeveralPicturesJoinTheLibraryUnderTheNamesOfTheirFiles(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{halogen.NewPanel("admin", policies.ViewPanel).
			Renderer(react.New()).
			Resources(admin.AssetsAtOnce(), admin.Folders())}
		options.Migrations = append(options.Migrations, db.Migration{Name: "2026_12_27_000001_create_library_tables", Run: migrations.CreateLibraryTables})
	}), laraveltest.FakeDisk("public"))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff).Client

	var tokens []string
	for _, name := range []string{"Summer sale.png", "Winter sale.png"} {
		tokens = append(tokens, browser.WithHeader("Accept", "application/json").
			Upload("/admin/uploads?"+url.Values{"resource": {"assets"}, "action": {"upload-pictures"}, "field": {"pictures"}}.Encode(), nil, webtest.FakeImage("file", name, 32, 24)).
			AssertOK().JSON[map[string]string]()["token"])
	}
	halogentest.CallResourceAction(browser.WithoutRedirects(), "/admin/assets", "upload-pictures", map[string]any{"pictures": tokens, "names": map[string]string{}}).AssertFound()

	added, err := model.Query[library.Asset]().OrderBy("title").Get(client.Context())
	if err != nil || len(added) != 2 || added[0].Title != "Summer sale" || added[1].Title != "Winter sale" {
		t.Fatalf("the library holds %+v, %v", added, err)
	}
	for _, asset := range added {
		if !strings.HasPrefix(asset.File, "library/") {
			t.Errorf("the picture is at %s", asset.File)
		}
		client.Disk("public").AssertExists(asset.File)
	}
}
