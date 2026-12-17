package halogen

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
)

// A relatedValue is a field's value that rows outside the record's own hold, which a save takes from its input and
// writes beside the record's row: the links of a belongs-to-many field, and the items of a has-many repeater or the
// record of a has-one's layout. The field is the form's, so its rules, its visibility and its access decide what
// reaches the value, as they do a column's.
type relatedValue interface {
	// load reads the value of each of records into the record.
	load(ctx context.Context, r *resource, records []any) error
	// write writes what the request sent beside the record, and returns the field's change, nil when the value
	// stayed as it was.
	write(ctx context.Context, r *resource, w relatedWrite) (*FieldChange, error)
}

// A relatedWrite is a save's write of a related value beside record, which the save created when before is nil.
type relatedWrite struct {
	record, before any
	// sent is what the request sent for the field.
	sent    any
	written written
}

// relatedValueOf returns the related value of input, nil for a field of a column, an extra input, or a layout over a
// belongs-to relationship, whose record the save writes before its own.
func relatedValueOf(input bind.Input) relatedValue {
	switch {
	case input.Link != nil:
		return linkValue{input}
	case input.Children != nil && !input.Children.Precedes():
		return itemsValue{input}
	}

	return nil
}

// The keys of the records that a belongs-to-many field links, in their order.
type linkValue struct{ input bind.Input }

func (v linkValue) load(ctx context.Context, r *resource, records []any) error {
	return r.model.Load(ctx, records, v.input.Link.Relation)
}

func (v linkValue) write(ctx context.Context, r *resource, w relatedWrite) (*FieldChange, error) {
	link, column := v.input.Link, v.input.Field.Column
	sent, ok := w.sent.([]string)
	if !ok {
		return nil, fmt.Errorf("halogen: the %s field sent %T, not its records' keys", column, w.sent)
	}
	keys, err := link.Keys(sent)
	if err != nil {
		return nil, err
	}
	synced, err := r.model.Sync(ctx, w.record, link.Relation, keys)
	if err != nil || !synced && w.before != nil {
		return nil, err
	}
	if err := v.load(ctx, r, []any{w.record}); err != nil {
		return nil, err
	}
	current, err := r.editAttributes(w.record)
	if err != nil {
		return nil, err
	}
	change := &FieldChange{Field: column, Old: jsontext.Value("null"), New: current[column]}
	if w.before != nil {
		old, err := r.editAttributes(w.before)
		if err != nil {
			return nil, err
		}
		change.Old = old[column]
	}

	return change, nil
}

// The items of a has-many repeater, or the record of a has-one's layout.
type itemsValue struct{ input bind.Input }

func (v itemsValue) load(ctx context.Context, _ *resource, records []any) error {
	for _, record := range records {
		if err := loadChildren(ctx, []bind.Input{v.input}, record, false); err != nil {
			return err
		}
	}

	return nil
}

func (v itemsValue) write(ctx context.Context, _ *resource, w relatedWrite) (*FieldChange, error) {
	children, old := v.input.Children, jsontext.Value("null")
	items, ok := w.sent.([]any)
	if !ok {
		return nil, fmt.Errorf("halogen: the %s field sent %T, not its items", v.input.Field.Column, w.sent)
	}
	held := reflect.ValueOf(w.record).Elem().FieldByIndex(children.Relation.Index)
	if w.before == nil {
		held.SetZero()
	} else {
		if held.IsNil() {
			if err := loadChildren(ctx, []bind.Input{v.input}, w.record, false); err != nil {
				return nil, err
			}
		}
		var err error
		if old, err = storedItems(children, w.record); err != nil {
			return nil, err
		}
	}
	var wrote bool
	var err error
	if children.One() {
		_, wrote, err = writeRelated(ctx, childList{input: v.input, items: items}, w.record, w.written)
	} else {
		wrote, err = writeItems(ctx, children.Relation.Name, children, w.record, items, w.written.scratch.Elem().FieldByIndex(children.Relation.Index))
	}
	if err != nil || !wrote {
		return nil, err
	}
	if err := loadChildren(ctx, []bind.Input{v.input}, w.record, false); err != nil {
		return nil, err
	}
	current, err := storedItems(children, w.record)
	if err != nil {
		return nil, err
	}

	return &FieldChange{Field: v.input.Field.Column, Old: old, New: current}, nil
}
