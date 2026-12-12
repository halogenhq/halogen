package table

import (
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
)

// reorder is the column that keeps a reorderable table's order, and the
// direction its positions run in.
type reorder struct {
	field     any
	direction SortDirection
}

// Reorderable lets the users whom the resource's policy lets Reorder put
// the records in order, by dragging a row's handle or with the keyboard,
// and keeps each record's position, from 1, in the integer column of field:
//
//	table.New(...).WithoutPagination().DefaultSortBy(table.NewSort(&c.Position, table.SortDirectionAsc)).Reorderable(&c.Position)
//
// The list sends the order of every record of the resource's scope to
// POST {panel}/{resource}/reorderings, which writes the positions in one
// transaction. The table sorts its records by the column alone by default,
// in ReorderDirection's direction, and the panel refuses to boot without
// that sort or without the policy's Reorder.
func (t *Table) Reorderable[V Position](field *V) *Table {
	t.reorder.field = field

	return t
}

// ReorderDirection runs the positions from the highest down, with
// SortDirectionDesc, so that the record on top holds the most, as a column
// that new records join at the top does. They run from 1 up by default.
func (t *Table) ReorderDirection(direction SortDirection) *Table {
	t.reorder.direction = direction

	return t
}

// Position is the type of a column that keeps a reorderable table's order.
type Position interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64
}

// bind resolves the order's column over probe into table, and returns what
// the table asks that it can't have: a default sort that isn't the
// positions' alone.
func (o reorder) bind(probe *bind.Probe, table *bind.Table, defaultSort []*Sort) error {
	if o.field == nil {
		if o.direction != 0 {
			return errors.New("its ReorderDirection orders nothing: add Reorderable to the table")
		}
		return nil
	}
	field, err := probe.Resolve(o.field)
	if err != nil {
		return fmt.Errorf("its Reorderable: %w", err)
	}
	direction := o.direction
	if direction == 0 {
		direction = SortDirectionAsc
	}
	sorted := len(defaultSort) == 1 && defaultSort[0].direction == direction
	if sorted {
		level, err := probe.Resolve(defaultSort[0].field)
		sorted = err == nil && level.Column == field.Column
	}
	if !sorted {
		name := "Asc"
		if direction == SortDirectionDesc {
			name = "Desc"
		}
		return fmt.Errorf("it keeps its order in the %s column, so it lists its records by it: set DefaultSortBy(table.NewSort(&...%s, table.SortDirection%s)) alone as its default sort", field.Column, field.Column, name)
	}
	if table.Schema.WithoutPagination == nil {
		return errors.New("a reorderable table shows every record on one page: add WithoutPagination or ClientSide")
	}
	if len(table.Groups) > 0 {
		return errors.New("a grouped table cannot be reordered: remove Groups or Reorderable")
	}
	table.Reorder = &bind.Reorder{Column: field.Column, Index: field.Index, Descending: direction == SortDirectionDesc}
	table.Schema.Reorderable = new(true)

	return nil
}
