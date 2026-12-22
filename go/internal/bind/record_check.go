package bind

import (
	"context"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/rows"
)

// RecordCheck is a host's check on the records of a model that its action
// learns as it binds. Its zero value checks nothing.
type RecordCheck struct {
	model reflect.Type
	holds func(record any) bool
}

// NewRecordCheck returns the check that holds makes on the records of M.
func NewRecordCheck[M any](holds func(record *M) bool) RecordCheck {
	if holds == nil {
		return RecordCheck{}
	}

	return RecordCheck{reflect.TypeFor[M](), func(record any) bool { return holds(rows.As[M](record)) }}
}

// ShowOn shows action on the records of target for which the check holds.
func (c RecordCheck) ShowOn(action *Action, target ActionTarget) error {
	if c.holds == nil {
		return nil
	}
	if target.Model != nil && target.Model != c.model {
		return fmt.Errorf("its VisibleFunc reads a %s: the records are %s, so give it a func(*%s) bool", c.model.Name(), target.Model.Name(), target.Model.Name())
	}
	action.Visible = func(_ context.Context, record any) bool { return c.holds(record) }

	return nil
}
