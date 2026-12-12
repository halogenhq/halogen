package posts

import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestASaveKeepsTheContentsBlocksMentionsAndTablesAndDropsScript(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	card := `<div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:1}"></div>`
	mention := `<p><span data-type="mention" data-id="1" data-label="Ann" data-mention-suggestion-char="@">@Ann</span>, check this.</p>`
	table := `<table><tbody><tr><th colspan="2"><p>Crate</p></th></tr></tbody></table>`

	draft, err := model.Find[models.Post](ctx, 2)
	if err != nil {
		t.Fatal(err)
	}

	editor.From("/admin/forge/posts/2/edit").
		PatchJSON("/admin/forge/posts/2", map[string]any{
			"title":   draft.Title,
			"content": `<p style="color: red; position: fixed">Hi</p>` + card + mention + table + `<div data-type="customBlock" data-id="poll" data-config="{}"></div><img src="x" onerror="steal()">`,
		}).
		AssertSessionMissing("errors")

	post, err := model.Find[models.Post](ctx, 2)
	if err != nil {
		t.Fatal(err)
	}
	want := `<p style="color:red">Hi</p>` + card + mention + table + `<img src="x">`
	if post.Content == nil || *post.Content != want {
		t.Errorf("the saved content is %s, not %s", *post.Content, want)
	}
}

func TestAPostWithoutAReadingTimeOpensWithOneFromItsWords(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	words := ""
	for range 401 {
		words += "word "
	}
	if _, err := model.Query[models.Post]().WhereEq("id", 2).Update(ctx, map[string]any{"reading_time": nil, "content": "<p>" + words + "</p><p>end</p>"}); err != nil {
		t.Fatal(err)
	}

	// 402 words at 200 a minute.
	editor.Get("/admin/forge/posts/2/edit").AssertProp("record.reading_time", 3)
}
