package action

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
)

type atomicCollection struct{ runs }

func (atomicCollection) Definition(d *Definition[comment, struct{}]) *Definition[comment, struct{}] {
	return d.Atomic()
}

func (atomicCollection) Handle(context.Context, []*comment, *editor, struct{}) (*Result, error) {
	return nil, nil
}

func TestACollectionRunsOnceAndCannotRunAtomicallyPerRecord(t *testing.T) {
	_, err := NewBulkCollectionAction(atomicCollection{}).BindAction(bind.ActionTarget{Model: reflect.TypeFor[comment]()})
	if err == nil || !strings.Contains(err.Error(), "Atomic") {
		t.Errorf("the collection accepted Atomic: %v", err)
	}
}

func TestAnAtomicActionKeepsItsTransaction(t *testing.T) {
	if _, err := newDefinition[comment, struct{}]().Atomic().WithoutDatabaseTransactions().bind("approve"); err == nil || !strings.Contains(err.Error(), "remove its WithoutDatabaseTransactions") {
		t.Errorf("the atomic action left its transaction: %v", err)
	}
}

func TestARecordActionReceivesItsModelsRouteKeys(t *testing.T) {
	type selection struct {
		Keys []string `json:"keys"`
	}
	d := newDefinition[comment, selection]().AccessSelectedRecords(func(in *selection) *[]string { return &in.Keys })
	if _, err := d.bind("copy"); err == nil || !strings.Contains(err.Error(), "slice of int64 route keys") {
		t.Errorf("the selection accepted other keys: %v", err)
	}
}
