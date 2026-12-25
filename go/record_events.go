package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"fmt"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

type actionSnapshot struct {
	id     any
	inputs []bind.Input
	before schema.ResourceRecord
	fields []string
	// What the action's run reports that it changed beyond the fields.
	reported *bind.ActionChanges
	err      error
}

func (r *resource) activityFields() []string {
	if r.activitySource != nil {
		return r.activitySource.activityFields()
	}
	var fields []string
	for _, input := range r.resolved.inputs {
		if input.Link == nil && input.Children == nil && !input.Field.Extra && !input.Password && !input.CurrentPassword && input.Upload == nil && !slices.Contains(fields, input.Field.Column) {
			fields = append(fields, input.Field.Column)
		}
	}
	return fields
}

func snapshotOf(res *resource, record any) actionSnapshot {
	s := actionSnapshot{inputs: cmp.Or(res.activitySource, res).resolved.inputs, reported: &bind.ActionChanges{}}
	s.id, s.err = res.recordKeyOf(record)
	if s.err == nil {
		s.fields = res.activityFields()
		s.before, s.err = wire.Record(record)
	}
	return s
}

func (s actionSnapshot) changes(record any) ([]FieldChange, error) {
	if s.err != nil {
		return nil, s.err
	}
	var after schema.ResourceRecord
	if record != nil {
		var err error
		after, err = wire.Record(record)
		if err != nil {
			return nil, err
		}
	}
	var changes []FieldChange
	for _, name := range s.fields {
		old, ok := s.before[name]
		if !ok {
			old = masked
		}
		next, ok := after[name]
		if record == nil {
			next = []byte("null")
		} else if !ok {
			next = masked
		}
		if record == nil || !sameJSON(old, next) {
			changes = append(changes, FieldChange{Field: name, Old: old, New: next})
		}
	}
	return recordedChanges(s.inputs, changes), nil
}

// reporting returns r, on which the action's run on the record reports what it changes beyond the fields.
func (s actionSnapshot) reporting(r *web.Request) *web.Request {
	return r.WithContext(bind.ReportingChanges(r, s.reported))
}

func (s actionSnapshot) actionChanges() []ActionChange {
	var changes []ActionChange
	for _, reported := range s.reported.List() {
		change := ActionChange{Name: reported.Name, Label: reported.Label, Old: reported.Old, New: reported.New}
		if reported.Secret {
			change.Old, change.New = redactedValue(change.Old), redactedValue(change.New)
		}
		changes = append(changes, change)
	}
	return changes
}

func redactedValue(value jsontext.Value) jsontext.Value {
	if string(value) == "null" {
		return value
	}
	return masked
}

// The undo puts back the fields alone: what the action changed beyond them is its own.
func (s actionSnapshot) dispatch(ctx context.Context, record any, slug, key, name, batch string) error {
	changes, err := s.changes(record)
	if err != nil {
		return err
	}
	if err := keepUndo(ctx, key, changes); err != nil {
		return err
	}
	if s.id != nil {
		key = fmt.Sprint(s.id)
	}
	reported := s.actionChanges()
	if batch != "" {
		return dispatchWrite(ctx, BulkActionRan{Panel: panelOf(ctx), Resource: slug, Key: key, Action: name, Actor: auth.ID(ctx), Changes: changes, ActionChanges: reported, Batch: batch})
	}
	return dispatchWrite(ctx, ActionRan{Panel: panelOf(ctx), Resource: slug, Key: key, Action: name, Actor: auth.ID(ctx), Changes: changes, ActionChanges: reported})
}

func (pg *resourcePages) deleteWithEvent(ctx context.Context, writes *resource, action *bind.Action, record any, name, batch string) error {
	snapshot := snapshotOf(pg.resource, record)
	if err := writes.destroy(ctx, record, action.Delete); err != nil {
		return err
	}
	return snapshot.dispatch(ctx, nil, pg.resource.Labels().Slug, "", name, batch)
}

func (r *resource) deletedEvent(ctx context.Context, record any) (RecordDeleted, error) {
	snapshot := snapshotOf(r, record)
	changes, err := snapshot.changes(nil)

	return RecordDeleted{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: snapshot.id, Actor: auth.ID(ctx), Changes: changes}, err
}
