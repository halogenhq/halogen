package action

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

type rewriting struct {
	Body string `json:"body"`
}

type rewrite struct {
	body func(in *rewriting) form.Component
}

func (r rewrite) Definition(d *Definition[note, rewriting]) *Definition[note, rewriting] {
	return d.Schema(func(in *rewriting) []form.Component { return []form.Component{r.body(in)} })
}

func (rewrite) Authorize(context.Context, *editor, *note) error { return nil }

func (rewrite) Handle(context.Context, *note, *editor, rewriting) (*Result, error) { return nil, nil }

func TestAnActionsModalRefusesAUniqueRuleThatNamesNoColumn(t *testing.T) {
	bindModal := func(body func(in *rewriting) form.Component) error {
		_, err := NewRecordAction[note, editor, rewriting](rewrite{body}).BindAction(bind.ActionTarget{Model: reflect.TypeFor[note]()})
		return err
	}

	err := bindModal(func(in *rewriting) form.Component { return form.NewTextInput(&in.Body).Unique() })
	if want := "the rewrite action's modal: its form can't have the unique rule of body, which needs a table: name the column that it checks, as in UniqueIn("; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("want %q, got %v", want, err)
	}
	if err := bindModal(func(in *rewriting) form.Component {
		return form.NewTextInput(&in.Body).UniqueIn(func(n *note) *string { return &n.Body })
	}); err != nil {
		t.Errorf("a modal that names the column binds with %v", err)
	}
}
