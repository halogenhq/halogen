package action

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type note struct {
	ID   int64  `json:"id"`
	Body string `json:"body"`
}

type clean struct {
	define func(d *Definition[note, struct{}]) *Definition[note, struct{}]
}

func (c clean) Definition(d *Definition[note, struct{}]) *Definition[note, struct{}] {
	return c.define(d)
}

func (clean) Authorize(context.Context, *editor, *note) error { return nil }

func (clean) Handle(context.Context, *form.State, *note, *editor, struct{}) (*Result, error) {
	return None(), nil
}

func TestAFormActionRefusesWhatOnlyARecordActionsModalHas(t *testing.T) {
	for want, define := range map[string]func(d *Definition[note, struct{}]) *Definition[note, struct{}]{
		"its modal is a dialog that starts from its fields' defaults": func(d *Definition[note, struct{}]) *Definition[note, struct{}] {
			return d.SlideOver()
		},
		"the clean form action has no key bindings": func(d *Definition[note, struct{}]) *Definition[note, struct{}] {
			return d.KeyBindings(NewKeyBinding(KeyS).Alt())
		},
		"the clean form action reads no record": func(d *Definition[note, struct{}]) *Definition[note, struct{}] {
			return d.VisibleFunc(func(*note) bool { return true })
		},
		"the clean form action patches no row": func(d *Definition[note, struct{}]) *Definition[note, struct{}] {
			return d.Optimistic(func(n *note) *RowPatch { return NewRowPatch().Set(&n.Body, "") })
		},
		"the clean form action reads no record and no badge for each request": func(d *Definition[note, struct{}]) *Definition[note, struct{}] {
			return d.LabelFunc(func(context.Context, *note) string { return "Clean" })
		},
	} {
		probe, _ := bind.NewProbe[note]()
		if _, err := NewFormAction(clean{define}).BindFormAction(probe, nil); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("want %q, got %v", want, err)
		}
	}

	probe, _ := bind.NewProbe[note]()
	confirmed := clean{func(d *Definition[note, struct{}]) *Definition[note, struct{}] {
		return d.RequiresConfirmation().ModalHeading("Clean the note?")
	}}
	if _, err := NewFormAction(confirmed).BindFormAction(probe, nil); err != nil {
		t.Errorf("a confirmed form action binds with %v", err)
	}
}

type addressee struct {
	Name string `json:"name"`
}

type address struct {
	component func(in *addressee) form.Component
}

func (a address) Definition(d *Definition[note, addressee]) *Definition[note, addressee] {
	return d.Schema(func(in *addressee) []form.Component { return []form.Component{a.component(in)} })
}

func (address) Authorize(context.Context, *editor, *note) error { return nil }

func (address) Handle(context.Context, *form.State, *note, *editor, addressee) (*Result, error) {
	return None(), nil
}

func TestTheModalOfAFormActionWorksInTheBrowserAlone(t *testing.T) {
	probe, _ := bind.NewProbe[note]()
	bound, err := NewFormAction(address{func(in *addressee) form.Component { return form.NewTextInput(&in.Name).Required() }}).BindFormAction(probe, nil)
	if err != nil {
		t.Fatal(err)
	}
	if len(bound.Schema.Schema) != 1 || len(bound.Modal.Inputs) != 1 || bound.Schema.ModalWidth != schema.Width2XL {
		t.Errorf("the modal has %d components, %d inputs and the width %q", len(bound.Schema.Schema), len(bound.Modal.Inputs), bound.Schema.ModalWidth)
	}

	live := address{func(in *addressee) form.Component {
		return form.NewTextInput(&in.Name).AfterStateUpdated(func(context.Context, *form.State) error { return nil })
	}}
	want := "the address form action's modal can't have the field name"
	if _, err := NewFormAction(live).BindFormAction(probe, nil); err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("want %q, got %v", want, err)
	}

	notice := address{func(*addressee) form.Component {
		return form.NewCallout("Ask an editor first").VisibleFor(func() auth.Ability[editor] {
			return func(context.Context, *editor) error { return auth.Deny("") }
		})
	}}
	want = "the address form action's modal can't show a component by a policy"
	if _, err := NewFormAction(notice).BindFormAction(probe, nil); err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("want %q, got %v", want, err)
	}
}

func TestAFilledModalLeavesItsSecretsOut(t *testing.T) {
	inputs := []bind.Input{{Field: bind.Field{Column: "name"}}, {Field: bind.Field{Column: "key"}, Password: true}}
	fill := map[string]any{"name": "The Forge", "key": form.NewSecret("sk_live_stored")}
	shown, err := shownFill(context.Background(), inputs, fill)
	if err != nil || string(shown["name"]) != `"The Forge"` {
		t.Fatalf("the modal shows %v: %v", shown, err)
	}
	if key, ok := shown["key"]; ok {
		t.Errorf("the modal shows the key %s", key)
	}
}
