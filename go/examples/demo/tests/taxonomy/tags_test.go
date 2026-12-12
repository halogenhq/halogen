package taxonomy

import (
	"fmt"
	"strings"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestAnEditorCreatesATagFromThePostFormWhichTheSelectChooses(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	tags := halogentest.ReadFormPage(t, editor.Get("/admin/forge/posts/create").AssertOK()).Field("tags")
	if tags["createOptionForm"] != true || tags["editOptionForm"] != nil {
		t.Errorf("the tags select offers %v and %v", tags["createOptionForm"], tags["editOptionForm"])
	}

	// The modal shows the tag resource's own create form, in Vietnamese,
	// which Minh Nguyen, the editor, reads.
	answer := editor.Get("/admin/forge/posts/fields/tags/option-form").AssertOK()
	if err := halogentest.Validate("schema.schema.json#/$defs/OptionForm", []byte(answer.Body)); err != nil {
		t.Error(err)
	}
	modal := answer.JSON[schema.OptionForm]()
	if modal.Heading != "Tạo tag" || modal.Resource != "tags" || modal.ResourceURL != "/admin/forge/tags" {
		t.Errorf("the modal is %q of %s at %s", modal.Heading, modal.Resource, modal.ResourceURL)
	}
	var fields []string
	for _, component := range modal.Form.Components {
		fields = append(fields, strings.Trim(string(component.Props["name"]), `"`))
	}
	if fmt.Sprint(fields) != "[name handle]" {
		t.Errorf("the tag form's fields are %v", fields)
	}

	// The tag saves through the tag resource's write path, and comes back as
	// the option to choose.
	kotlin := map[string]any{"name": "Kotlin", "handle": "kotlin"}
	back := editor.From("/admin/forge/posts/create").PostJSON("/admin/forge/posts/fields/tags/option-form", kotlin).AssertOK()
	tag, err := model.Query[models.Tag]().WhereEq("name", "Kotlin").First(client.Context())
	if err != nil {
		t.Fatalf("the tag isn't created: %v", err)
	}
	back.AssertFlash("option.value", fmt.Sprint(tag.ID)).AssertFlash("option.label", "Kotlin")

	// The tag resource's validation holds: its name is unique.
	editor.WithHeader("Accept", "application/json").
		PostJSON("/admin/forge/posts/fields/tags/option-form", kotlin).
		AssertUnprocessable().
		AssertInvalid("name", "handle")
}

func TestAWriterWhomTheTagPolicyKeepsFromCreatingTagsSeesNoCreateButton(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	author := actAs(client.Client.NewBrowser(), "author").WithoutRedirects()

	tags := halogentest.ReadFormPage(t, author.Get("/admin/forge/posts/create").AssertOK()).Field("tags")
	if _, ok := tags["createOptionForm"]; ok {
		t.Errorf("the tags select offers the author its create form")
	}
	author.Get("/admin/forge/posts/fields/tags/option-form").AssertForbidden()
	author.PostJSON("/admin/forge/posts/fields/tags/option-form", map[string]any{"name": "Go", "handle": "go"}).AssertForbidden()
	if found, err := model.Query[models.Tag]().WhereEq("name", "Go").Exists(client.Context()); err != nil || found {
		t.Errorf("the author created the Go tag: %v, %v", found, err)
	}

	// A select without an option form has none to open, whoever asks.
	editor := actAs(client.Client.NewBrowser(), "editor")
	editor.Get("/admin/forge/posts/fields/category_id/option-form").AssertForbidden()
	editor.Get("/admin/forge/posts/fields/tags/option-form/1").AssertForbidden()
}
