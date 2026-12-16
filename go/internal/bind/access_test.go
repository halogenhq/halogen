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
	deny := &bind.Ability{Allows: func(context.Context) (bool, error) { return false, nil }}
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

func TestAListsItemsLeaveOutTheFieldsAndValuesThatAccessHides(t *testing.T) {
	deny := &bind.Ability{Allows: func(context.Context) (bool, error) { return false, nil }}
	speakers := []bind.Input{{Field: bind.Field{Column: "name"}}, {Field: bind.Field{Column: "email"}, VisibleFor: deny}}
	sponsor := []bind.Input{{Field: bind.Field{Column: "name"}}, {Field: bind.Field{Column: "fee"}, VisibleFor: deny}}
	access, err := bind.ResolveAccess(t.Context(), []bind.Input{
		{Field: bind.Field{Column: "speakers"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: speakers}}}},
		{Field: bind.Field{Column: "sections"}, Items: &bind.Items{Blocks: true, Kinds: []bind.ItemKind{
			{Block: "heading", Inputs: []bind.Input{{Field: bind.Field{Column: "name"}}}},
			{Block: "sponsor", Inputs: sponsor},
		}}},
	})
	if err != nil {
		t.Fatal(err)
	}
	var form schema.Form
	if err := json.Unmarshal([]byte(`{"components":[
		{"component":"Repeater","name":"speakers","children":[{"component":"TextInput","name":"name"},{"component":"TextInput","name":"email"}]},
		{"component":"Builder","name":"sections","blocks":[
			{"name":"heading","children":[{"component":"TextInput","name":"name"}]},
			{"name":"sponsor","children":[{"component":"TextInput","name":"name"},{"component":"TextInput","name":"fee"}]}
		]}
	]}`), &form); err != nil {
		t.Fatal(err)
	}
	record := schema.ResourceRecord{
		"speakers": jsontext.Value(`[{"name":"Ann","email":"ann@forge.test"}]`),
		"sections": jsontext.Value(`[{"type":"heading","data":{"name":"News"}},{"type":"sponsor","data":{"name":"Acme","fee":900}}]`),
	}

	got, err := json.Marshal(access.Form(form).Components)
	if err != nil {
		t.Fatal(err)
	}
	access.Hide(record)

	want := `[{"component":"Repeater","name":"speakers","children":[{"component":"TextInput","name":"name"}]},` +
		`{"component":"Builder","name":"sections","blocks":[{"name":"heading","children":[{"component":"TextInput","name":"name"}]},` +
		`{"name":"sponsor","children":[{"component":"TextInput","name":"name"}]}]}]`
	var a, b any
	if json.Unmarshal(got, &a) != nil || json.Unmarshal([]byte(want), &b) != nil || !equal(a, b) {
		t.Errorf("the form is\n%s\nnot\n%s", got, want)
	}
	for column, want := range map[string]string{
		"speakers": `[{"name":"Ann"}]`,
		"sections": `[{"data":{"name":"News"},"type":"heading"},{"data":{"name":"Acme"},"type":"sponsor"}]`,
	} {
		if string(record[column]) != want {
			t.Errorf("the record's %s are %s, not %s", column, record[column], want)
		}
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
	defaults, err := bind.ResolveDefaults(t.Context(), inputs)
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(bind.Fill(form, defaults).Components)
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"component":"Section","children":[{"component":"DateTimePicker","name":"sends_at","default":"2026-12-14T09:00:00Z"}]}]`
	var a, b any
	if json.Unmarshal(got, &a) != nil || json.Unmarshal([]byte(want), &b) != nil || !equal(a, b) {
		t.Errorf("the form is %s, not %s", got, want)
	}
}

func equal(a, b any) bool {
	x, err := json.Marshal(a, json.Deterministic(true))
	if err != nil {
		return false
	}
	y, err := json.Marshal(b, json.Deterministic(true))

	return err == nil && string(x) == string(y)
}

func TestALensWithholdsWhatItsResourcesTableWithholdsUnlessItHasTheColumn(t *testing.T) {
	deny := &bind.Ability{Allows: func(context.Context) (bool, error) { return false, nil }}
	shows := func(names ...string) *bind.Table {
		table := &bind.Table{}
		for _, name := range names {
			encoded, err := json.Marshal(name)
			if err != nil {
				t.Fatal(err)
			}
			table.Schema.Columns = append(table.Schema.Columns, schema.Column{Component: "TextColumn", Props: map[string]jsontext.Value{"name": encoded}})
		}

		return table
	}
	own := shows("title", "fee", "cost")
	own.VisibleFor = map[string]*bind.Ability{"fee": deny, "cost": deny}
	lens := shows("title", "cost")
	lens.Filters = []bind.Filter{{Name: "paid", Column: "fee"}, {Name: "cheap", Column: "cost"}}
	lens.WithholdAs(own)

	seen, withheld, err := lens.For(t.Context())
	if err != nil {
		t.Fatal(err)
	}
	if len(withheld) != 1 || withheld[0] != "fee" {
		t.Errorf("the lens withholds %v", withheld)
	}
	if len(seen.Filters) != 1 || seen.Filters[0].Name != "cheap" {
		t.Errorf("the lens offers the filters %+v", seen.Filters)
	}
}
