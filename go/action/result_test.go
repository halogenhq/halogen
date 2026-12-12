package action

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
)

// statement downloads a note's statement.
type statement struct{}

func (statement) Definition(d *Definition[note, struct{}]) *Definition[note, struct{}] {
	return d.Downloads()
}

func (statement) Authorize(context.Context, *editor, *note) error { return nil }

func (statement) Handle(context.Context, *note, *editor, struct{}) error { return nil }

type statementOfAll struct{}

func (statementOfAll) Definition(d *Definition[struct{}, struct{}]) *Definition[struct{}, struct{}] {
	return d.Downloads()
}

func (statementOfAll) Authorize(context.Context, *editor) error { return nil }

func (statementOfAll) Handle(context.Context, *editor, struct{}) (*Result, error) { return None(), nil }

func TestOnlyARecordActionDownloads(t *testing.T) {
	target := bind.ActionTarget{Model: reflect.TypeFor[note](), User: reflect.TypeFor[editor]()}
	if _, err := NewBulkAction(statement{}).BindAction(target); err == nil || !strings.Contains(err.Error(), "the bulk action statement runs on the selected records: only a record action downloads") {
		t.Errorf("a bulk download binds with %v", err)
	}
	if _, err := NewResourceAction(statementOfAll{}).BindAction(target); err == nil || !strings.Contains(err.Error(), "the statement-of-all action runs on no record: only a record action downloads") {
		t.Errorf("a record-less download binds with %v", err)
	}
	probe, _ := bind.NewProbe[note]()
	downloading := clean{func(d *Definition[note, struct{}]) *Definition[note, struct{}] { return d.Downloads() }}
	if _, err := NewFormAction(downloading).BindFormAction(probe); err == nil || !strings.Contains(err.Error(), "downloads no file") {
		t.Errorf("a form action's download binds with %v", err)
	}
}

func TestAPartialResultKeepsItsStepsInOrder(t *testing.T) {
	bound := Partial([]*Step{NewStep("Emailed the readers")}, []*Step{NewStep("Posted to the partner feed").Reason("The feed is down")}).bound()
	want := &bind.Partial{
		Completed:  []bind.Step{{Label: "Emailed the readers"}},
		Incomplete: []bind.Step{{Label: "Posted to the partner feed", Reason: "The feed is down"}},
	}
	if !reflect.DeepEqual(bound.Partial, want) || bound.Notification != nil {
		t.Errorf("the result is %+v", bound)
	}
}
