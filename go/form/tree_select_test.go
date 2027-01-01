package form_test

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

func TestATreeSelectNarrowsTheRecordsItOffersAndAWriteChooses(t *testing.T) {
	probe, s := bind.NewProbe[section]()
	bound, err := form.New(form.NewTreeSelect(&s.ParentID, &s.Parent, &s.Parent.Name, &s.Parent.ParentID).
		QueryFunc(func(_ context.Context, query *model.Builder[section], _ *member) (*model.Builder[section], error) {
			return query.WhereNull("parent_id"), nil
		}),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	if input := bound.Inputs[0]; input.NarrowsFor != reflect.TypeFor[member]() || input.Holds == nil {
		t.Errorf("the tree narrows for %v, and a write checks its choice %v", input.NarrowsFor, input.Holds != nil)
	}

	probe, s = bind.NewProbe[section]()
	_, err = form.New(form.NewTreeSelect(&s.ParentID, &s.Parent, &s.Parent.Name, &s.Parent.ParentID).
		Scope(func(query *model.Builder[story]) *model.Builder[story] { return query }),
	).BindForm(probe)
	if err == nil || !strings.Contains(err.Error(), "narrows a query of form_test.story") {
		t.Errorf("a query of another model binds with %v", err)
	}
}

func TestATreeSelectRefusesANilQueryFunc(t *testing.T) {
	probe, s := bind.NewProbe[section]()
	_, err := form.New(form.NewTreeSelect(&s.ParentID, &s.Parent, &s.Parent.Name, &s.Parent.ParentID).QueryFunc[section, member](nil)).BindForm(probe)
	if want := "the parent_id tree select's QueryFunc has a nil function"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a nil QueryFunc binds with %v", err)
	}
}

func TestATreeSelectLoadsOneRecordAtLeast(t *testing.T) {
	probe, s := bind.NewProbe[section]()
	_, err := form.New(form.NewTreeSelect(&s.ParentID, &s.Parent, &s.Parent.Name, &s.Parent.ParentID).OptionsLimit(0)).BindForm(probe)
	if want := "a tree select loads 0 records: it loads one at least"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a tree without records binds with %v", err)
	}
}
