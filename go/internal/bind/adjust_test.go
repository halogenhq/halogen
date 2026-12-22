package bind_test

import (
	"context"
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestAFormLeavesOutTheComponentsThatARequestDeniesAndSetsTheOthersProps(t *testing.T) {
	var form schema.Form
	if err := json.Unmarshal([]byte(`{"components":[
		{"component":"TextInput","name":"title","label":"Title"},
		{"component":"Tabs","children":[
			{"component":"Tab","key":"words","children":[{"component":"TextInput","name":"words"}]},
			{"component":"Tab","key":"fee","children":[{"component":"TextInput","name":"fee"}]}
		]},
		{"component":"Section","heading":"Publishing","children":[{"component":"Toggle","name":"published"}]}
	]}`), &form); err != nil {
		t.Fatal(err)
	}
	allow := func(allowed bool) *bind.Ability {
		return &bind.Ability{Allows: func(context.Context) (bool, error) { return allowed, nil }}
	}
	props := func(set map[string]any) func(context.Context) (map[string]any, error) {
		return func(context.Context) (map[string]any, error) { return set, nil }
	}
	adjusted, err := bind.Adjust(t.Context(), []bind.Adjustment{
		{Path: []int{0}, Props: props(map[string]any{"label": "Tiêu đề"})},
		{Path: []int{1, 0, 0}, Props: props(map[string]any{"liveValidation": true})},
		{Path: []int{1, 1}, VisibleFor: allow(false)},
		{Path: []int{2}, VisibleFor: allow(true), Props: props(nil)},
	}, form)
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(adjusted.Components)
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"component":"TextInput","name":"title","label":"Tiêu đề"},` +
		`{"component":"Tabs","children":[{"component":"Tab","key":"words","children":[{"component":"TextInput","name":"words","liveValidation":true}]}]},` +
		`{"component":"Section","heading":"Publishing","children":[{"component":"Toggle","name":"published"}]}]`
	var a, b any
	if json.Unmarshal(got, &a) != nil || json.Unmarshal([]byte(want), &b) != nil || !equal(a, b) {
		t.Errorf("the form is\n%s\nnot\n%s", got, want)
	}
	if again, err := json.Marshal(form.Components); err != nil || string(again) == string(got) {
		t.Error("adjusting the form changed the bound one")
	}
}

func TestAColumnGroupsLabelStaysTheRequestsOwn(t *testing.T) {
	bound := schema.Table{ColumnGroups: []schema.ColumnGroup{{Label: "Dates"}}}
	adjusted, err := bind.AdjustedTable{{Part: bind.TableColumnGroup, Label: new("Ngày")}}.Table(bound)
	if err != nil {
		t.Fatal(err)
	}
	if adjusted.ColumnGroups[0].Label != "Ngày" || bound.ColumnGroups[0].Label != "Dates" {
		t.Errorf("the request's label is %q and the bound one's %q", adjusted.ColumnGroups[0].Label, bound.ColumnGroups[0].Label)
	}
}
