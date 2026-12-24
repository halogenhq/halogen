package halogen

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/event"

	"halogenhq.dev/halogen/schema"
)

// errPreviewed rolls back what a preview wrote.
var errPreviewed = errors.New("halogen: a preview rolls back what it wrote")

// previewCreate returns the changes that a create of w would make, as the form's rules and MutateBeforeCreate shape
// them. Nothing stays written and no file is stored, and neither BeforeCreate, AfterCreate nor a replaced create runs,
// so one of them may still refuse the create, or a MutateBeforeCreate that isn't repeatable give another value.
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
	changes, err := r.changes(nil, record, written)
	if err != nil || len(written.related) == 0 {
		return changes, err
	}
	// The default create may fail where the host's own succeeds.
	if r.lifecycle.createRecord != nil {
		for _, sent := range written.related {
			column := sent.input.Field.Column
			changes = append(changes, FieldChange{Field: column, Old: jsontext.Value("null"), New: w.values[column]})
		}

		return recordedChanges(r.resolved.inputs, changes), nil
	}
	related, err := r.previewRelated(ctx, record, nil, written, w.session)

	return append(changes, related...), err
}

// previewUpdate returns the changes that a save of w would make to record, as the form's rules and MutateBeforeSave
// shape them, without saving it, as previewCreate does.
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
	changes, err := r.changes(record, after, written)
	if err != nil || len(written.related) == 0 {
		return changes, err
	}
	related, err := r.previewRelated(ctx, after, record, written, w.session)

	return append(changes, related...), err
}

// previewRelated returns the changes of the related values that written holds beside record, which a create inserts when
// before is nil. The writes tell no listener of a model's events, and roll back.
func (r *resource) previewRelated(ctx context.Context, record, before any, written written, session string) ([]FieldChange, error) {
	var changes []FieldChange
	err := db.Transaction(event.Muted(ctx), func(ctx context.Context) error {
		if before == nil {
			if err := r.fillOwners(ctx, record); err != nil {
				return err
			}
		}
		keys, err := r.writePreceding(ctx, record, written)
		if err != nil {
			return err
		}
		r.takeKeys(record, keys)
		if before == nil {
			if err := r.translate(ctx, record, nil, &written); err != nil {
				return err
			}
			if err := r.model.Create(ctx, record); err != nil {
				return err
			}
			if err := r.attachTenant(ctx, record); err != nil {
				return err
			}
		}
		if changes, _, err = r.writeRelated(ctx, record, written, before, session); err != nil {
			return err
		}

		return errPreviewed
	})
	if err != errPreviewed { //nolint:errorlint // a rollback that failed is joined to it
		return nil, err
	}

	return changes, nil
}
