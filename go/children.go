package halogen

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

func hasChildren(inputs []bind.Input) bool {
	return slices.ContainsFunc(inputs, func(input bind.Input) bool { return input.Children != nil })
}

func writesChildren[V any](inputs []bind.Input, values map[string]V) bool {
	return slices.ContainsFunc(inputs, func(input bind.Input) bool {
		_, writes := values[input.Field.Column]
		return writes && input.Children != nil
	})
}

func childResource(ctx context.Context, children *bind.Children) (*resource, error) {
	if panel, ok := ctx.Value(panelKey{}).(*panel); ok {
		if related, ok := panel.resourceOf(children.Relation.Related); ok {
			return related, nil
		}
	}

	return nil, fmt.Errorf("halogen: the %s relationship's records have no resource in the panel, whose policy decides their writes", children.Relation.Name)
}

// loadChildren reads the related records that the repeaters and the layouts of inputs write into record's fields of the
// relationships.
func loadChildren(ctx context.Context, inputs []bind.Input, record any, lock bool) error {
	for _, input := range inputs {
		children := input.Children
		if children == nil {
			continue
		}
		related, err := childResource(ctx, children)
		if err != nil {
			return err
		}
		query := inOrder(children, related.childrenOf(children, record))
		// One record too many is the 413 of a list that holds too many items.
		if most := input.Items.MaxItemsForProcessing; most > 0 {
			query = query.Limit(most + 1)
		} else if children.One() {
			query = query.Limit(1)
		}
		if lock {
			query = query.LockForUpdate()
		}
		found, err := query.Get(ctx)
		if err != nil {
			return err
		}
		for _, child := range found {
			if err := loadChildren(ctx, children.Inputs, child, lock); err != nil {
				return err
			}
		}
		holdChildren(children, record, found)
	}

	return nil
}

// loadListedChildren is loadChildren for a list's records, in one query for each field. It caps no record's items, as
// the load of a relationship doesn't.
func loadListedChildren(ctx context.Context, inputs []bind.Input, records []any) error {
	for _, input := range inputs {
		children := input.Children
		if children == nil || len(records) == 0 {
			continue
		}
		related, err := childResource(ctx, children)
		if err != nil {
			return err
		}
		// A key that nothing holds is nil, which no child's foreign key equals.
		keyOf := func(record any, field bind.Field) any {
			if key := reflect.Indirect(reflect.ValueOf(record).Elem().FieldByIndex(field.Index)); key.IsValid() {
				return key.Interface()
			}

			return nil
		}
		keys := make([]any, 0, len(records))
		for _, record := range records {
			if key := keyOf(record, children.Local); key != nil {
				keys = append(keys, key)
			}
		}
		found, err := inOrder(children, related.childRows(children).WhereIn(children.Foreign.Column, keys)).Get(ctx)
		if err != nil {
			return err
		}
		if err := loadListedChildren(ctx, children.Inputs, found); err != nil {
			return err
		}
		held := map[string][]any{}
		for _, child := range found {
			key := fmt.Sprint(keyOf(child, children.Foreign))
			held[key] = append(held[key], child)
		}
		for _, record := range records {
			holdChildren(children, record, held[fmt.Sprint(keyOf(record, children.Local))])
		}
	}

	return nil
}

func inOrder(children *bind.Children, query rows.Rows) rows.Rows {
	if children.Position != nil {
		query = query.OrderByDirection(children.Position.Column, db.Asc)
	}

	return query.OrderByDirection(children.Key.Column, db.Asc)
}

func (r *resource) childRows(children *bind.Children) rows.Rows {
	return r.untrashed(r.model.Scoped(r.model.Query(), children.Relation.Scope))
}

func (r *resource) childrenOf(children *bind.Children, record any) rows.Rows {
	query := r.childRows(children)
	key := reflect.ValueOf(record).Elem().FieldByIndex(children.Local.Index)
	if key.Kind() == reflect.Pointer && key.IsNil() {
		return query.WhereRaw("1 = 0")
	}

	return query.Where(children.Foreign.Column, "=", key.Interface())
}

func holdChildren(children *bind.Children, record any, held []any) {
	field := reflect.ValueOf(record).Elem().FieldByIndex(children.Relation.Index)
	if children.One() {
		field.SetZero()
		if len(held) > 0 {
			field.Set(reflect.ValueOf(held[0]))
		}
		return
	}
	records := reflect.MakeSlice(field.Type(), len(held), len(held))
	for i, child := range held {
		records.Index(i).Set(reflect.ValueOf(child).Elem())
	}
	field.Set(records)
}

// heldChildren returns copies of the related records that record holds.
func (r *resource) heldChildren(children *bind.Children, record any) []any {
	records := reflect.ValueOf(record).Elem().FieldByIndex(children.Relation.Index)
	if children.One() {
		if records.IsNil() {
			return nil
		}
		return []any{r.model.Copy(records.Interface())}
	}
	held := make([]any, records.Len())
	for i := range held {
		held[i] = r.model.Copy(records.Index(i).Addr().Interface())
	}

	return held
}

func storedItems(children *bind.Children, record any) (jsontext.Value, error) {
	encoded, err := json.Marshal(reflect.ValueOf(record).Elem().FieldByIndex(children.Relation.Index).Interface())
	if err != nil {
		return nil, err
	}
	if encoded, err = wire.Value(encoded); err != nil {
		return nil, err
	}

	return children.Items(encoded, false)
}

// The validated items that a save writes through a has-many repeater, or the one of a related record's layout, whose
// values the scratch record holds.
type childList struct {
	input bind.Input
	items []any
	// What a belongs-to's record was, and whether writePreceding changed it.
	old   jsontext.Value
	wrote bool
}

// writeChildren writes the items of the has-many repeaters, and the record of each has-one's layout, as the related
// records of record, once it is written itself, and returns a change for each field whose records changed, those of
// writePreceding among them.
func (r *resource) writeChildren(ctx context.Context, record any, written written, created bool) ([]FieldChange, error) {
	var changes []FieldChange
	for _, list := range written.children {
		children, old := list.input.Children, jsontext.Value("null")
		held := reflect.ValueOf(record).Elem().FieldByIndex(children.Relation.Index)
		if children.Precedes() {
			old = list.old
		} else if created {
			held.SetZero()
		} else {
			if held.IsNil() {
				if err := loadChildren(ctx, []bind.Input{list.input}, record, false); err != nil {
					return nil, err
				}
			}
			var err error
			if old, err = storedItems(children, record); err != nil {
				return nil, err
			}
		}
		wrote, err := list.wrote, error(nil)
		switch {
		case children.Precedes():
		case children.One():
			_, wrote, err = writeRelated(ctx, list, record, written)
		default:
			wrote, err = writeItems(ctx, children.Relation.Name, children, record, list.items, written.scratch.Elem().FieldByIndex(children.Relation.Index))
		}
		if err != nil {
			return nil, err
		}
		if !wrote {
			continue
		}
		if err := loadChildren(ctx, []bind.Input{list.input}, record, false); err != nil {
			return nil, err
		}
		current, err := storedItems(children, record)
		if err != nil {
			return nil, err
		}
		changes = append(changes, FieldChange{Field: list.input.Field.Column, Old: old, New: current})
	}

	return changes, nil
}

// The items pair with the related records that parent holds, which a version check read and locked, so one that
// another save added since stays as it is. Each item's own related records follow its record.
func writeItems(ctx context.Context, path string, children *bind.Children, parent any, items []any, values reflect.Value) (bool, error) {
	related, err := childResource(ctx, children)
	if err != nil {
		return false, err
	}
	if values.Len() != len(items) {
		return false, fmt.Errorf("halogen: a hook changed how many items the %s repeater writes", path)
	}
	left := related.heldChildren(children, parent)
	wrote, mayCreate := false, false
	for i := range items {
		item := items[i].(bind.Item)
		changes, err := childValues(children, path, item, values.Index(i), i)
		if err != nil {
			return false, err
		}
		at := slices.IndexFunc(left, func(record any) bool {
			return item.Key != "" && item.Key == keyText(reflect.ValueOf(record).Elem().FieldByIndex(children.Key.Index))
		})
		var record any
		if at < 0 {
			if !mayCreate {
				if err := related.authorizeChildCreate(ctx); err != nil {
					return false, err
				}
				mayCreate = true
			}
			if record, err = related.createChild(ctx, children, parent, changes); err != nil {
				return false, err
			}
			wrote = true
		} else {
			record = left[at]
			left = slices.Delete(left, at, at+1)
			changed, err := related.updateChild(ctx, children, record, changes)
			if err != nil {
				return false, err
			}
			wrote = wrote || changed
		}
		for _, j := range item.Written {
			input := item.Kind.Inputs[j]
			if input.Children == nil {
				continue
			}
			nested, _ := item.Wire.Elem().Field(j).Interface().([]any)
			nestedWrote, err := writeItems(ctx, path+"."+input.Field.Column, input.Children, record, nested, values.Index(i).FieldByIndex(input.Children.Relation.Index))
			if err != nil {
				return false, err
			}
			wrote = wrote || nestedWrote
		}
	}
	if children.Keeps {
		return wrote, nil
	}
	for _, record := range left {
		if err := related.deleteChild(ctx, path, children, record); err != nil {
			return false, err
		}
		wrote = true
	}

	return wrote, nil
}

type childValue struct {
	field     bind.Field
	value     reflect.Value
	canonical func(jsontext.Value) (jsontext.Value, error)
}

func childValues(children *bind.Children, path string, item bind.Item, values reflect.Value, index int) ([]childValue, error) {
	var written []childValue
	for _, i := range item.Written {
		input := item.Kind.Inputs[i]
		if input.Children != nil {
			continue
		}
		written = append(written, childValue{field: input.Field, value: values.FieldByIndex(input.Field.Index), canonical: input.Canonical})
		if input.Upload == nil {
			continue
		}
		if names, ok := bind.ColumnField(children.Relation.Related, input.Upload.Names); ok {
			written = append(written, childValue{field: names, value: values.FieldByIndex(names.Index)})
		}
	}
	if children.Position == nil {
		return written, nil
	}
	position, fits := positionOf(children.Position.Type, index+1)
	if !fits {
		return nil, web.Errorf(http.StatusRequestEntityTooLarge, "The `%s.%d` item's position doesn't fit its order column.", path, index)
	}

	return append(written, childValue{field: *children.Position, value: position}), nil
}

func positionOf(t reflect.Type, place int) (reflect.Value, bool) {
	position := reflect.New(t).Elem()
	if position.CanUint() {
		if position.OverflowUint(uint64(place)) {
			return position, false
		}
		position.SetUint(uint64(place))
		return position, true
	}
	if position.OverflowInt(int64(place)) {
		return position, false
	}
	position.SetInt(int64(place))

	return position, true
}

func (r *resource) authorizeChildCreate(ctx context.Context) error {
	if r.policy.create == nil {
		return auth.DenyAsNotFound()
	}

	return r.asks(ctx, "create", r.policy.create, nil)
}

func (r *resource) createChild(ctx context.Context, children *bind.Children, parent any, values []childValue) (any, error) {
	record := r.model.New()
	fields := reflect.ValueOf(record).Elem()
	for _, value := range values {
		fields.FieldByIndex(value.field.Index).Set(value.value)
	}
	if !children.Precedes() {
		key := reflect.ValueOf(parent).Elem().FieldByIndex(children.Local.Index)
		if err := setField(fields.FieldByIndex(children.Foreign.Index), heldKey(key)); err != nil {
			return nil, fmt.Errorf("halogen: the %s relationship's foreign key: %w", children.Relation.Name, err)
		}
	}
	if tenant, ok := tenantOf(ctx); ok && r.ownerField != nil {
		if err := setField(fields.FieldByIndex(r.ownerField.Index), tenant.Key); err != nil {
			return nil, err
		}
	}
	if err := r.model.Create(ctx, record); err != nil {
		return nil, err
	}
	if err := r.attachTenant(ctx, record); err != nil {
		return nil, err
	}
	if children.AfterCreate == nil {
		return record, nil
	}

	return record, children.AfterCreate(ctx, record)
}

func (r *resource) updateChild(ctx context.Context, children *bind.Children, record any, values []childValue) (bool, error) {
	fields, changed := reflect.ValueOf(record).Elem(), db.Values{}
	for _, value := range values {
		same, err := value.holds(fields.FieldByIndex(value.field.Index))
		if err != nil {
			return false, err
		}
		if !same {
			changed[value.field.Column] = value.value.Interface()
		}
	}
	if len(changed) == 0 {
		return false, nil
	}
	if err := r.authorize(ctx, schema.RecordAbilityUpdate, record); err != nil {
		return false, err
	}
	if err := r.model.Update(ctx, record, changed); err != nil {
		return false, err
	}
	if children.AfterSave == nil {
		return true, nil
	}

	return true, children.AfterSave(ctx, record)
}

func (v childValue) holds(stored reflect.Value) (bool, error) {
	var texts [2]jsontext.Value
	for i, value := range []reflect.Value{stored, v.value} {
		text, err := json.Marshal(value.Interface(), json.Deterministic(true))
		if err == nil && v.canonical != nil {
			text, err = v.canonical(text)
		}
		if err != nil {
			return false, err
		}
		texts[i] = text
	}

	return bytes.Equal(texts[0], texts[1]), nil
}

func (r *resource) deleteChild(ctx context.Context, path string, children *bind.Children, record any) error {
	if err := r.authorize(ctx, schema.RecordAbilityDelete, record); err != nil {
		return err
	}
	if children.BeforeDelete != nil {
		if err := children.BeforeDelete(ctx, record); err != nil {
			return err
		}
	}
	for _, input := range children.Inputs {
		if input.Children == nil {
			continue
		}
		path := path + "." + input.Field.Column
		related, err := childResource(ctx, input.Children)
		if err != nil {
			return err
		}
		nested, err := related.childrenOf(input.Children, record).Get(ctx)
		if err != nil {
			return err
		}
		if len(nested) > 0 && input.Children.Keeps {
			return auth.Deny(fmt.Sprintf("The record can't be deleted: the `%s` repeater keeps the related records it holds.", path))
		}
		for _, child := range nested {
			if err := related.deleteChild(ctx, path, input.Children, child); err != nil {
				return err
			}
		}
	}
	deleted := r.model.Copy(record)
	if err := r.deleteModel(ctx, record); err != nil {
		return err
	}
	if children.AfterDelete == nil {
		return nil
	}

	return children.AfterDelete(ctx, deleted)
}
