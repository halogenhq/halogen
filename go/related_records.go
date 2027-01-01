package halogen

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

func editsRelated(input bind.Input) bool {
	return input.Children != nil && input.Children.One()
}

// onRecord narrows access, the user's to the form's fields, by what they may do with the rows that the form's related
// values keep for record, or that a create makes without it.
func (r *resource) onRecord(ctx context.Context, access bind.Access, record any) (bind.Access, error) {
	for _, input := range r.resolved.inputs {
		value := relatedValueOf(input)
		if value == nil {
			continue
		}
		var err error
		if access, err = value.access(ctx, r, access, record); err != nil {
			return bind.Access{}, err
		}
	}

	return access, nil
}

// layoutAccess narrows access by what the user may do with the related record that input, a layout, edits: of record,
// or of one that a create makes without it. A layout whose save the related resource's policy would refuse is
// read-only, or hidden from a user who may not view its record or has none to view. One whose record is in the trash is
// hidden too. It fails with the policy's denial of a related record that a new one can't do without.
func (r *resource) layoutAccess(ctx context.Context, input bind.Input, access bind.Access, record any) (bind.Access, error) {
	column := input.Field.Column
	if access.IsHidden(column) {
		return access, nil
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
		if record != nil {
			inTrash, err := related.hasChildInTrash(ctx, input.Children, record)
			if err != nil {
				return bind.Access{}, err
			}
			if inTrash {
				return access.Without(column), nil
			}
		}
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
		return access, nil
	}
	updates, err := isAllowed(related.authorize(ctx, schema.RecordAbilityUpdate, held[0]))
	if err != nil || updates {
		return access, err
	}
	views, err := isAllowed(related.authorize(ctx, schema.RecordAbilityView, held[0]))
	if err != nil {
		return bind.Access{}, err
	}
	if views {
		return access.LockAll([]bind.Input{input}), nil
	}

	return access.Without(column), nil
}

// needs reports whether a record can't be created without the one of children, whose key its foreign key holds.
func (r *resource) needs(children *bind.Children) bool {
	return children.Precedes() && r.lifecycle.createRecord == nil &&
		slices.Contains(requiredColumns(r.model.Type(), r.resolved.keyColumn), children.Local.Column)
}

// recordForm is the form that the page of record shows, or the create page without it, or nil where it is the one that
// the resource's other pages show.
func (r *resource) recordForm(ctx context.Context, record any) (*formAnswer, error) {
	if !slices.ContainsFunc(r.resolved.inputs, editsRelated) {
		return nil, nil
	}
	answer, err := r.schemaAnswer(ctx)
	if err != nil {
		return nil, err
	}
	form := answer.Form
	if form.Access, err = r.accessOn(ctx, pageReader, record); err != nil {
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

	return form.form(r.resolved.declared.Form)
}

// withUnique checks the unique fields of the form's layouts against the related model's table, without the record that
// record has.
func (r *resource) withUnique(ctx context.Context, record any) context.Context {
	return validate.WithUnique(ctx, func(ctx context.Context, field bind.Input) (validation.Rule, error) {
		at := slices.IndexFunc(r.resolved.inputs, func(input bind.Input) bool {
			return editsRelated(input) && input.Field.Column == validate.ItemsPath(ctx)
		})
		if at < 0 {
			return nil, fmt.Errorf("halogen: no related record of the %s resource's form holds the unique %s field", r.labels.Slug, field.Field.Column)
		}
		children := r.resolved.inputs[at].Children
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
	})
}

// layoutOvertaken reports whether list, a layout's values, names another related record than the one that record has,
// since the user entered them over that one.
func layoutOvertaken(ctx context.Context, list *childList, record any) (bool, error) {
	key := list.items[0].(bind.Item).Key
	if key == "" {
		return false, nil
	}
	children := list.input.Children
	related, err := childResource(ctx, children)
	if err != nil {
		return false, err
	}
	held := related.heldChildren(children, record)

	return len(held) == 0 || key != keyText(reflect.ValueOf(held[0]).Elem().FieldByIndex(children.Key.Index)), nil
}

func heldKey(key reflect.Value) any {
	if key.Kind() == reflect.Pointer && !key.IsNil() {
		key = key.Elem()
	}

	return key.Interface()
}

// writeLayout writes the values of a layout to the related record that parent has, or to a new one, which it returns.
func writeLayout(ctx context.Context, list childList, parent any, written written) (any, bool, error) {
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
	for _, input := range r.resolved.inputs {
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
		if children.Precedes() && slices.ContainsFunc(r.resolved.inputs, func(other bind.Input) bool { return other.Field.Column == children.Local.Column }) {
			problems = append(problems, fmt.Errorf("its form edits the %s relationship's record and writes its foreign key %s too, which would relate another record: keep the layout or the field", name, children.Local.Column))
		}
	}

	return problems
}

func (r *resource) conflict(ctx context.Context, record any, version schema.StoredVersion) error {
	theirs, err := r.editAttributes(ctx, record)
	if err != nil {
		return err
	}
	if _, theirs, err = r.fill(ctx, record, theirs); err != nil {
		return err
	}
	if err := r.addJoinRow(ctx, theirs, record); err != nil {
		return err
	}
	if err := r.hideItemPasswords(ctx, joinedInputs(r.resolved.inputs), theirs, record); err != nil {
		return err
	}
	access, err := r.accessOn(ctx, pageReader, record)
	if err != nil {
		return err
	}
	access.Hide(theirs)
	tag, err := r.tagged(record, version)
	if err != nil {
		return err
	}

	return &conflictError{schema.Conflict{Theirs: theirs, Version: tag}, version}
}

// A form that a relation manager's modal shows follows no record's policy.
func (r *resource) managedRelatedProblem() error {
	var problems []error
	for _, input := range r.resolved.inputs {
		if editsRelated(input) {
			problems = append(problems, fmt.Errorf("its form edits the %s relationship's record, but a relation manager's one modal can't follow each record's policy: edit it on the create and edit pages of the manager's own resource, or in the record's", input.Children.Relation.Name))
		}
	}

	return errors.Join(problems...)
}
