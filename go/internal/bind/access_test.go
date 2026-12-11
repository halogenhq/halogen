package bind_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestAFormLeavesOutTheFieldsThatAccessHidesAndLocksTheReadOnlyOnes(t *testing.T) {
	deny := func(context.Context) (bool, error) { return false, nil }
	access, err := bind.ResolveAccess(t.Context(), []bind.Input{
		{Field: bind.Field{Column: "fee"}, VisibleFor: deny},
		{Field: bind.Field{Column: "published"}, EditableFor: deny},
		{Field: bind.Field{Column: "title"}},
	})
	if err != nil {
		t.Fatal(err)
	}
	var form schema.Form
	if err := json.Unmarshal([]byte(`{"components":[
		{"component":"TextInput","name":"title"},
		{"component":"Section","heading":"Publishing","children":[{"component":"Toggle","name":"published"},{"component":"TextInput","name":"fee"}]},
		{"component":"Repeater","name":"items","children":[{"component":"TextInput","name":"fee"}]}
	]}`), &form); err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(access.Form(form).Components)
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"component":"TextInput","name":"title"},` +
		`{"component":"Section","heading":"Publishing","children":[{"component":"Toggle","name":"published","readOnly":true}]},` +
		`{"component":"Repeater","name":"items","children":[{"component":"TextInput","name":"fee"}]}]`
	var a, b any
	if json.Unmarshal(got, &a) != nil || json.Unmarshal([]byte(want), &b) != nil || !equal(a, b) {
		t.Errorf("the form is\n%s\nnot\n%s", got, want)
	}
	if !access.IsLocked("fee") || !access.IsLocked("published") || access.IsLocked("title") || access.IsHidden("published") {
		t.Error("access locks the wrong columns")
	}
}

func TestAColumnThatOneInputWritesOnAPageIsntLockedByAnotherThatDoesnt(t *testing.T) {
	inputs := []bind.Input{
		{Field: bind.Field{Column: "summary"}, Unwritten: []schema.Operation{schema.OperationEdit}},
		{Field: bind.Field{Column: "summary"}, Unwritten: []schema.Operation{schema.OperationCreate}},
		{Field: bind.Field{Column: "author_id"}, Unwritten: []schema.Operation{schema.OperationEdit}},
	}
	states, _, _ := bind.ResolveStates(inputs, map[string]any{"summary": "A summary", "author_id": 3}, schema.OperationEdit, bind.Access{})
	if states.IsExcluded("summary") || !states.IsExcluded("author_id") {
		t.Errorf("on edit, the summary is excluded %v and the author %v", states.IsExcluded("summary"), states.IsExcluded("author_id"))
	}
}

func TestAFormStartsWithTheDefaultsThatTheRequestGives(t *testing.T) {
	inputs := []bind.Input{{
		Field:       bind.Field{Column: "sends_at"},
		DefaultFunc: func(context.Context) (jsontext.Value, error) { return jsontext.Value(`"2026-12-14T09:00:00Z"`), nil },
	}}
	var form schema.Form
	if err := json.Unmarshal([]byte(`{"components":[{"component":"Section","children":[{"component":"DateTimePicker","name":"sends_at"}]}]}`), &form); err != nil {
		t.Fatal(err)
	}
	form, err := bind.Defaults(t.Context(), inputs, form)
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(form.Components)
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"component":"Section","children":[{"component":"DateTimePicker","name":"sends_at","default":"2026-12-14T09:00:00Z"}]}]`
	var a, b any
	if json.Unmarshal(got, &a) != nil || json.Unmarshal([]byte(want), &b) != nil || !equal(a, b) {
		t.Errorf("the form is %s, not %s", got, want)
	}
}

// equal reports whether two decoded JSON values are alike.
func equal(a, b any) bool {
	x, err := json.Marshal(a, json.Deterministic(true))
	if err != nil {
		return false
	}
	y, err := json.Marshal(b, json.Deterministic(true))

	return err == nil && string(x) == string(y)
}
