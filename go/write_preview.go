package halogen

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/schema"
)

// previewCreate returns the changes that a create of w would make, as the form's rules and MutateBeforeCreate shape
// them. Nothing is written and no file is stored, and neither BeforeCreate, AfterCreate nor a replaced create runs, so
// one of them may still refuse the create, or a MutateBeforeCreate that isn't repeatable give another value.
func (r *resource) previewCreate(ctx context.Context, w write) ([]FieldChange, error) {
	written, err := r.validate(ctx, schema.OperationCreate, nil, w)
	if err != nil {
		return nil, err
	}
	if err := r.fillOnCreate(ctx, &written); err != nil {
		return nil, err
	}
	ctx = written.hooked(ctx)
	if r.lifecycle.mutateBeforeCreate != nil {
		values := r.formValues(&written, schema.OperationCreate)
		if err := r.lifecycle.mutateBeforeCreate(ctx, written.scratch.Interface(), values, nil); err != nil {
			return nil, err
		}
		if values.Err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's MutateBeforeCreate: %w", r.labels.Slug, values.Err)
		}
		written.inputs = values.Written
	}
	record := r.model.New()
	r.apply(record, written)

	return r.changes(nil, record, written)
}

// previewUpdate returns the changes that a save of w would make to record, as the form's rules and MutateBeforeSave
// shape them, without writing it, as previewCreate does.
func (r *resource) previewUpdate(ctx context.Context, record any, w write) ([]FieldChange, error) {
	written, err := r.validate(ctx, schema.OperationEdit, record, w)
	if err != nil {
		return nil, err
	}
	if err := r.checkOvertaken(ctx, record, written); err != nil {
		return nil, err
	}
	ctx = written.hooked(ctx)
	if r.lifecycle.mutateBeforeSave != nil {
		values := r.formValues(&written, schema.OperationEdit)
		if err := r.lifecycle.mutateBeforeSave(ctx, written.scratch.Interface(), values, record); err != nil {
			return nil, err
		}
		if values.Err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's MutateBeforeSave: %w", r.labels.Slug, values.Err)
		}
		written.inputs = values.Written
	}
	after := r.model.Copy(record)
	r.apply(after, written)

	return r.changes(record, after, written)
}
