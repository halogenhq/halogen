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

// clean is a form action whose definition sets what a form action can't
// have.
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
			return d.LabelFunc(func(*note) string { return "Clean" })
		},
	} {
		probe, _ := bind.NewProbe[note]()
		if _, err := NewFormAction(clean{define}).BindFormAction(probe); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("want %q, got %v", want, err)
		}
	}

	probe, _ := bind.NewProbe[note]()
	confirmed := clean{func(d *Definition[note, struct{}]) *Definition[note, struct{}] {
		return d.RequiresConfirmation().ModalHeading("Clean the note?")
	}}
	if _, err := NewFormAction(confirmed).BindFormAction(probe); err != nil {
		t.Errorf("a confirmed form action binds with %v", err)
	}
}
