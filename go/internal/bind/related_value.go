package bind

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/internal/rows"
)

// RelatedValue is a field's value that rows outside the record's own hold,
// which a save takes from its input and writes beside the record's row, such
// as the keys of a Link. The field is the form's, so its rules, its
// visibility and its access decide what reaches the value, as they do a
// column's.
type RelatedValue interface {
	// Load reads the value of each of records, of model, into the record, as
	// the edit page shows it.
	Load(ctx context.Context, model rows.Model, records []any) error
	// Write writes value, what the request sent, beside record, which the
	// save created or updated, inside the save's transaction, and reports
	// whether the value changed.
	Write(ctx context.Context, model rows.Model, record, value any, created bool) (bool, error)
}

// RelatedValue returns the field's related value, nil for a field of a column
// or an extra input.
func (i Input) RelatedValue() RelatedValue {
	if i.Link != nil {
		return i.Link
	}

	return nil
}

// Load reads the records that each of records links.
func (l *Link) Load(ctx context.Context, model rows.Model, records []any) error {
	return model.Load(ctx, records, l.Relation)
}

// Write links record to exactly the records whose keys value holds. A
// create's links always change.
func (l *Link) Write(ctx context.Context, model rows.Model, record, value any, created bool) (bool, error) {
	sent, ok := value.([]string)
	if !ok {
		return false, fmt.Errorf("halogen: the %s relationship's field sent %T, not its records' keys", l.Relation, value)
	}
	keys, err := l.Keys(sent)
	if err != nil {
		return false, err
	}
	synced, err := model.Sync(ctx, record, l.Relation, keys)

	return created || synced, err
}
