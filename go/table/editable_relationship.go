package table

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/db"
	"go.laravel.com/pagination"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Relationship offers the records of a belongs-to relationship by their title column.
func (c *SelectColumn) Relationship[R any](relation **R, title string) *SelectColumn {
	c.relationship = func(probe *bind.Probe, column bind.Field) (*bind.CellRelationship, error) {
		related, err := probe.Relation(relation)
		if err != nil {
			return nil, err
		}
		if related.Kind != "belongs_to" || related.ForeignKey != column.Column {
			return nil, fmt.Errorf("the %s select column needs a belongs_to relationship whose foreign key is %s", column.Column, column.Column)
		}
		key, err := bind.KeyColumn(related.Related)
		if err != nil {
			return nil, err
		}
		if key != related.OwnerKey {
			return nil, fmt.Errorf("the %s relationship must use the related record's primary key %s", related.Name, key)
		}
		id, err := bind.ColumnOf(related.Related, key)
		if err != nil {
			return nil, err
		}
		field, err := bind.ColumnOf(related.Related, title)
		if err != nil {
			return nil, err
		}
		if field.Type.Kind() != reflect.String {
			return nil, fmt.Errorf("the %s relationship needs a text title column", related.Name)
		}
		option := func(record any) schema.SelectOption {
			v := reflect.ValueOf(record).Elem()
			return schema.SelectOption{Value: fmt.Sprint(v.FieldByIndex(id.Index).Interface()), Label: v.FieldByIndex(field.Index).String()}
		}
		return &bind.CellRelationship{Model: related.Related, Title: title,
			Page: func(ctx context.Context, base rows.Rows, search string, page pagination.Page) (*pagination.Paginator[schema.SelectOption], error) {
				query, _, err := bind.Search(ctx, base, bind.Searched{Columns: []string{title}}, search)
				if err != nil {
					return nil, err
				}
				found, err := bind.OrderBy(ctx, query, title, false).OrderByDirection(key, db.Asc).Paginate(ctx, page)
				if err != nil {
					return nil, err
				}
				return found.WithQueryString().Map(option), nil
			},
			Labels: func(ctx context.Context, base rows.Rows, keys []string) ([]schema.SelectOption, error) {
				found, err := base.WhereIn(key, keys).Get(ctx)
				if err != nil {
					return nil, err
				}
				labels := make([]schema.SelectOption, len(found))
				for i, record := range found {
					labels[i] = option(record)
				}
				return labels, nil
			},
		}, nil
	}
	return c
}
