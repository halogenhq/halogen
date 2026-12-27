package form_test

import (
	"context"
	"encoding/json/v2"
	"errors"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
)

func TestACustomLayoutDrawsItsChildrenAndShowsAsAGroupDoes(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewToggle(&s.Published),
			form.NewCustomLayout("Postcard", form.NewTextInput(&s.Title)).
				Props(map[string]string{"stamp": "Hà Nội"}).
				ColumnSpan(2).
				HiddenOn(schema.OperationCreate).
				VisibleWhen(form.Field(&s.Published).IsTrue()),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(bound.Schema.Components[1])
	if err != nil {
		t.Fatal(err)
	}
	published := `{"op":"isTrue","field":"published"}`
	want := `{"component":"Postcard","custom":"layout","props":{"stamp":"Hà Nội"},"columnSpan":{"default":2},"hiddenOn":["create"],"visibleWhen":` + published + `,"children":[` +
		`{"component":"TextInput","name":"title","label":"Title","required":false,"hiddenOn":["create"],"visibleWhen":` + published + `}]}`
	if !equalJSON(t, got, want) {
		t.Errorf("the layout is\n%s\nnot\n%s", got, want)
	}
	if err := halogentest.Validate("schema.schema.json#/$defs/CustomLayout", got); err != nil {
		t.Error(err)
	}
	if title := bound.Inputs[1]; title.Writes(schema.OperationCreate) || !title.Writes(schema.OperationEdit) {
		t.Error("the layout's field is written where the layout hides")
	}
}

// tagProps are the words of a plugin's component from its own catalog.
type tagProps struct {
	Heading i18n.Label  `json:"heading"`
	Count   *i18n.Label `json:"count"`
	Max     int         `json:"max"`
}

func TestACustomComponentsPropsFuncReadsTheRequest(t *testing.T) {
	type room struct{}
	of := func(ctx context.Context) (any, error) {
		name, ok := ctx.Value(room{}).(string)
		if !ok {
			return nil, errors.New("no room")
		}
		return map[string]any{"room": name}, nil
	}
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewCustomField(&s.Title, "TagsInput").PropsFunc(of),
			form.NewCustomLayout("TagsCard", form.NewTextInput(&s.Status)).PropsFunc(of),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"Hall", "Attic"} {
		adjusted, err := bind.Adjust(context.WithValue(t.Context(), room{}, name), bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		shown := bound
		shown.Schema = adjusted
		for i := range 2 {
			if got := component(t, shown, i)["props"]; !reflect.DeepEqual(got, map[string]any{"room": name}) {
				t.Errorf("component %d's props in the %s are %v", i, name, got)
			}
		}
	}
	if _, err := bind.Adjust(t.Context(), bound.Adjustments, bound.Schema); err == nil || !strings.Contains(err.Error(), "no room") {
		t.Errorf("props that fail give %v", err)
	}
}

func TestACustomComponentsPropsReadACatalogsLabelsInEachRequest(t *testing.T) {
	catalog := langtest.Words{"Tags": "Thẻ", ":count of :max tags": ":count trên :max thẻ"}
	count := i18n.LabelOf(":count of :max tags")
	props := tagProps{Heading: i18n.LabelOf("Tags"), Count: &count, Max: 5}
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewCustomField(&s.Title, "TagsInput").Props(props),
			form.NewCustomLayout("TagsCard", form.NewTextInput(&s.Status)).Props(props),
			form.NewCustomField(&s.Words, "PlainInput").Props(map[string]int{"max": 5}),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	for locale, want := range map[string]map[string]any{
		"en": {"heading": "Tags", "count": ":count of :max tags", "max": 5.0},
		"vi": {"heading": "Thẻ", "count": ":count trên :max thẻ", "max": 5.0},
	} {
		adjusted, err := bind.Adjust(catalog.In(t, locale), bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		shown := bound
		shown.Schema = adjusted
		for i := range 2 {
			if got := component(t, shown, i)["props"]; !reflect.DeepEqual(got, want) {
				t.Errorf("component %d's props in %s are %v, not %v", i, locale, got, want)
			}
		}
		if got := component(t, shown, 2)["props"]; !reflect.DeepEqual(got, map[string]any{"max": 5.0}) {
			t.Errorf("props without a label are %v in %s", got, locale)
		}
	}
	if got := component(t, bound, 0)["props"]; !reflect.DeepEqual(got, map[string]any{"heading": "Tags", "count": ":count of :max tags", "max": 5.0}) {
		t.Errorf("the field's props at boot are %v", got)
	}
}

func TestACustomFieldsPropsMayComeWithEachRequest(t *testing.T) {
	type visitor struct{}
	catalog := langtest.Words{"Tags": "Thẻ"}
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewCustomField(&s.Title, "TagsInput").
			Props(tagProps{Heading: i18n.LabelOf("Tags"), Max: 5}).
			PropsFunc(func(ctx context.Context) (any, error) {
				most, ok := ctx.Value(visitor{}).(int)
				if !ok {
					return nil, errors.New("nobody visits")
				}
				return tagProps{Heading: i18n.LabelOf("Tags"), Max: most}, nil
			}))
	})
	if err != nil {
		t.Fatal(err)
	}
	for most, locale := range map[int]string{7: "en", 9: "vi"} {
		ctx := context.WithValue(catalog.In(t, locale), visitor{}, most)
		adjusted, err := bind.Adjust(ctx, bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		shown := bound
		shown.Schema = adjusted
		want := map[string]any{"heading": map[string]string{"en": "Tags", "vi": "Thẻ"}[locale], "count": nil, "max": float64(most)}
		if got := component(t, shown, 0)["props"]; !reflect.DeepEqual(got, want) {
			t.Errorf("the props are %v, not %v", got, want)
		}
	}
	if _, err := bind.Adjust(catalog.In(t, "en"), bound.Adjustments, bound.Schema); err == nil {
		t.Error("a function that fails gives props")
	}
	if got := component(t, bound, 0)["props"]; !reflect.DeepEqual(got, map[string]any{"heading": "Tags", "count": nil, "max": 5.0}) {
		t.Errorf("the field's props at boot are %v", got)
	}
}
