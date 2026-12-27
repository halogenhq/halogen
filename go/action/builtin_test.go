package action

import (
	"slices"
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

func TestReplicateNamesARelationshipByItsField(t *testing.T) {
	type thread struct {
		ID       int64     `json:"id"`
		Comments []comment `json:"comments,omitzero" model:"has_many"`
		Readers  []editor  `json:"readers,omitzero" model:"belongs_to_many"`
	}
	probe, _ := bind.NewProbe[thread]()
	target := bind.ActionTarget{Probe: probe, Model: probe.Type()}
	bound, err := NewReplicateAction().
		CopiedItems(func(t *thread) []any { return []any{&t.Comments} }).
		ExcludedAttributes(func(t *thread) []any { return []any{&t.Readers} }).
		BindAction(target)
	if err != nil {
		t.Fatal(err)
	}
	if copied, excluded := bound.Action.CopiedItems, bound.Action.Excluded; !slices.Equal(copied, []string{"comments"}) || !slices.Equal(excluded, []string{"readers"}) {
		t.Errorf("the copy takes the items of %v and leaves out %v", copied, excluded)
	}

	for want, action := range map[string]*ReplicateAction{
		"its CopiedItems: ":                     NewReplicateAction().CopiedItems(func(t *thread) []any { return []any{&t.ID} }),
		"its CopiedItems takes the fields of a": NewReplicateAction().CopiedItems(func(*note) []any { return nil }),
	} {
		if _, err := action.BindAction(target); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("want %q, got %v", want, err)
		}
	}
}

func TestAnActionSaysWhetherItDestroys(t *testing.T) {
	for _, builtin := range []bind.Builtin{bind.BuiltinDelete, bind.BuiltinForceDelete, bind.BuiltinDetach, bind.BuiltinDissociate} {
		for _, kind := range []bind.ActionKind{bind.ActionRecord, bind.ActionBulk} {
			if !bind.NewBuiltinAction(builtin, kind).Destructive {
				t.Errorf("the built-in %s destroys nothing", builtin)
			}
		}
	}
	if key := bind.NewBuiltinAction(bind.BuiltinReplicate, bind.ActionRecord).LabelKey; key != "actions.replicate" {
		t.Errorf("Replicate's label is the catalog's %q", key)
	}
	if bind.NewBuiltinAction(bind.BuiltinReplicate, bind.ActionRecord).Destructive {
		t.Error("the built-in replicate destroys what it copies")
	}

	archive, err := newDefinition[note, struct{}]().Destructive().bind("archive")
	if err != nil {
		t.Fatal(err)
	}
	if !archive.Destructive || archive.Schema.RequiresConfirmation {
		t.Errorf("Destructive binds as %t, and asks in the panel: %t", archive.Destructive, archive.Schema.RequiresConfirmation)
	}
	publish, err := newDefinition[note, struct{}]().RequiresConfirmation().bind("publish")
	if err != nil {
		t.Fatal(err)
	}
	if publish.Destructive {
		t.Error("an action that only asks first destroys something")
	}
}

func TestABuiltinShowsOnTheRecordsThatItsVisibleFuncHoldsFor(t *testing.T) {
	probe, _ := bind.NewProbe[comment]()
	target := bind.ActionTarget{Probe: probe, Model: probe.Type()}
	pinned := func(c *comment) bool { return c.Pinned }
	for name, item := range map[string]Item{
		"edit":              NewEditAction().VisibleFunc(pinned),
		"view":              NewViewAction().VisibleFunc(pinned),
		"delete":            NewDeleteAction().VisibleFunc(pinned),
		"bulk delete":       NewDeleteBulkAction().VisibleFunc(pinned),
		"restore":           NewRestoreAction().VisibleFunc(pinned),
		"bulk restore":      NewRestoreBulkAction().VisibleFunc(pinned),
		"force-delete":      NewForceDeleteAction().VisibleFunc(pinned),
		"bulk force-delete": NewForceDeleteBulkAction().VisibleFunc(pinned),
		"replicate":         NewReplicateAction().VisibleFunc(pinned),
		"detach":            NewDetachAction().VisibleFunc(pinned),
		"bulk detach":       NewDetachBulkAction().VisibleFunc(pinned),
		"dissociate":        NewDissociateAction().VisibleFunc(pinned),
		"bulk dissociate":   NewDissociateBulkAction().VisibleFunc(pinned),
	} {
		bound, err := item.BindAction(target)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		visible := bound.Action.Visible
		if visible == nil || !visible(t.Context(), &comment{Pinned: true}) || visible(t.Context(), &comment{}) {
			t.Errorf("%s doesn't show on the pinned comments alone", name)
		}
	}

	_, err := NewDissociateAction().VisibleFunc(func(*note) bool { return true }).BindAction(target)
	if err == nil || !strings.Contains(err.Error(), "its VisibleFunc reads a note: the records are comment, so give it a func(*comment) bool") {
		t.Errorf("a check on another model binds with %v", err)
	}
}
