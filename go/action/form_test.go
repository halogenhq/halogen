package action

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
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

func (clean) Handle(context.Context, *form.State, *note, *editor) (*Result, error) {
	return None(), nil
}

func TestAFormActionRefusesWhatOnlyARecordActionsModalHas(t *testing.T) {
	for want, define := range map[string]func(d *Definition[note, struct{}]) *Definition[note, struct{}]{
		"the clean form action has no modal of its own": func(d *Definition[note, struct{}]) *Definition[note, struct{}] {
			return d.Schema(func(*struct{}) []form.Component { return nil })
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
