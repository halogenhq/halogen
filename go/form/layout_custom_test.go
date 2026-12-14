package form_test

import (
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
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
