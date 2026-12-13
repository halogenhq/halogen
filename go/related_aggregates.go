package halogen

import (
	"context"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
)

// Only WithCountQuery accepts a constraint. Use the same subquery for a count's value and order.
func (r *Resource[M, U]) aggregateQueries(ctx context.Context, aggregates []bind.Aggregate) map[string]*db.Query {
	panel := CurrentPanel[U](ctx)
	if panel == nil || len(aggregates) == 0 {
		return nil
	}
	filtered := map[string]*db.Query{}
	for _, a := range aggregates {
		rel := a.Relation
		resource, _ := panel.resourceOf(rel.Related)
		related, ok := resource.(interface {
			HasSoftDeletes() bool
			aggregateRows(string) (*db.Query, string)
		})
		if !ok || !related.HasSoftDeletes() {
			continue
		}
		rows, key := related.aggregateRows(rel.Scope)
		filtered[a.Field.Column] = r.aggregateOf(ctx, a, rows, key)
	}
	return filtered
}

// aggregateOf returns the subquery of a over rows, the related records that
// it aggregates, whose key column is key, for each record of the list.
func (r *Resource[M, U]) aggregateOf(ctx context.Context, a bind.Aggregate, rows *db.Query, key string) *db.Query {
	rel := a.Relation
	q := db.TableSub(rows, "halogen_related")
	local, remote := rel.LocalKey, "halogen_related."+rel.ForeignKey
	switch rel.Kind {
	case "belongs_to":
		local, remote = rel.ForeignKey, "halogen_related."+rel.OwnerKey
	case "belongs_to_many":
		q = q.Join(rel.JoinTable, rel.JoinTable+"."+rel.RelatedColumn, "=", "halogen_related."+key)
		local, remote = r.keyColumn, rel.JoinTable+"."+rel.ParentColumn
	}
	q = q.WhereColumn(remote, "=", bind.TableOf(reflect.TypeFor[M]())+"."+local)
	switch a.Fn {
	case "sum":
		q = q.SelectRaw("coalesce(sum(" + db.From(ctx).Dialect().Quote("halogen_related."+a.Column) + "), 0)")
	case "avg":
		q = q.SelectRaw("avg(" + db.From(ctx).Dialect().Quote("halogen_related."+a.Column) + ")")
	case "exists":
		q = q.SelectRaw("count(*) > 0")
	case "count":
		q = q.SelectRaw("count(*)")
	}

	return q
}

// scopedRows returns the rows of the records that the user may reach in
// ctx's request, outside the trash, of the model's scope method named
// scope, if any, and their key column, which another resource's aggregates
// over them read.
func (r *Resource[M, U]) scopedRows(ctx context.Context, scope string) (*db.Query, string) {
	return withScope(r.scoped(ctx), scope).Select().Reorder(), r.keyColumn
}

// entryAggregates fills the fields of stored that aggregates load, as the
// View page shows them: over the records of the related model's resource in
// the panel, of its scope outside its trash, and none for a user whom that
// resource doesn't let list them, whose entry shows no value. A relation
// whose model has no resource in the panel aggregates every related record.
func (r *Resource[M, U]) entryAggregates(ctx context.Context, stored *M, aggregates []bind.Aggregate) error {
	if len(aggregates) == 0 || r.records != nil {
		return nil
	}
	panel, _ := ctx.Value(panelKey{}).(requestPanel)
	filtered := map[string]*db.Query{}
	var whole []bind.Aggregate
	for _, a := range aggregates {
		var related scopedResource
		ok := false
		if panel != nil {
			related, ok = panel.resourceOf(a.Relation.Related)
		}
		if !ok {
			whole = append(whole, a)
			continue
		}
		allowed, err := isAllowed(related.AuthorizeViewAny(ctx))
		if err != nil {
			return err
		}
		if allowed {
			rows, key := related.scopedRows(ctx, a.Relation.Scope)
			filtered[a.Field.Column] = r.aggregateOf(ctx, a, rows, key)
		}
	}
	items := []M{*stored}
	if err := r.loadAggregates(ctx, items, aggregates, filtered); err != nil {
		return err
	}
	if len(whole) > 0 {
		key, err := r.RecordKey(stored)
		if err != nil {
			return err
		}
		loaded, err := bind.WithAggregates(model.Query[M]().WhereEq(r.keyColumn, key), whole, nil).First(ctx)
		if err != nil {
			return err
		}
		into, from := reflect.ValueOf(&items[0]).Elem(), reflect.ValueOf(&loaded).Elem()
		for _, a := range whole {
			into.FieldByIndex(a.Field.Index).Set(from.FieldByIndex(a.Field.Index))
		}
	}
	*stored = items[0]

	return nil
}

func (r *Resource[M, U]) aggregateRows(scope string) (*db.Query, string) {
	return r.untrashed(withScope(model.Query[M](), scope)).Select().Reorder(), r.keyColumn
}

// withScope returns q narrowed by the model's scope method named scope, a
// relationship's, or q for none.
func withScope[M any](q *model.Builder[M], scope string) *model.Builder[M] {
	if scope == "" {
		return q
	}

	return q.Scope(reflect.ValueOf(new(M)).MethodByName(scope).Interface().(func(*model.Builder[M]) *model.Builder[M]))
}

// One query fills the page's aggregate fields with their declared Go types.
func (r *Resource[M, U]) loadAggregates(ctx context.Context, items []M, aggregates []bind.Aggregate, filtered map[string]*db.Query) error {
	if len(filtered) == 0 || len(items) == 0 {
		return nil
	}
	key, err := model.KeyField(reflect.TypeFor[M]())
	if err != nil {
		return err
	}
	fields := []reflect.StructField{{Name: "Owner", Type: key.Type}}
	var destinations []bind.Field
	query := db.Table(bind.TableOf(reflect.TypeFor[M]())).Select(r.keyColumn + " as owner")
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
			record := reflect.ValueOf(&chunk[i]).Elem()
			keys[i] = record.FieldByIndex(key.Index).Interface()
			byKey[fmt.Sprint(keys[i])] = record
		}
		rows := reflect.New(reflect.SliceOf(rowType))
		if err := query.WhereIn(r.keyColumn, keys).GetInto(ctx, rows.Interface()); err != nil {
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
