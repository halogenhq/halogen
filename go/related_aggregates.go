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
		case "sum", "avg":
			q = q.SelectRaw(a.Fn + "(" + db.From(ctx).Dialect().Quote("halogen_related."+a.Column) + ")")
		case "exists":
			q = q.SelectRaw("count(*) > 0")
		case "count":
			q = q.SelectRaw("count(*)")
		}
		filtered[a.Field.Column] = q
	}
	return filtered
}

func (r *Resource[M, U]) aggregateRows(scope string) (*db.Query, string) {
	q := model.Query[M]()
	if scope != "" {
		apply := reflect.ValueOf(new(M)).MethodByName(scope).Interface().(func(*model.Builder[M]) *model.Builder[M])
		q = q.Scope(apply)
	}
	return r.untrashed(q).Select().Reorder(), r.keyColumn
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
