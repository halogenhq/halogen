package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// listTrends returns what the sparkline columns draw of each of items, by column, as JSON. They draw the related records
// that a list's counts count, and ask no policy of the related resource.
func (r *resource) listTrends(ctx context.Context, items []any, trends []bind.Trend) (map[string][]jsontext.Value, error) {
	if len(items) == 0 || len(trends) == 0 {
		return nil, nil
	}
	panel, _ := ctx.Value(panelKey{}).(*panel)
	lines := make(map[string][]jsontext.Value, len(trends))
	for _, trend := range trends {
		related := trend.Related.Scoped(trend.Related.Query(), trend.Relation.Scope)
		if panel != nil {
			if of, ok := panel.resourceOf(trend.Related.Type()); ok {
				related = r.countedRows(ctx, of, related)
			}
		}
		points, err := trendPoints(ctx, trend, related.Select().Reorder(), items)
		if err != nil {
			return nil, err
		}
		encoded := make([]jsontext.Value, len(points))
		for i, line := range points {
			if encoded[i], err = json.Marshal(line); err != nil {
				return nil, err
			}
		}
		lines[trend.Field.Column] = encoded
	}

	return lines, nil
}

// trendState is the state of a sparkline entry: over the related records that the user reaches through their resource,
// and none for a user who may not list them.
func trendState(trend bind.Trend) func(ctx context.Context, record any, _ schema.ResourceRecord) (any, error) {
	return func(ctx context.Context, record any, _ schema.ResourceRecord) (any, error) {
		listed := trend.Relation
		listed.Related = trend.Related.Type()
		of, allowed, err := listedResource(ctx, listed)
		if err != nil || !allowed {
			return nil, err
		}
		related := trend.Related.Scoped(trend.Related.Query(), trend.Relation.Scope).Select().Reorder()
		if of != nil {
			related = of.scopedRows(ctx, trend.Relation.Scope)
		}
		points, err := trendPoints(ctx, trend, related, []any{record})
		if err != nil {
			return nil, err
		}

		return points[0], nil
	}
}

// trendPoints returns the trend of each of records over related, in one query for 500 records.
func trendPoints(ctx context.Context, trend bind.Trend, related *db.Query, records []any) ([][]float64, error) {
	rel := trend.Relation
	owner := reflect.TypeOf(records[0]).Elem()
	const table = "halogen_related."
	query := db.TableSub(related, "halogen_related")
	local, remote, typed := rel.LocalKey, table+rel.ForeignKey, table
	if rel.JoinTable != "" {
		key, err := bind.KeyColumn(rel.Related)
		if err != nil {
			return nil, err
		}
		if local, err = bind.KeyColumn(owner); err != nil {
			return nil, err
		}
		query = query.Join(rel.JoinTable, rel.JoinTable+"."+rel.RelatedColumn, "=", table+key)
		remote, typed = rel.JoinTable+"."+rel.ParentColumn, rel.JoinTable+"."
	}
	if morph := rel.MorphType(owner); morph.Column != "" {
		query = query.WhereEq(typed+morph.Column, morph.Name)
	}
	key, err := bind.ColumnOf(owner, local)
	if err != nil {
		return nil, err
	}
	span := trend.Calendar.Last(date.Now(ctx).In(i18n.Timezone(ctx)), trend.Last)
	source := rows.Owned{Query: query, Owner: remote, Date: table + trend.Date, OfDays: trend.OfDays}
	if trend.Aggregate.Column != "" {
		source.Value = table + trend.Aggregate.Column
	}
	lines := make([][]float64, 0, len(records))
	for chunk := range slices.Chunk(records, 500) {
		keys := make([]any, len(chunk))
		for i, record := range chunk {
			keys[i] = reflect.ValueOf(record).Elem().FieldByIndex(key.Index).Interface()
		}
		found, err := rows.OwnedTrends(ctx, trend.Aggregate, span, source, keys)
		if err != nil {
			return nil, fmt.Errorf("the %s sparkline: %w", trend.Field.Column, err)
		}
		lines = append(lines, found...)
	}

	return lines, nil
}
