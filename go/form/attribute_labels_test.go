package form_test

import (
	"context"
	"encoding/json/v2"
	"slices"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/schema"
)

// The panel's attribute map, as its Vietnamese translations give it.
func inVietnamese() context.Context {
	attributes := localize.Translations{localize.Attributes: {"vi": {"slug": "đường dẫn", "status": "trạng thái"}}}

	return localize.WithTranslations(i18n.WithLocale(context.Background(), "vi"), attributes)
}

func TestAFieldThatSetsNoLabelReadsThePanelsAttributeMap(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(
			form.NewTextInput(&i.Slug).Required(),
			form.NewTextInput(&i.Status).Label("State"),
			form.NewTextInput(&i.Keywords),
		)
	})
	labels := func(components []schema.Component) []string {
		var labels []string
		for _, component := range components {
			var label string
			if err := json.Unmarshal(component.Props["label"], &label); err != nil {
				t.Fatal(err)
			}
			labels = append(labels, label)
		}
		return labels
	}
	if got, want := labels(bound.Schema.Components), []string{"Slug", "State", "Keywords"}; !slices.Equal(got, want) {
		t.Errorf("the labels at boot are %q, not %q", got, want)
	}
	ctx := inVietnamese()
	adjusted, err := bind.Adjust(ctx, bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	// The field's own label wins, and a column that the map leaves out keeps its words.
	if got, want := labels(adjusted.Components), []string{"Đường dẫn", "State", "Keywords"}; !slices.Equal(got, want) {
		t.Errorf("the labels in vi are %q, not %q", got, want)
	}
	if attribute := bound.Inputs[0].AttributeIn(ctx); attribute != "đường dẫn" {
		t.Errorf("the messages name the slug %q", attribute)
	}
}
