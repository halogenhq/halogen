package form_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"testing"
	"time"

	"halogenhq.dev/halogen/form"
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
		patch, err := bound.Inputs[0].StateUpdated(t.Context(), schema.OperationEdit, state)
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
	if _, err := bound.Inputs[0].StateUpdated(t.Context(), schema.OperationCreate, map[string]jsontext.Value{}); err == nil {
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
		if _, err := bound.Inputs[0].StateUpdated(t.Context(), schema.OperationEdit, state); err != nil {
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

func mustJSON(t *testing.T, value any) []byte {
	t.Helper()
	data, err := json.Marshal(value)
	if err != nil {
		t.Fatal(err)
	}

	return data
}
