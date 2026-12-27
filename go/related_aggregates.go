package halogen

import (
	"context"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
)

// Only WithCountWhere accepts a constraint. Use the same rows for a total's value and order.
func (r *resource) totals(ctx context.Context, aggregates []bind.Aggregate) bind.Totals {
	panel, _ := ctx.Value(panelKey{}).(*panel)
	totals := bind.Totals{Values: map[string]*db.Query{}, Related: map[string]*db.Query{}}
	for _, a := range aggregates {
		name := a.Field.Column
		if panel != nil {
			related, ok := panel.resourceOf(modelOf(a.Relation.Related))
			if ok && (related.hasSoftDeletes() || r.countsTenants(related)) {
				counted := r.countedRows(ctx, related, related.model.Scoped(related.model.Query(), a.Relation.Scope)).Select().Reorder()
				totals.Values[name], totals.Related[name] = a.Of(db.From(ctx).Dialect(), counted), counted
				continue
			}
		}
		if a.Related != nil {
			totals.Related[name] = a.Related.Scoped(a.Related.Query(), a.Relation.Scope).Select().Reorder()
		}
	}

	return totals
}

// A record that several tenants reach may relate records of each of them. A tenant's own relates no other's.
func (r *resource) countsTenants(related *resource) bool {
	return related.resolved.ownedBy != nil && r.spansTenants()
}

// countedRows keeps of query, over the records of related, those that a total in r's list counts: out of the trash,
// and the current tenant's.
func (r *resource) countedRows(ctx context.Context, related *resource, query rows.Rows) rows.Rows {
	query = related.untrashed(query)
	if !r.countsTenants(related) {
		return query
	}
	current, ok := tenantOf(ctx)
	if !ok {
		return query.WhereRaw("1 = 0")
	}

	return related.tenantScope(query, current.Key)
}

func (r *resource) scopedRows(ctx context.Context, scope string) *db.Query {
	return r.model.Scoped(r.scoped(ctx), scope).Select().Reorder()
}

// A user whom the related resource doesn't let list its records sees no aggregate of them.
func (r *resource) entryAggregates(ctx context.Context, records []any, aggregates []bind.Aggregate) error {
	if len(aggregates) == 0 || len(records) == 0 || r.isStored() {
		return nil
	}
	panel, _ := ctx.Value(panelKey{}).(*panel)
	filtered := map[string]*db.Query{}
	var whole []bind.Aggregate
	for _, a := range aggregates {
		var related *resource
		ok := false
		if panel != nil {
			related, ok = panel.resourceOf(modelOf(a.Relation.Related))
		}
		if !ok {
			whole = append(whole, a)
			continue
		}
		allowed, err := isAllowed(related.authorizeViewAny(ctx))
		if err != nil {
			return err
		}
		if allowed {
			filtered[a.Field.Column] = a.Of(db.From(ctx).Dialect(), related.scopedRows(ctx, a.Relation.Scope))
		}
	}
	if err := r.loadAggregates(ctx, records, aggregates, filtered); err != nil {
		return err
	}
	if len(whole) == 0 {
		return nil
	}
	keys := make([]any, len(records))
	byKey := map[string]any{}
	for i, record := range records {
		key, err := r.recordKeyOf(record)
		if err != nil {
			return err
		}
		keys[i], byKey[fmt.Sprint(key)] = key, record
	}
	loaded, err := bind.WithAggregates(r.model.Query().WhereIn(r.resolved.keyColumn, keys), whole, bind.Totals{}).Get(ctx)
	if err != nil {
		return err
	}
	for _, found := range loaded {
		key, err := r.recordKeyOf(found)
		if err != nil {
			return err
		}
		into, from := reflect.ValueOf(byKey[fmt.Sprint(key)]).Elem(), reflect.ValueOf(found).Elem()
		for _, a := range whole {
			into.FieldByIndex(a.Field.Index).Set(from.FieldByIndex(a.Field.Index))
		}
	}

	return nil
}

// One query fills the page's aggregate fields with their declared Go types.
func (r *resource) loadAggregates(ctx context.Context, items []any, aggregates []bind.Aggregate, filtered map[string]*db.Query) error {
	if len(filtered) == 0 || len(items) == 0 {
		return nil
	}
	key, err := model.KeyField(r.model.Type())
	if err != nil {
		return err
	}
	fields := []reflect.StructField{{Name: "Owner", Type: key.Type}}
	var destinations []bind.Field
	query := db.Table(bind.TableOf(r.model.Type())).Select(r.resolved.keyColumn + " as owner")
	for _, a := range aggregates {
		sub := filtered[a.Field.Column]
		if sub == nil || slices.ContainsFunc(destinations, func(f bind.Field) bool { return f.Column == a.Field.Column }) {
			continue
		}
		alias := fmt.Sprintf("value%d", len(destinations))
		query = query.SelectSub(sub, alias)
		t := a.Field.Type
		if t.Kind() != reflect.Pointer {
			t = reflect.PointerTo(t)
		}
		fields = append(fields, reflect.StructField{Name: fmt.Sprintf("Value%d", len(destinations)), Type: t, Tag: reflect.StructTag(fmt.Sprintf(`db:"%s"`, alias))})
		destinations = append(destinations, a.Field)
	}
	rowType := reflect.StructOf(fields)
	for chunk := range slices.Chunk(items, 500) {
		keys := make([]any, len(chunk))
		byKey := map[string]reflect.Value{}
		for i := range chunk {
			record := reflect.ValueOf(chunk[i]).Elem()
			keys[i] = record.FieldByIndex(key.Index).Interface()
			byKey[fmt.Sprint(keys[i])] = record
		}
		rows := reflect.New(reflect.SliceOf(rowType))
		if err := query.WhereIn(r.resolved.keyColumn, keys).GetInto(ctx, rows.Interface()); err != nil {
			return err
		}
		for i := range rows.Elem().Len() {
			row := rows.Elem().Index(i)
			record := byKey[fmt.Sprint(row.Field(0).Interface())]
			for j, f := range destinations {
				value := row.Field(j + 1)
				field := record.FieldByIndex(f.Index)
				if field.Kind() == reflect.Pointer {
					field.Set(value)
				} else if !value.IsNil() {
					field.Set(value.Elem())
				}
			}
		}
	}
	return nil
}
