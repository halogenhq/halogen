package halogen_test

import (
	"net/url"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func TestTheUploadRouteTakesARelatedFieldsFilesByItsRules(t *testing.T) {
	workshops := panels.NewResource[workshop]().Policy(open[workshop]()).
		Form(func(w *workshop) *form.Form {
			return form.New(
				form.NewTextInput(&w.Title).Required(),
				form.NewRelatedCustomField[workshop](&w.Topics, "TopicsInput", workshopTopics{}).
					Uploads(form.NewFileRules().Image().MaxSize(1)),
			)
		}).
		Table(func(w *workshop) *table.Table { return table.New(table.NewTextColumn(&w.Title)) })
	panel := halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		AssetModules(halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").Components("TopicsInput")).
		Resources(workshops)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.FakeDisk("local"))
	editor := client.ActingAs(&user{ID: 1}).WithHeader("Accept", "application/json")
	upload := func(field string, file webtest.File) *webtest.Response {
		return editor.Upload("/admin/uploads?"+url.Values{"resource": {"workshops"}, "field": {field}}.Encode(), nil, file)
	}

	upload("topics", webtest.FakeImage("file", "topic.png", 16, 16)).AssertOK().
		AssertJSONPathWhere("token", func(token string) bool { return token != "" })
	upload("topics", webtest.FakeFile("file", "topic.pdf", 2)).AssertInvalid("file")
	upload("title", webtest.FakeImage("file", "title.png", 16, 16)).AssertNotFound()
}
