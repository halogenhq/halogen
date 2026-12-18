package form_test

import (
	"encoding/json/v2"
	"slices"
	"testing"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type actionText string

const (
	actionGenerate actionText = "generate"
	actionCopy     actionText = "copy"
)

var actionTexts = i18n.NewCatalog("action-texts", actionGenerate, actionCopy).
	Messages("en", []byte(`{"generate": "Generate from status", "copy": "Copy slug"}`)).
	Messages("vi", []byte(`{"generate": "Tạo từ trạng thái", "copy": "Sao chép slug"}`))

func TestAFormsActionsFromACatalogReadInEachRequest(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(
			form.NewSection("Address").
				HeaderActions(action.NewCopyClientAction(actionTexts.Label(actionCopy), &i.Slug)).
				Schema(form.NewTextInput(&i.Slug).
					HintAction(action.NewSetClientAction(actionTexts.Label(actionGenerate), &i.Slug, &i.Status, schema.DeriveTransformSlug))),
		)
	})
	labels := func(components []schema.Component) []string {
		section := components[0]
		var children []schema.Component
		var header, hint []schema.FormAction
		for prop, into := range map[string]any{"children": &children, "headerActions": &header} {
			if err := json.Unmarshal(section.Props[prop], into); err != nil {
				t.Fatal(err)
			}
		}
		if err := json.Unmarshal(children[0].Props["hintActions"], &hint); err != nil {
			t.Fatal(err)
		}
		if len(header) != 1 || len(hint) != 1 {
			t.Fatalf("the section has %d header actions and the field %d hint actions", len(header), len(hint))
		}
		return []string{header[0].Name, header[0].Label, hint[0].Name, hint[0].Label}
	}
	if got, want := labels(bound.Schema.Components), []string{"copy-slug", "Copy slug", "generate-from-status", "Generate from status"}; !slices.Equal(got, want) {
		t.Errorf("the actions at boot are %q, not %q", got, want)
	}
	adjusted, err := bind.Adjust(i18n.WithLocale(t.Context(), "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	if got, want := labels(adjusted.Components), []string{"copy-slug", "Sao chép slug", "generate-from-status", "Tạo từ trạng thái"}; !slices.Equal(got, want) {
		t.Errorf("the actions in vi are %q, not %q", got, want)
	}
}
