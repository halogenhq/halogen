package action

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

func TestReplicateLeavesItsExcludedColumnsOutOfTheCopy(t *testing.T) {
	probe, _ := bind.NewProbe[comment]()
	target := bind.ActionTarget{Probe: probe, Model: probe.Type()}
	bound, err := NewReplicateAction().Label("Duplicate").
		ExcludedAttributes(func(c *comment) []any { return []any{&c.Pinned} }).
		MutateRecordDataFunc(func(data *form.FormData[comment], c *comment) { data.Set(&data.Record().Status, "draft") }).
		BindAction(target)
	if err != nil {
		t.Fatal(err)
	}
	action := bound.Action
	if action.Builtin != bind.BuiltinReplicate || action.Schema.Name != "replicate" || !action.Schema.RequiresConfirmation || action.Schema.Label != "Duplicate" {
		t.Errorf("the action binds as %+v", action.Schema)
	}
	if len(action.Excluded) != 1 || action.Excluded[0] != "pinned" || action.Mutate == nil {
		t.Errorf("the copy leaves out %v and mutates: %v", action.Excluded, action.Mutate != nil)
	}

	_, err = NewReplicateAction().MutateRecordDataFunc(func(*form.FormData[note], *note) {}).BindAction(target)
	if err == nil || !strings.Contains(err.Error(), "its MutateRecordDataFunc is of type") {
		t.Errorf("a mutation of another model binds with %v", err)
	}
}
