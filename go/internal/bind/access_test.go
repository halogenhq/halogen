package bind_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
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

func TestARecordLeavesOutWhatAnyOfItsFieldsAndEntriesHides(t *testing.T) {
	deny := &bind.Ability{Allows: func(context.Context) (bool, error) { return false, nil }}
	fields, err := bind.ResolveAccess(t.Context(), []bind.Input{{
		Field: bind.Field{Column: "speakers"},
		Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: []bind.Input{{Field: bind.Field{Column: "email"}, VisibleFor: deny}}}}},
	}})
	if err != nil {
		t.Fatal(err)
	}
	entries, err := bind.ResolveEntryAccess(t.Context(), []bind.Entry{
		{Name: "title"},
		{Name: "fee", VisibleFor: deny},
		{Name: "speakers", Items: []bind.Entry{{Name: "name"}, {Name: "phone", VisibleFor: deny}}},
		{Name: "speakers", Items: []bind.Entry{{Name: "github", VisibleFor: deny}}},
	})
	if err != nil {
		t.Fatal(err)
	}

	for name, test := range map[string]struct {
		hide func(record schema.ResourceRecord)
		want string
	}{
		"what either hides":       {fields.Hiding(entries).Hide, `{"speakers":[{"name":"Ann"}],"title":"Rust"}`},
		"the items' fields alone": {fields.Hiding(entries).HideItems, `{"fee":900,"speakers":[{"name":"Ann"}],"title":"Rust"}`},
		"the fields' own access":  {fields.Hide, `{"fee":900,"speakers":[{"github":"ann","name":"Ann","phone":"1"}],"title":"Rust"}`},
	} {
		record := schema.ResourceRecord{
			"title": jsontext.Value(`"Rust"`), "fee": jsontext.Value("900"),
			"speakers": jsontext.Value(`[{"name":"Ann","email":"ann@forge.test","phone":"1","github":"ann"}]`),
		}
		test.hide(record)
		if got, err := json.Marshal(record, json.Deterministic(true)); err != nil || string(got) != test.want {
			t.Errorf("%s leaves %s, not %s: %v", name, got, test.want, err)
		}
	}
}

func TestEntriesHideANameThatTheyDeclareAndShowNoneOf(t *testing.T) {
	deny := &bind.Ability{Allows: func(context.Context) (bool, error) { return false, nil }}
	allow := &bind.Ability{Allows: func(context.Context) (bool, error) { return true, nil }}
	for name, test := range map[string]struct {
		entries []bind.Entry
		want    string
	}{
		"a name with no rule":        {[]bind.Entry{{Name: "fee"}}, `{"fee":900,"speakers":[{"email":"ann@forge.test","name":"Ann"}]}`},
		"a name that the user sees":  {[]bind.Entry{{Name: "fee", VisibleFor: allow}}, `{"fee":900,"speakers":[{"email":"ann@forge.test","name":"Ann"}]}`},
		"two entries of one name":    {[]bind.Entry{{Name: "fee", VisibleFor: deny}, {Name: "fee", VisibleFor: allow}}, `{"speakers":[{"email":"ann@forge.test","name":"Ann"}]}`},
		"a list that one entry cuts": {[]bind.Entry{{Name: "speakers", Items: []bind.Entry{{Name: "name"}, {Name: "email", VisibleFor: deny}}}}, `{"fee":900,"speakers":[{"name":"Ann"}]}`},
		"a list that another shows": {[]bind.Entry{
			{Name: "speakers", Items: []bind.Entry{{Name: "name"}, {Name: "email", VisibleFor: deny}}},
			{Name: "speakers", Items: []bind.Entry{{Name: "email"}}},
		}, `{"fee":900,"speakers":[{"email":"ann@forge.test","name":"Ann"}]}`},
	} {
		access, err := bind.ResolveEntryAccess(t.Context(), test.entries)
		if err != nil {
			t.Fatal(err)
		}
		record := schema.ResourceRecord{"fee": jsontext.Value("900"), "speakers": jsontext.Value(`[{"email":"ann@forge.test","name":"Ann"}]`)}
		access.Hide(record)
		if got, err := json.Marshal(record, json.Deterministic(true)); err != nil || string(got) != test.want {
			t.Errorf("%s leaves %s, not %s: %v", name, got, test.want, err)
		}
	}
}

func TestMasksHideWhatEntriesComputeOfARecordAndItsItems(t *testing.T) {
	column := reflect.TypeFor[string]()
	masks := bind.Masks([]bind.Entry{
		{Name: "title", Type: column},
		{Name: "price"},
		{Name: "author", Relations: []bind.Relation{{Name: "author"}}},
		{Name: "speakers", Type: column, Items: []bind.Entry{{Name: "name", Type: column}, {Name: "email"}}},
	})
	record := schema.ResourceRecord{
		"title": jsontext.Value(`"Rust"`), "price": jsontext.Value("900"), "author": jsontext.Value(`"Ann"`),
		"speakers": jsontext.Value(`[{"email":"lan@forge.test","name":"Lan"}]`),
	}
	masks.Hide(record)
	if got, err := json.Marshal(record, json.Deterministic(true)); err != nil || string(got) != `{"author":"Ann","speakers":[{"name":"Lan"}],"title":"Rust"}` {
		t.Errorf("the record reads %s: %v", got, err)
	}
}

func TestAReadLeavesOutWhatAVisibleFuncRefuses(t *testing.T) {
	type speaker struct {
		Name    string `json:"name"`
		Keynote bool   `json:"keynote"`
	}
	entries := []bind.Entry{
		{Name: "title"},
		{Name: "fee", VisibleOn: func(record any) bool { return record.(string) == "open" }},
		{Name: "speakers", Items: []bind.Entry{
			{Name: "name"},
			{Name: "github", VisibleOn: func(item any) bool { return item.(*speaker).Keynote }},
		}, Repeated: func(any, schema.ResourceRecord) ([]any, error) {
			return []any{&speaker{"Lan", true}, &speaker{"Marco", false}}, nil
		}},
	}
	const speakers = `[{"github":"lan","name":"Lan"},{"github":"marco","name":"Marco"}]`
	whole := schema.ResourceRecord{"title": jsontext.Value(`"Rust"`), "fee": jsontext.Value("900"), "speakers": jsontext.Value(speakers)}
	for name, test := range map[string]struct {
		record, speakers string
		own              bool
		want             string
	}{
		"a record that shows its fee":    {"open", speakers, true, `{"fee":900,"speakers":[{"github":"lan","name":"Lan"},{"name":"Marco"}],"title":"Rust"}`},
		"a record that refuses it":       {"closed", speakers, true, `{"speakers":[{"github":"lan","name":"Lan"},{"name":"Marco"}],"title":"Rust"}`},
		"a representation with its list": {"closed", `[{"name":"Lan","github":"lan"},{"name":"Marco","github":"marco"}]`, false, `{"speakers":[{"github":"lan","name":"Lan"},{"name":"Marco"}],"title":"Rust"}`},
		"a representation in its order":  {"closed", `[{"github":"marco","name":"Marco"},{"github":"lan","name":"Lan"}]`, false, `{"speakers":[{"name":"Marco"},{"name":"Lan"}],"title":"Rust"}`},
		"a representation of some items": {"closed", `[{"github":"marco","name":"Marco"}]`, false, `{"speakers":[{"name":"Marco"}],"title":"Rust"}`},
	} {
		values := schema.ResourceRecord{"title": jsontext.Value(`"Rust"`), "fee": jsontext.Value("900"), "speakers": jsontext.Value(test.speakers)}
		if err := bind.HideRefused(entries, test.record, whole, values, test.own); err != nil {
			t.Fatal(err)
		}
		if got, err := json.Marshal(values, json.Deterministic(true)); err != nil || string(got) != test.want {
			t.Errorf("%s reads %s, not %s: %v", name, got, test.want, err)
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

func TestAListsItemsStartWithTheDefaultsThatTheRequestGives(t *testing.T) {
	starts := func(value string) func(context.Context) (jsontext.Value, error) {
		return func(context.Context) (jsontext.Value, error) { return jsontext.Value(value), nil }
	}
	name := bind.Input{Field: bind.Field{Column: "name"}, DefaultFunc: starts(`"Ann"`)}
	inputs := []bind.Input{
		{Field: bind.Field{Column: "teams"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: []bind.Input{
			{Field: bind.Field{Column: "members"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: []bind.Input{name}}}}},
		}}}}},
		{Field: bind.Field{Column: "sections"}, Items: &bind.Items{Blocks: true, Kinds: []bind.ItemKind{{Block: "story", Inputs: []bind.Input{name}}, {Block: "note"}}}},
	}
	form := func(start string) string {
		field := `{"component":"TextInput","name":"name"` + start + `}`
		return `[{"component":"Repeater","name":"teams","children":[{"component":"Section","children":[{"component":"Repeater","name":"members","children":[` + field + `]}]}]},` +
			`{"component":"Builder","name":"sections","blocks":[{"name":"story","children":[` + field + `]},{"name":"note","children":[{"component":"TextInput","name":"name"}]}]}]`
	}
	var declared schema.Form
	if err := json.Unmarshal([]byte(`{"components":`+form("")+`}`), &declared); err != nil {
		t.Fatal(err)
	}
	defaults, err := bind.ResolveDefaults(t.Context(), inputs)
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(bind.Fill(declared, defaults).Components)
	if err != nil {
		t.Fatal(err)
	}
	var a, b any
	if json.Unmarshal(got, &a) != nil || json.Unmarshal([]byte(form(`,"default":"Ann"`)), &b) != nil || !equal(a, b) {
		t.Errorf("the form is %s", got)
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

func TestASelectShowsTheModalsGrantedToItAndToEachOfItsTypes(t *testing.T) {
	adjustments := []bind.Adjustment{{Path: []int{0}, Select: &bind.Input{Field: bind.Field{Column: "lead_id"}}}}
	form := schema.Form{Components: []schema.Component{{Props: map[string]jsontext.Value{}}}}
	for want, grants := range map[string]map[string]bind.SelectModals{
		`{}`: {"": {}},
		`{"createOptionForm":true,"tableSelect":true}`: {"": {CreateOptionForm: true, TableSelect: true}},
		`{"typeModals":{"meetup":{"createOptionForm":true,"editOptionForm":true},"post":{"tableSelect":true}}}`: {
			"meetup": {CreateOptionForm: true, EditOptionForm: true},
			"post":   {TableSelect: true},
		},
	} {
		ctx := bind.GrantingModals(t.Context(), func(context.Context, bind.Input) (map[string]bind.SelectModals, error) { return grants, nil })
		shown, err := bind.Adjust(ctx, adjustments, form)
		if err != nil {
			t.Fatal(err)
		}
		if got, err := json.Marshal(shown.Components[0].Props, json.Deterministic(true)); err != nil || string(got) != want {
			t.Errorf("%v shows %s, not %s: %v", grants, got, want, err)
		}
	}
	shown, err := bind.Adjust(t.Context(), adjustments, form)
	if err != nil || len(shown.Components[0].Props) > 0 {
		t.Errorf("a page that grants no modal shows %v: %v", shown.Components, err)
	}
}

func TestAReadOnlyFieldShowsNoModalOfItsOwnOrOfItsItems(t *testing.T) {
	inputs := []bind.Input{{Field: bind.Field{Column: "tags"}}, {Field: bind.Field{Column: "sections"}, Items: &bind.Items{Blocks: true}}}
	form := schema.Form{Components: []schema.Component{
		{Component: "Select", Props: map[string]jsontext.Value{"name": jsontext.Value(`"tags"`), "createOptionForm": jsontext.Value("true")}},
		{Component: "Builder", Props: map[string]jsontext.Value{"name": jsontext.Value(`"sections"`), "blocks": jsontext.Value(
			`[{"name":"pick","children":[{"component":"Section","children":[{"component":"Select","name":"lead_id","editOptionForm":true,"typeModals":{}}]}]}]`,
		)}},
	}}
	shown, err := json.Marshal(bind.Access{}.LockAll(inputs).Form(form).Components, json.Deterministic(true))
	want := `[{"component":"Select","name":"tags","readOnly":true},{"blocks":[{"children":[{"children":[{"component":"Select","name":"lead_id"}],"component":"Section"}],"name":"pick"}],"component":"Builder","name":"sections","readOnly":true}]`
	if err != nil || sorted(t, shown) != sorted(t, []byte(want)) {
		t.Errorf("a locked form is %s: %v", shown, err)
	}
}

func sorted(t *testing.T, encoded []byte) string {
	t.Helper()
	var value any
	if err := json.Unmarshal(encoded, &value); err != nil {
		t.Fatal(err)
	}
	canonical, err := json.Marshal(value, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}

	return string(canonical)
}

func TestAPolymorphicRecordSelectOpensNoModalOfAnyTypeOutsideAResourcesForm(t *testing.T) {
	lead := bind.Input{Field: bind.Field{Column: "lead_id"}, Morph: &bind.Morph{Types: []bind.MorphType{
		{Name: "meetup"},
		{Name: "post", Modals: bind.SelectModals{TableSelect: true}},
	}}}
	problems := bind.ModalProblems([]bind.Input{lead}, "its form")
	want := "its form can't open a modal from the lead_id select, which only the form of a resource or of a relation manager does: drop CreateOptionForm, CreateOptionFormWith, EditOptionForm and TableSelect"
	if len(problems) != 1 || problems[0].Error() != want {
		t.Errorf("the problems are %v", problems)
	}
	lead.Morph.Types[1].Modals = bind.SelectModals{}
	if problems := bind.ModalProblems([]bind.Input{lead}, "its form"); len(problems) != 0 {
		t.Errorf("a select of no modal has the problems %v", problems)
	}
}

func TestAFieldInsideAListIsLockedByItselfAndByEachListAroundIt(t *testing.T) {
	ability := func(allowed bool) *bind.Ability {
		return &bind.Ability{Allows: func(context.Context) (bool, error) { return allowed, nil }}
	}
	list := func(column string, editable bool, kinds ...bind.ItemKind) bind.Input {
		return bind.Input{Field: bind.Field{Column: column}, EditableFor: ability(editable), Items: &bind.Items{Blocks: kinds[0].Block != "", Kinds: kinds}}
	}
	fields := []bind.Input{
		{Field: bind.Field{Column: "name"}},
		{Field: bind.Field{Column: "email"}, VisibleFor: ability(false)},
		{Field: bind.Field{Column: "logo"}, EditableFor: ability(false)},
	}
	access, err := bind.ResolveAccess(t.Context(), []bind.Input{
		list("speakers", true, bind.ItemKind{Inputs: append(fields, list("links", true, bind.ItemKind{Inputs: fields}))}),
		list("sections", true, bind.ItemKind{Block: "sponsor", Inputs: fields}, bind.ItemKind{Block: "talk", Inputs: fields[:1]}),
		list("slides", false, bind.ItemKind{Inputs: fields[:1]}),
	})
	if err != nil {
		t.Fatal(err)
	}
	for path, want := range map[string][2]bool{
		"speakers": {false, false}, "speakers.name": {false, false}, "speakers.email": {true, true}, "speakers.logo": {false, true},
		"speakers.links.name": {false, false}, "speakers.links.email": {true, true},
		"sections.sponsor.name": {false, false}, "sections.sponsor.email": {true, true}, "sections.talk.name": {false, false},
		"slides.name": {false, true},
	} {
		if hidden, locked := access.At(path); hidden != want[0] || locked != want[1] {
			t.Errorf("%s is hidden: %v, and locked: %v", path, hidden, locked)
		}
	}
}
