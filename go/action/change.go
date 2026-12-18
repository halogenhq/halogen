package action

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
)

// Change is what an action's run changed of its record beyond the form's
// fields, such as the roles that it gave a user in another package's table,
// which Changed reports.
type Change struct {
	name          string
	label         i18n.Label
	before, after any
	secret        bool
}

// NewChange returns the change of name, labelled label, words or a catalog's
// label, from before to after, each a value that encodes as JSON, nil for
// none:
//
//	action.NewChange("roles", "Roles", had, has)
func NewChange[L i18n.Words](name string, label L, before, after any) *Change {
	return &Change{name: name, label: i18n.LabelOf(label), before: before, after: after}
}

// Secret masks the change's values that aren't nil, which its event and the
// activity log hold as [redacted].
func (c *Change) Secret() *Change {
	c.secret = true

	return c
}

// Changed reports change, which the action's run on its record made beyond
// the form's fields, to the run's halogen.ActionRan or halogen.BulkActionRan,
// whose ActionChanges hold it, and so to the activity log, which shows it
// after the form's changes. It reads the label in the locale of ctx:
//
//	if err := action.Changed(ctx, action.NewChange("roles", "Roles", had, has)); err != nil {
//		return nil, err
//	}
//
// It fails outside a run on one record, such as in a collection's Handle, an
// action's on no record or a form action's, and for a change without a name
// or a label, or whose values don't encode as JSON.
func Changed(ctx context.Context, change *Change) error {
	label := change.label.Message(ctx)
	if change.name == "" || label == "" {
		return fmt.Errorf("action.Changed reports a change with a name and a label, and %q has %q", change.name, label)
	}
	before, err := json.Marshal(change.before)
	if err != nil {
		return fmt.Errorf("the %s change's value before doesn't encode as JSON: %w", change.name, err)
	}
	after, err := json.Marshal(change.after)
	if err != nil {
		return fmt.Errorf("the %s change's value after doesn't encode as JSON: %w", change.name, err)
	}
	if !bind.ReportChange(ctx, bind.ActionChange{Name: change.name, Label: label, Old: before, New: after, Secret: change.secret}) {
		return errors.New("action.Changed reports what an action changed of the record that it runs on, and nothing runs on one record here")
	}

	return nil
}
