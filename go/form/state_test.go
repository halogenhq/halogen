package form_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"
	"testing"
	"time"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestALiveFieldSaysWhenItSendsTheStateOnlyWithAHook(t *testing.T) {
	hook := func(context.Context, *form.State) error { return nil }
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).AfterStateUpdated(hook),
			form.NewTextInput(&s.Status).LiveDebounced(500*time.Millisecond).AfterStateUpdated(hook),
			form.NewToggle(&s.Published).LiveOnBlur(),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	var live []*schema.LiveField
	for _, component := range bound.Schema.Components {
		var field schema.FieldBase
		if err := json.Unmarshal(mustJSON(t, component), &field); err != nil {
			t.Fatal(err)
		}
		live = append(live, field.Live)
	}
	got := string(mustJSON(t, live))
	if want := `[{},{"debounce":500},null]`; got != want {
		t.Errorf("the fields are live as %s, not %s", got, want)
	}
	if bound.Inputs[2].StateUpdated != nil {
		t.Error("a field without a hook has one bound")
	}
}

func TestAHookReadsAndSetsTheStateByTheFormsFields(t *testing.T) {
	var operation schema.Operation
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).AfterStateUpdated(func(_ context.Context, state *form.State) error {
				operation = state.Operation()
				title, _ := state.Get(&s.Title)
				words, ok := state.Get(&s.Words)
				if !ok {
					words = -1
				}
				state.Set(&s.Words, words+len(title))
				state.SetOptions(&s.Status, schema.SelectOption{Value: "draft", Label: "Draft"})
				state.SetHidden(&s.Published, true)
				state.SetRequired(&s.Status, true)
				state.SetDisabled(&s.Words, false)
				return nil
			}),
			form.NewTextInput(&s.Words),
			form.NewSelect(&s.Status).Options(form.Option("draft", "Draft"), form.Option("ready", "Ready")),
			form.NewToggle(&s.Published),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	for values, want := range map[string]string{
		`{"title":"Hello","words":"2"}`:   `{"fields":{"published":{"hidden":true},"status":{"options":[{"label":"Draft","value":"draft"}],"required":true},"words":{"disabled":false}},"state":{"words":7}}`,
		`{"title":"Hello","words":"two"}`: `{"fields":{"published":{"hidden":true},"status":{"options":[{"label":"Draft","value":"draft"}],"required":true},"words":{"disabled":false}},"state":{"words":4}}`,
	} {
		var state map[string]jsontext.Value
		if err := json.Unmarshal([]byte(values), &state); err != nil {
			t.Fatal(err)
		}
		patch, err := bound.Inputs[0].StateUpdated(t.Context(), bind.FormState{Operation: schema.OperationEdit, Values: state})
		if err != nil {
			t.Fatal(err)
		}
		if got := mustJSON(t, patch); !equalJSON(t, got, want) {
			t.Errorf("%s patches\n%s\nnot\n%s", values, got, want)
		}
	}
	if operation != schema.OperationEdit {
		t.Errorf("the hook runs on %q, not on the edit page", operation)
	}
}

func TestAHookThatNamesNoFieldOfTheFormFails(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Title).AfterStateUpdated(func(_ context.Context, state *form.State) error {
			state.Set(new(string), "elsewhere")
			return nil
		}))
	})
	if err != nil {
		t.Fatal(err)
	}
	if _, err := bound.Inputs[0].StateUpdated(t.Context(), bind.FormState{Operation: schema.OperationCreate, Values: map[string]jsontext.Value{}}); err == nil {
		t.Error("a hook that sets a value outside the form succeeds")
	}
}

func TestAHookReadsTheItemsOfARelationship(t *testing.T) {
	var read []*stage
	probe, j := journeys()
	bound, err := form.New(
		form.NewHasManyRepeater(&j.Stages).
			Schema(func(s *stage) []form.Component {
				return []form.Component{form.NewTextInput(&s.Title), form.NewTextInput(&s.Place)}
			}).
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				read = state.Items(&j.Stages)
				return nil
			}),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	for values, want := range map[string]string{
		`{"stages":[{"id":4,"title":"Coast","place":"2"},{"title":"Pass","place":"far"},{"title":null,"unknown":1}]}`: `[{"id":4,"title":"Coast","place":2},{"title":"Pass"},{}]`,
		`{"stages":null}`: `[]`,
		`{}`:              `[]`,
	} {
		var state map[string]jsontext.Value
		if err := json.Unmarshal([]byte(values), &state); err != nil {
			t.Fatal(err)
		}
		if _, err := bound.Inputs[0].StateUpdated(t.Context(), bind.FormState{Operation: schema.OperationEdit, Values: state}); err != nil {
			t.Fatal(err)
		}
		var stages []*stage
		if err := json.Unmarshal([]byte(want), &stages); err != nil {
			t.Fatal(err)
		}
		if len(read) != len(stages) || len(stages) > 0 && !reflect.DeepEqual(read, stages) {
			t.Errorf("%s holds %+v, not %+v", values, read, stages)
		}
	}
}

func TestAHookSetsTheFieldsOfTheItemsThatItReads(t *testing.T) {
	probe, j := journeys()
	bound, err := form.New(
		form.NewHasManyRepeater(&j.Stages).
			Schema(func(s *stage) []form.Component {
				return []form.Component{form.NewTextInput(&s.Title), form.NewTextInput(&s.Place), form.NewHasManyRepeater(&s.Sights).Schema(func(s *sight) []form.Component {
					return []form.Component{form.NewTextInput(&s.Name)}
				})}
			}).
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				for i, stage := range state.Items(&j.Stages) {
					if _, ok := state.Get(&stage.Place); !ok {
						state.Set(&stage.Place, int32(i+1))
						state.SetDisabled(&stage.Place, true)
					}
					for _, sight := range state.Items(&stage.Sights) {
						state.Set(&sight.Name, sight.Name+" of "+stage.Title)
					}
				}
				var total int32
				var sights string
				for _, stage := range state.Items(&j.Stages) {
					total += stage.Place
					for _, sight := range state.Items(&stage.Sights) {
						sights += sight.Name
					}
				}
				if total != 6 || sights != "Cape of Coast" {
					t.Errorf("the hook reads %d and %q after what it set", total, sights)
				}
				return nil
			}),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	state := map[string]jsontext.Value{"stages": jsontext.Value(`[{"id":4,"title":"Coast","place":"4","sights":[{"name":"Cape"}]},{"title":"Pass","place":""}]`)}
	patch, err := bound.Inputs[0].StateUpdated(t.Context(), bind.FormState{Operation: schema.OperationEdit, Values: state})
	if err != nil {
		t.Fatal(err)
	}
	if got, want := mustJSON(t, patch), `{"fields":{"stages.1.place":{"disabled":true}},"state":{"stages.0.sights.0.name":"Cape of Coast","stages.1.place":2}}`; !equalJSON(t, got, want) {
		t.Errorf("the hook patches\n%s\nnot\n%s", got, want)
	}
}

func TestAHookSetsTheFieldsOfTheItemsOfAJSONColumn(t *testing.T) {
	type link struct {
		URL   string `json:"url"`
		Label string `json:"label"`
	}
	type page struct {
		ID    int64            `json:"id"`
		Links *db.JSON[[]link] `json:"links"`
	}
	probe, p := bind.NewProbe[page]()
	bound, err := form.New(
		form.NewRepeater(&p.Links).
			Schema(func(l *link) []form.Component {
				return []form.Component{form.NewTextInput(&l.URL), form.NewTextInput(&l.Label)}
			}).
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				for _, link := range state.Items(&p.Links.V) {
					if link.Label == "" {
						state.Set(&link.Label, link.URL)
					}
				}
				if links, _ := state.Get(&p.Links); links.V[1].Label != "/about" {
					t.Errorf("the hook reads %+v after what it set", links.V)
				}
				return nil
			}),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	state := map[string]jsontext.Value{"links": jsontext.Value(`[{"url":"/","label":"Home"},{"url":"/about","label":null}]`)}
	patch, err := bound.Inputs[0].StateUpdated(t.Context(), bind.FormState{Operation: schema.OperationEdit, Values: state})
	if err != nil {
		t.Fatal(err)
	}
	if got, want := mustJSON(t, patch), `{"state":{"links.1.label":"/about"}}`; !equalJSON(t, got, want) {
		t.Errorf("the hook patches %s, not %s", got, want)
	}
}

func TestAHookAddsAndRemovesItems(t *testing.T) {
	probe, j := journeys()
	bound, err := form.New(
		form.NewHasManyRepeater(&j.Stages).
			Schema(func(s *stage) []form.Component {
				return []form.Component{form.NewTextInput(&s.Title), form.NewTextInput(&s.Place), form.NewHasManyRepeater(&s.Sights).Schema(func(s *sight) []form.Component {
					return []form.Component{form.NewTextInput(&s.Name)}
				})}
			}).
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				for _, stage := range state.Items(&j.Stages) {
					if stage.Title == "" {
						state.RemoveItem(stage)
					}
				}
				for _, title := range []string{"Pass", "Lake"} {
					stage, ok := state.AddItem(&j.Stages)
					if !ok {
						break
					}
					if stage.Place != 7 || len(state.Items(&stage.Sights)) != 1 {
						t.Errorf("an added item holds %+v, not its defaults", stage)
					}
					state.Set(&stage.Title, title)
					state.SetRequired(&stage.Place, true)
					if sight, ok := state.AddItem(&stage.Sights); ok {
						state.Set(&sight.Name, "Hut")
					}
				}
				var titles []string
				for _, stage := range state.Items(&j.Stages) {
					titles = append(titles, stage.Title)
				}
				if want := []string{"Coast", "Pass"}; !slices.Equal(titles, want) {
					t.Errorf("the hook reads %v after what it changed, not %v", titles, want)
				}
				return nil
			}),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	sights := map[string]bind.StateList{"sights": {Start: map[string]jsontext.Value{}}}
	start := map[string]jsontext.Value{"place": jsontext.Value(`7`), "sights": jsontext.Value(`[{"name":"Cape"}]`)}
	patch, err := bound.Inputs[0].StateUpdated(t.Context(), bind.FormState{
		Operation: schema.OperationEdit,
		Values:    map[string]jsontext.Value{"stages": jsontext.Value(`[{"title":""},{"title":"Coast"}]`)},
		Lists:     map[string]bind.StateList{"stages": {Start: start, MaxItems: new(2), Lists: sights}},
	})
	if err != nil {
		t.Fatal(err)
	}
	want := `{"items":{"stages":[1,null],"stages.1.sights":[0,null]},"fields":{"stages.1.place":{"required":true}},"state":{"stages.1.title":"Pass","stages.1.sights.1.name":"Hut"}}`
	if got := mustJSON(t, patch); !equalJSON(t, got, want) {
		t.Errorf("the hook patches\n%s\nnot\n%s", got, want)
	}
}

func TestAListThatTheUserMayNotChangeKeepsItsItems(t *testing.T) {
	probe, j := journeys()
	bound, err := form.New(
		form.NewHasManyRepeater(&j.Stages).Schema(titled).AfterStateUpdated(func(_ context.Context, state *form.State) error {
			state.RemoveItem(state.Items(&j.Stages)[0])
			if _, ok := state.AddItem(&j.Stages); ok || len(state.Items(&j.Stages)) != 1 {
				t.Error("the hook changes the items of a locked list")
			}
			return nil
		}),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	patch, err := bound.Inputs[0].StateUpdated(t.Context(), bind.FormState{
		Operation: schema.OperationEdit,
		Values:    map[string]jsontext.Value{"stages": jsontext.Value(`[{"title":"Coast"}]`)},
		Lists:     map[string]bind.StateList{"stages": {IsLocked: true}},
	})
	if err != nil {
		t.Fatal(err)
	}
	if len(patch.Items) != 0 {
		t.Errorf("the hook patches the items %v", patch.Items)
	}
}

func TestAListThatAHookSetsWholeGoesWholeWithTheItemsThatItChangesThen(t *testing.T) {
	type link struct {
		URL string `json:"url"`
	}
	type page struct {
		ID    int64           `json:"id"`
		Links db.JSON[[]link] `json:"links"`
	}
	probe, p := bind.NewProbe[page]()
	bound, err := form.New(
		form.NewRepeater(&p.Links).
			Schema(func(l *link) []form.Component { return []form.Component{form.NewTextInput(&l.URL)} }).
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				state.Set(&p.Links, db.JSON[[]link]{V: []link{{URL: "/"}, {URL: "/about"}}})
				state.RemoveItem(state.Items(&p.Links.V)[0])
				if added, ok := state.AddItem(&p.Links.V); ok {
					state.Set(&added.URL, "/news")
					state.SetDisabled(&added.URL, true)
				}
				return nil
			}),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	patch, err := bound.Inputs[0].StateUpdated(t.Context(), bind.FormState{
		Operation: schema.OperationEdit,
		Values:    map[string]jsontext.Value{"links": jsontext.Value(`[]`)},
		Lists:     map[string]bind.StateList{"links": {Start: map[string]jsontext.Value{}}},
	})
	if err != nil {
		t.Fatal(err)
	}
	if got, want := mustJSON(t, patch), `{"fields":{"links.1.url":{"disabled":true}},"state":{"links":[{"url":"/about"},{"url":"/news"}]}}`; !equalJSON(t, got, want) {
		t.Errorf("the hook patches %s, not %s", got, want)
	}
}

func mustJSON(t *testing.T, value any) []byte {
	t.Helper()
	data, err := json.Marshal(value)
	if err != nil {
		t.Fatal(err)
	}

	return data
}
