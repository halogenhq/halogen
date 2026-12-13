package action

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

type comment struct {
	ID     int64  `json:"id"`
	Status string `json:"status"`
	Pinned bool   `json:"pinned"`
}

type runs struct{}

func (runs) Authorize(context.Context, *editor, *comment) error { return nil }

type approveSelected struct{ runs }

func (approveSelected) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	return d.Optimistic(func(c *comment) *RowPatch { return NewRowPatch().Set(&c.Status, "approved") })
}

func (approveSelected) Handle(context.Context, *comment, *editor, struct{}) error { return nil }

type pin struct{ runs }

func (pin) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	return d.OptimisticFunc(func(c *comment) *RowPatch { return NewRowPatch().Set(&c.Pinned, !c.Pinned) })
}

func (pin) Handle(context.Context, *comment, *editor, struct{}) (*Result, error) { return nil, nil }

type pinSelected struct{ runs }

func (pinSelected) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	return d.OptimisticFunc(func(c *comment) *RowPatch { return NewRowPatch().Set(&c.Pinned, true) })
}

func (pinSelected) Handle(context.Context, *comment, *editor, struct{}) error { return nil }

type flagWithNote struct{ runs }

type flagNote struct {
	Note string `json:"note"`
}

func (flagWithNote) Definition(d *Definition[comment, flagNote]) *Definition[comment, flagNote] {
	return d.Schema(func(in *flagNote) []form.Component { return []form.Component{form.NewTextInput(&in.Note)} }).
		Optimistic(func(c *comment) *RowPatch { return NewRowPatch().Set(&c.Status, "flagged") })
}

func (flagWithNote) Handle(context.Context, *comment, *editor, flagNote) error { return nil }

type archiveAtomically struct{ runs }

func (archiveAtomically) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	return d.Atomic()
}

func (archiveAtomically) Handle(context.Context, *comment, *editor, struct{}) (*Result, error) {
	return nil, nil
}

func TestARowShowsAnOptimisticRunsOutcome(t *testing.T) {
	target := bind.ActionTarget{Model: reflect.TypeFor[comment]()}
	bulk, err := NewBulkAction[comment, editor, struct{}](approveSelected{}).BindAction(target)
	if err != nil {
		t.Fatal(err)
	}
	if got := string(bulk.Action.Schema.Optimistic["status"]); got != `"approved"` {
		t.Errorf("the selected rows show the status %s", got)
	}
	record, err := NewRecordAction[comment, editor, struct{}](pin{}).BindAction(target)
	if err != nil {
		t.Fatal(err)
	}
	if record.Action.Schema.RequiresVersion == nil || record.Action.Optimistic == nil {
		t.Fatal("a patch read from the row carries no version or no patch")
	}
	values, err := record.Action.Optimistic(t.Context(), &comment{Pinned: true})
	if err != nil || string(values["pinned"]) != "false" {
		t.Errorf("a pinned comment's row shows %v, %v", values, err)
	}
}

type syncCatalog struct{ pending }

func (syncCatalog) Definition(d *Definition[struct{}, struct{}]) *Definition[struct{}, struct{}] {
	return d.Optimistic(func(*struct{}) *RowPatch { return NewRowPatch() })
}

func TestAnOptimisticRunNeedsOneRowAndNoInput(t *testing.T) {
	target := bind.ActionTarget{Model: reflect.TypeFor[comment]()}
	for want, bind := range map[string]func() error{
		"the sync-catalog action runs on no record, so it has no row to show its outcome in at once": func() error {
			_, err := NewResourceAction[editor, struct{}](syncCatalog{}).BindAction(bind.ActionTarget{User: reflect.TypeFor[editor]()})
			return err
		},
		"has fields, whose errors keep its modal open": func() error {
			_, err := NewBulkAction[comment, editor, flagNote](flagWithNote{}).BindAction(target)
			return err
		},
		"which have no one row to read a patch from": func() error {
			_, err := NewBulkAction[comment, editor, struct{}](pinSelected{}).BindAction(target)
			return err
		},
		"only a bulk action runs atomically": func() error {
			_, err := NewRecordAction[comment, editor, struct{}](archiveAtomically{}).BindAction(target)
			return err
		},
	} {
		if err := bind(); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the action binds with %v, not a problem that says %q", err, want)
		}
	}
}
