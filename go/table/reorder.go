package table

import (
	"cmp"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
)

type reorder struct {
	field     any
	direction SortDirection
}

// Reorderable lets the users whom the resource's policy lets Reorder put
// the records in order, by dragging a row's handle or with the keyboard,
// and keeps each record's position, from 1, in the integer column of field:
//
//	table.New(...).Reorderable(&c.Position)
//
// The list sends the order of every record of the resource's scope to
// POST {panel}/{resource}/reorderings, which writes the positions in one
// transaction. The table shows its records on one page, as WithoutPagination
// does, and sorts them by the column, in ReorderDirection's direction. The
// panel refuses to boot without the policy's Reorder, and with another
// default sort, Groups or pages by cursor.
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

// Position is the type of a column that keeps a reorderable table's order:
// an integer, or a pointer to one for a nullable column, which a reorder
// fills, as Spatie's order_column.
type Position interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 |
		*int | *int8 | *int16 | *int32 | *int64 | *uint | *uint8 | *uint16 | *uint32 | *uint64
}

// inOrder is the table with what its order or its tree needs: one page, and
// for an order the sort by its column. Pages would leave records out of the
// order that the user sends, and children away from their parents.
func (t *Table) inOrder() *Table {
	if t.reorder.field == nil && t.nesting.bound == nil {
		return t
	}
	ordered := *t
	if ordered.pages != pagingCursor {
		ordered.WithoutPagination()
	}
	if ordered.reorder.field != nil && len(ordered.defaultSort) == 0 {
		ordered.defaultSort = []*Sort{{site: callsite.Here(), field: ordered.reorder.field, direction: cmp.Or(ordered.reorder.direction, SortDirectionAsc)}}
	}

	return &ordered
}

func (o reorder) bind(probe *bind.Probe, table *bind.Table, defaultSort []*Sort) error {
	if o.field == nil {
		return nil
	}
	field, err := probe.Resolve(o.field)
	if err != nil {
		return fmt.Errorf("its Reorderable: %w", err)
	}
	direction := cmp.Or(o.direction, SortDirectionAsc)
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
		return fmt.Errorf("it keeps its order in the %s column, so it lists its records by it: remove its default sort, or make it DefaultSort(&...%s, table.SortDirection%s) alone", field.Column, field.Column, name)
	}
	if table.Schema.WithoutPagination == nil {
		return errors.New("a reorderable table shows every record on one page: remove CursorPaginate, InfiniteScroll or Reorderable")
	}
	if len(table.Groups) > 0 {
		return errors.New("a grouped table cannot be reordered: remove Groups or Reorderable")
	}
	table.Reorder = &bind.Reorder{Column: field.Column, Index: field.Index, Descending: direction == SortDirectionDesc}
	table.Schema.Reorderable = new(true)

	return nil
}
