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
	"sync"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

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
		if most := input.Items.MaxItemsForProcessing; most != nil {
			query = query.Limit(*most + 1)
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
	return r.heldBy(children, record, r.childRows(children))
}

func (r *resource) hasChildInTrash(ctx context.Context, children *bind.Children, record any) (bool, error) {
	if !r.hasSoftDeletes() {
		return false, nil
	}
	inTrash := r.model.Scoped(r.model.Query(), children.Relation.Scope).WhereNotNull(r.trash.column)

	return r.heldBy(children, record, inTrash).Exists(ctx)
}

func (r *resource) heldBy(children *bind.Children, record any, query rows.Rows) rows.Rows {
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

// filesFor says whose private files the page of record shows: its own where canView does, or without canView, on a page
// that asked the policy already, and those of each related record that it holds where that record's own policy lets the
// user view it, asked once for each.
func (r *resource) filesFor(ctx context.Context, record any, canView func() (bool, error)) upload.Viewer {
	if canView == nil {
		canView = func() (bool, error) { return true, nil }
	}
	var lock sync.Mutex
	related := map[string]map[string]upload.Viewer{}

	return upload.Viewer{CanView: sync.OnceValues(canView), Related: func(children *bind.Children, key string) (upload.Viewer, error) {
		lock.Lock()
		defer lock.Unlock()
		viewers, ok := related[children.Relation.Name]
		if !ok {
			of, err := childResource(ctx, children)
			if err != nil {
				return upload.Viewer{}, err
			}
			viewers = map[string]upload.Viewer{}
			for _, held := range of.heldChildren(children, record) {
				var key string
				if !children.One() {
					key = fmt.Sprint(reflect.ValueOf(held).Elem().FieldByIndex(children.Key.Index).Interface())
				}
				viewers[key] = of.filesFor(ctx, held, func() (bool, error) { return isAllowed(of.authorize(ctx, schema.RecordAbilityView, held)) })
			}
			related[children.Relation.Name] = viewers
		}
		viewer, ok := viewers[key]
		if !ok {
			viewer.CanView = func() (bool, error) { return false, nil }
		}
		return viewer, nil
	}}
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
	// What a belongs-to's record was, and whether its write before the record changed it.
	old       jsontext.Value
	passwords relatedPasswords
	wrote     bool
}

// The items pair with the related records that parent holds, which a version check read and locked, so one that
// another save added since stays as it is. Those that no item has go first, since an item may take a value of theirs that
// the database keeps unique. Each item's own related records follow its record.
func writeItems(ctx context.Context, path string, children *bind.Children, parent any, items []any, values reflect.Value) (bool, error) {
	related, err := childResource(ctx, children)
	if err != nil {
		return false, err
	}
	if values.Len() != len(items) {
		return false, fmt.Errorf("halogen: a hook changed how many items the %s repeater writes", path)
	}
	left := related.heldChildren(children, parent)
	paired := make([]any, len(items))
	for i := range items {
		item := items[i].(bind.Item)
		at := slices.IndexFunc(left, func(record any) bool {
			return item.Key != "" && item.Key == keyText(reflect.ValueOf(record).Elem().FieldByIndex(children.Key.Index))
		})
		if at >= 0 {
			paired[i] = left[at]
			left = slices.Delete(left, at, at+1)
		}
	}
	wrote, mayCreate := false, false
	if !children.Keeps {
		for _, record := range left {
			if err := related.deleteChild(ctx, path, children, record); err != nil {
				return false, err
			}
			wrote = true
		}
	}
	for i := range items {
		item := items[i].(bind.Item)
		changes, err := childValues(children, path, item, values.Index(i), i)
		if err != nil {
			return false, err
		}
		record := paired[i]
		if record == nil {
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
	if t.Kind() == reflect.Pointer {
		position, ok := positionOf(t.Elem(), place)
		filled := reflect.New(t.Elem())
		filled.Elem().Set(position)
		return filled, ok
	}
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
	if tenant, ok := tenantOf(ctx); ok && r.resolved.ownerField != nil {
		if err := setField(fields.FieldByIndex(r.resolved.ownerField.Index), tenant.Key); err != nil {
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
	if err := inUse(ctx, r.deleteModel(ctx, record)); err != nil {
		return err
	}
	if children.AfterDelete == nil {
		return nil
	}

	return children.AfterDelete(ctx, deleted)
}
