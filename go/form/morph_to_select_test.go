package form_test

import (
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
)

type leadable interface{ leadable() }

type clip struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`
}

func (*clip) leadable() {}

type liveStream struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func (*liveStream) leadable() {}

type ticket struct {
	ID    string `json:"id"`
	Title string `json:"title"`
}

func (*ticket) leadable() {}

type bulletin struct {
	ID       int64   `json:"id"`
	LeadType *string `json:"lead_type"`
	LeadID   *int64  `json:"lead_id"`
	EditorID int64   `json:"editor_id"`

	Lead   leadable `json:"lead,omitzero" model:"morph_to"`
	Editor *author  `json:"editor,omitzero" model:"belongs_to"`
}

type banner struct {
	ID         int64  `json:"id"`
	TargetType string `json:"target_type"`
	TargetID   int64  `json:"target_id"`

	Target leadable `json:"target,omitzero" model:"morph_to"`
}

func bindBulletin(build func(b *bulletin) form.Component) (bind.Form, error) {
	probe, b := bind.NewProbe[bulletin]()

	return form.New(build(b)).BindForm(probe)
}

func TestAMorphToSelectFusesTheTypeWithASearchOfItsRecords(t *testing.T) {
	bound, err := bindBulletin(func(b *bulletin) form.Component {
		return form.NewMorphToSelect(&b.Lead,
			form.NewMorphToSelectType(func(c *clip) *string { return &c.Title }),
			form.NewMorphToSelectType(func(l *liveStream) *string { return &l.Name }).Label("Stream"),
		).HiddenOn(schema.OperationCreate)
	})
	if err != nil {
		t.Fatal(err)
	}
	group := bound.Schema.Components[0]
	var children []schema.Component
	if err := json.Unmarshal(group.Props["children"], &children); err != nil {
		t.Fatal(err)
	}
	if label := string(group.Props["label"]); label != `"Lead"` || len(children) != 2 {
		t.Fatalf("the group is labelled %s over %d fields", label, len(children))
	}
	for at, want := range []map[string]string{
		{"name": `"lead_type"`, "label": `"Lead type"`},
		{"name": `"lead_id"`, "label": `"Lead"`, "optionsFrom": `"lead_type"`, "searchResults": "true"},
	} {
		for prop, value := range want {
			if got := string(children[at].Props[prop]); got != value {
				t.Errorf("field %d's %s is %s, not %s", at, prop, got, value)
			}
		}
	}
	var types []schema.SelectOption
	if err := json.Unmarshal(children[0].Props["options"], &types); err != nil {
		t.Fatal(err)
	}
	if len(types) != 2 || types[0].Label != "Clip" || types[1].Label != "Stream" ||
		types[0].Value != "clip" || types[1].Value != "live_stream" {
		t.Errorf("the type's options are %+v", types)
	}
	for _, input := range bound.Inputs {
		if input.Writes(schema.OperationCreate) {
			t.Errorf("the create page writes %s, which it hides", input.Field.Column)
		}
	}

	kind, key := bound.Inputs[0], bound.Inputs[1]
	if kind.Morph != nil || len(kind.Selects()) > 0 {
		t.Error("the type chooses a record")
	}
	var related []reflect.Type
	for _, of := range key.Selects() {
		related = append(related, of.Related)
	}
	if want := []reflect.Type{reflect.TypeFor[clip](), reflect.TypeFor[liveStream]()}; !reflect.DeepEqual(related, want) {
		t.Errorf("the key is of %v, not %v", related, want)
	}
	if got := key.OfMorph("live_stream"); got.Related != reflect.TypeFor[liveStream]() || got.Morph != nil {
		t.Errorf("the key of a stream relates to %v", got.Related)
	}
	if got := key.OfMorph("banner"); got.Related != nil || got.OptionLabels != nil {
		t.Errorf("the key of a type that the field doesn't offer relates to %v", got.Related)
	}
	if found, err := key.Options(t.Context(), bind.OptionsQuery{Search: "Rust"}); err != nil || len(found) > 0 {
		t.Errorf("the key without a type offers %v, %v", found, err)
	}
}

type pick struct {
	LeadType *string `json:"lead_type"`
	LeadID   *int64  `json:"lead_id"`

	Lead leadable `json:"lead,omitzero" model:"morph_to"`
}

type newsletter struct {
	ID    int64           `json:"id"`
	Picks db.JSON[[]pick] `json:"picks"`
}

func TestAListsItemsHoldOneWithoutTheTablesOfItsTypes(t *testing.T) {
	picks := func(stream *form.MorphToSelectType) (bind.Form, error) {
		probe, n := bind.NewProbe[newsletter]()

		return form.New(form.NewRepeater(&n.Picks).Schema(func(p *pick) []form.Component {
			return []form.Component{form.NewMorphToSelect(&p.Lead, form.NewMorphToSelectType(func(c *clip) *string { return &c.Title }), stream)}
		})).BindForm(probe)
	}
	bound, err := picks(form.NewMorphToSelectType(func(l *liveStream) *string { return &l.Name }).CreateOptionForm().EditOptionForm())
	if err != nil {
		t.Fatal(err)
	}
	kinds := bound.Inputs[0].Items.Kinds
	if len(kinds) != 1 || len(kinds[0].Inputs) != 2 || kinds[0].Inputs[1].Morph == nil {
		t.Fatalf("the items hold %+v", kinds)
	}
	if key := kinds[0].Inputs[1].OfMorph("live_stream"); key.Field.Column != "lead_id" || key.Related != reflect.TypeFor[liveStream]() || !key.Modals.CreateOptionForm || !key.Modals.EditOptionForm {
		t.Errorf("an item's key of a stream is %s of %v, which opens %+v", key.Field.Column, key.Related, key.Modals)
	}

	_, err = picks(form.NewMorphToSelectType(func(l *liveStream) *string { return &l.Name }).TableSelect())
	if want := "the picks repeater's items can't open a table from the lead_id select"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a type's table in an item fails with %v, not %q", err, want)
	}
}

var leadKinds = langtest.Words{"Stream": "Phát trực tiếp"}

func TestAMorphToSelectTypesLabelFromACatalogReadsInEachRequest(t *testing.T) {
	bound, err := bindBulletin(func(b *bulletin) form.Component {
		return form.NewMorphToSelect(&b.Lead,
			form.NewMorphToSelectType(func(c *clip) *string { return &c.Title }),
			form.NewMorphToSelectType(func(l *liveStream) *string { return &l.Name }).Label("Stream"),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	types := func(components []schema.Component) []string {
		var children []schema.Component
		if err := json.Unmarshal(components[0].Props["children"], &children); err != nil {
			t.Fatal(err)
		}
		var options []schema.SelectOption
		if err := json.Unmarshal(children[0].Props["options"], &options); err != nil {
			t.Fatal(err)
		}
		var labels []string
		for _, option := range options {
			labels = append(labels, option.Label)
		}
		return labels
	}
	if got := types(bound.Schema.Components); !slices.Equal(got, []string{"Clip", "Stream"}) {
		t.Errorf("the types at boot are %q", got)
	}
	adjusted, err := bind.Adjust(leadKinds.In(t, "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	if got := types(adjusted.Components); !slices.Equal(got, []string{"Clip", "Phát trực tiếp"}) {
		t.Errorf("the types in vi are %q", got)
	}
}

func TestAMorphToSelectsNotesReadInEachRequest(t *testing.T) {
	bound, err := bindBulletin(func(b *bulletin) form.Component {
		return form.NewMorphToSelect(&b.Lead, form.NewMorphToSelectType(func(c *clip) *string { return &c.Title })).
			Hint("Stream").
			HelperText(form.Markdown("**Stream**"))
	})
	if err != nil {
		t.Fatal(err)
	}
	notes := func(components []schema.Component) [2]string {
		return [2]string{string(components[0].Props["hint"]), string(components[0].Props["helperTextHtml"])}
	}
	if got := notes(bound.Schema.Components); got != [2]string{`"Stream"`, `"<strong>Stream</strong>"`} {
		t.Errorf("the notes at boot are %s", got)
	}
	words := langtest.Words{"Stream": "Phát trực tiếp", "**Stream**": "**Phát trực tiếp**"}
	adjusted, err := bind.Adjust(words.In(t, "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	if got := notes(adjusted.Components); got != [2]string{`"Phát trực tiếp"`, `"<strong>Phát trực tiếp</strong>"`} {
		t.Errorf("the notes in vi are %s", got)
	}
}

func TestAMorphToSelectIsRequiredUnlessItsColumnsTakeNull(t *testing.T) {
	probe, b := bind.NewProbe[banner]()
	bound, err := form.New(form.NewMorphToSelect(&b.Target, form.NewMorphToSelectType(func(c *clip) *string { return &c.Title }))).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	for _, input := range bound.Inputs {
		if len(input.RequiredOn) == 0 {
			t.Errorf("%s isn't required", input.Field.Column)
		}
	}
	nullable, err := bindBulletin(func(b *bulletin) form.Component {
		return form.NewMorphToSelect(&b.Lead, form.NewMorphToSelectType(func(c *clip) *string { return &c.Title }))
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, input := range nullable.Inputs {
		if len(input.RequiredOn) > 0 {
			t.Errorf("%s, which takes null, is required", input.Field.Column)
		}
	}
}

func TestAMorphToSelectRefusesWhatItsRelationshipCantHold(t *testing.T) {
	for want, build := range map[string]func(b *bulletin) form.Component{
		"the editor relationship is a belongs_to": func(b *bulletin) form.Component {
			return form.NewMorphToSelect(&b.Editor, form.NewMorphToSelectType(func(a *author) *string { return &a.Name }))
		},
		"offers no type of record": func(b *bulletin) form.Component {
			return form.NewMorphToSelect(&b.Lead)
		},
		"form_test.author isn't a form_test.leadable": func(b *bulletin) form.Component {
			return form.NewMorphToSelect(&b.Lead, form.NewMorphToSelectType(func(a *author) *string { return &a.Name }))
		},
		"can't hold the key of form_test.ticket, a string": func(b *bulletin) form.Component {
			return form.NewMorphToSelect(&b.Lead, form.NewMorphToSelectType(func(t *ticket) *string { return &t.Title }))
		},
		"has two types named clip": func(b *bulletin) form.Component {
			return form.NewMorphToSelect(&b.Lead, form.NewMorphToSelectType(func(c *clip) *string { return &c.Title }), form.NewMorphToSelectType(func(c *clip) *string { return &c.Title }))
		},
		"isn't a column of clip": func(b *bulletin) form.Component {
			return form.NewMorphToSelect(&b.Lead, form.NewMorphToSelectType(func(*clip) *string { return new(string) }))
		},
	} {
		if _, err := bindBulletin(build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the form fails with %v, not %q", err, want)
		}
	}
}
