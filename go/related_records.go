package halogen

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

func editsRelated(input bind.Input) bool {
	return input.Children != nil && input.Children.One()
}

// onRecord narrows access, the user's to the form's fields, by what they may do with the related records that its
// layouts edit: of record, or of one that a create makes without it. A layout whose save the related resource's policy
// would refuse is read-only, or hidden from a user who may not view its record or has none to view. It fails with the
// policy's denial of a related record that a new one can't do without.
func (r *resource) onRecord(ctx context.Context, access bind.Access, record any) (bind.Access, error) {
	for _, input := range r.inputs {
		column := input.Field.Column
		if !editsRelated(input) || access.IsHidden(column) {
			continue
		}
		related, err := childResource(ctx, input.Children)
		if err != nil {
			return bind.Access{}, err
		}
		var held []any
		if record != nil {
			held = related.heldChildren(input.Children, record)
		}
		if len(held) == 0 {
			denial := related.authorizeChildCreate(ctx)
			creates, err := isAllowed(denial)
			if err != nil {
				return bind.Access{}, err
			}
			if !creates && record == nil && r.needs(input.Children) {
				return bind.Access{}, denial
			}
			if !creates {
				access = access.Without(column)
			}
			continue
		}
		updates, err := isAllowed(related.authorize(ctx, schema.RecordAbilityUpdate, held[0]))
		if err != nil {
			return bind.Access{}, err
		}
		if updates {
			continue
		}
		views, err := isAllowed(related.authorize(ctx, schema.RecordAbilityView, held[0]))
		if err != nil {
			return bind.Access{}, err
		}
		if views {
			access = access.LockAll([]bind.Input{input})
		} else {
			access = access.Without(column)
		}
	}

	return access, nil
}

// needs reports whether a record can't be created without the one of children, whose key its foreign key holds.
func (r *resource) needs(children *bind.Children) bool {
	return children.Precedes() && r.createRecord == nil &&
		slices.Contains(requiredColumns(r.model.Type(), r.keyColumn), children.Local.Column)
}

// recordForm is the form that the page of record shows, or the create page without it, or nil where it is the one that
// the resource's other pages show.
func (r *resource) recordForm(ctx context.Context, record any) (*formAnswer, error) {
	if !slices.ContainsFunc(r.inputs, editsRelated) {
		return nil, nil
	}
	answer, err := r.schemaAnswer(ctx)
	if err != nil {
		return nil, err
	}
	form := answer.Form
	if form.Access, err = r.onRecord(ctx, form.Access, record); err != nil {
		return nil, err
	}
	if reflect.DeepEqual(form.Access, answer.Form.Access) {
		return nil, nil
	}

	return &form, nil
}

// formOn is declared, the resource's form, as the page of record shows it.
func (r *resource) formOn(ctx context.Context, record any, declared schema.Form) (schema.Form, error) {
	form, err := r.recordForm(ctx, record)
	if err != nil || form == nil {
		return declared, err
	}

	return form.form(r.declared.Form)
}

// withUnique checks the unique fields of the form's layouts against the related model's table, without the record that
// record has.
func (r *resource) withUnique(req *web.Request, record any) *web.Request {
	return req.WithContext(validate.WithUnique(req.Context(), func(ctx context.Context, field bind.Input) (validation.Rule, error) {
		at := slices.IndexFunc(r.inputs, func(input bind.Input) bool {
			return editsRelated(input) && input.Field.Column == validate.ItemsPath(ctx)
		})
		if at < 0 {
			return nil, fmt.Errorf("halogen: no related record of the %s resource's form holds the unique %s field", r.labels.Slug, field.Field.Column)
		}
		children := r.inputs[at].Children
		related, err := childResource(ctx, children)
		if err != nil {
			return nil, err
		}
		var own any
		if record != nil {
			if held := related.heldChildren(children, record); len(held) > 0 {
				own = held[0]
			}
		}

		return related.unique(ctx, field, own), nil
	}))
}

// checkRelated fails with a conflict when a layout's values name another related record than the one that record has,
// since the user entered them over that one. The record's version covers it, but a save may carry none.
func (r *resource) checkRelated(ctx context.Context, record any, written written) error {
	for _, list := range written.children {
		if !list.input.Children.One() {
			continue
		}
		key := list.items[0].(bind.Item).Key
		if key == "" {
			continue
		}
		related, err := childResource(ctx, list.input.Children)
		if err != nil {
			return err
		}
		held := related.heldChildren(list.input.Children, record)
		if len(held) > 0 && key == keyText(reflect.ValueOf(held[0]).Elem().FieldByIndex(list.input.Children.Key.Index)) {
			continue
		}
		version, err := r.formVersion(ctx, record)
		if err != nil {
			return err
		}
		return r.conflict(ctx, record, version)
	}

	return nil
}

// writePreceding writes the records of the belongs-to relationships that the form's layouts edit, before record, and
// returns the foreign keys of those that it creates. What they held stays with the list for the change that
// writeChildren reports.
func (r *resource) writePreceding(ctx context.Context, record any, written written) (db.Values, error) {
	keys := db.Values{}
	for i := range written.children {
		list := &written.children[i]
		children := list.input.Children
		if !children.Precedes() {
			continue
		}
		var err error
		if list.old, err = storedItems(children, record); err != nil {
			return nil, err
		}
		var related any
		if related, list.wrote, err = writeRelated(ctx, *list, record, written); err != nil {
			return nil, err
		}
		key := reflect.New(children.Local.Type).Elem()
		if err := setField(key, heldKey(reflect.ValueOf(related).Elem().FieldByIndex(children.Foreign.Index))); err != nil {
			return nil, fmt.Errorf("halogen: the %s relationship's foreign key: %w", children.Relation.Name, err)
		}
		keys[children.Local.Column] = key.Interface()
	}

	return keys, nil
}

func heldKey(key reflect.Value) any {
	if key.Kind() == reflect.Pointer && !key.IsNil() {
		key = key.Elem()
	}

	return key.Interface()
}

// writeRelated writes the values of a layout to the related record that parent has, or to a new one, which it returns.
func writeRelated(ctx context.Context, list childList, parent any, written written) (any, bool, error) {
	children := list.input.Children
	related, err := childResource(ctx, children)
	if err != nil {
		return nil, false, err
	}
	values := written.scratch.Elem().FieldByIndex(children.Relation.Index)
	if values.IsNil() {
		return nil, false, fmt.Errorf("halogen: a hook removed the record that the %s relationship's layout writes", children.Relation.Name)
	}
	changes, err := childValues(children, children.Relation.Name, list.items[0].(bind.Item), values.Elem(), 0)
	if err != nil {
		return nil, false, err
	}
	if held := related.heldChildren(children, parent); len(held) > 0 {
		wrote, err := related.updateChild(ctx, children, held[0], changes)
		return held[0], wrote, err
	}
	if err := related.authorizeChildCreate(ctx); err != nil {
		return nil, false, err
	}
	record, err := related.createChild(ctx, children, parent, changes)

	return record, true, err
}

// relatedProblems are what keeps the form's layouts from editing their related records.
func (r *resource) relatedProblems() []error {
	var problems []error
	seen := map[string]bool{}
	for _, input := range r.inputs {
		if !editsRelated(input) {
			continue
		}
		name, children := input.Children.Relation.Name, input.Children
		if r.isSimple() {
			problems = append(problems, fmt.Errorf("its form edits the %s relationship's record, but the one modal of a simple resource can't follow each record's policy: give the resource its own create and edit pages, or edit the record in its own resource", name))
		}
		if seen[name] {
			problems = append(problems, fmt.Errorf("its form edits the %s relationship's record in two layouts: put its fields in one", name))
		}
		seen[name] = true
		if children.Precedes() && slices.ContainsFunc(r.inputs, func(other bind.Input) bool { return other.Field.Column == children.Local.Column }) {
			problems = append(problems, fmt.Errorf("its form edits the %s relationship's record and writes its foreign key %s too, which would relate another record: keep the layout or the field", name, children.Local.Column))
		}
	}

	return problems
}

func (r *resource) conflict(ctx context.Context, record any, version schema.RecordVersion) error {
	theirs, err := r.editAttributes(record)
	if err != nil {
		return err
	}
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return err
	}
	if access, err = r.onRecord(ctx, access, record); err != nil {
		return err
	}
	access.Hide(theirs)

	return &ConflictError{Conflict: schema.Conflict{Theirs: theirs, Version: version}}
}

// A form that a relation manager's modal shows follows no record's policy.
func (r *resource) managedRelatedProblem() error {
	var problems []error
	for _, input := range r.inputs {
		if editsRelated(input) {
			problems = append(problems, fmt.Errorf("its form edits the %s relationship's record, but a relation manager's one modal can't follow each record's policy: edit it on the create and edit pages of the manager's own resource, or in the record's", input.Children.Relation.Name))
		}
	}

	return errors.Join(problems...)
}
