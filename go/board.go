package halogen

import (
	"context"

	"go.laravel.com/pagination"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// lanes returns the columns of board for the user on ctx. A relationship's are the related resource's records.
func (r *resource) lanes(ctx context.Context, board *bind.Board) ([]bind.Lane, error) {
	relationship := board.Editable.Relationship
	if relationship == nil {
		return board.Lanes(nil), nil
	}
	panel, _ := ctx.Value(panelKey{}).(*panel)
	if panel == nil {
		return board.Lanes(nil), nil
	}
	related, ok := panel.resourceOf(relationship.Model)
	if !ok {
		return board.Lanes(nil), nil
	}
	if allowed, err := isAllowed(related.authorizeViewAny(ctx)); err != nil || !allowed {
		return board.Lanes(nil), err
	}
	found, err := relationship.Page(ctx, related.scoped(ctx), "", pagination.Page{Number: 1, Size: optionsLimit})
	if err != nil {
		return nil, err
	}

	return board.Lanes(found.Items()), nil
}

// onBoard keeps q to the records of the board that query lays the list out as, so that a selection of every match holds
// none that the board leaves out.
func (r *resource) onBoard(ctx context.Context, q rows.Rows, list *bind.Table, query schema.TableQuery) (rows.Rows, error) {
	if query.Layout != schema.ListLayoutBoard || list.Board == nil {
		return q, nil
	}
	lanes, err := r.lanes(ctx, list.Board)
	if err != nil {
		return nil, err
	}

	return list.Board.On(ctx, q, lanes), nil
}

// boardRecords returns the first records of each column of the list's board, one column after another, with how many
// each holds.
func (r *resource) boardRecords(ctx context.Context, list *bind.Table, listing bind.Listing, query schema.TableQuery) ([]any, []schema.BoardColumnRecords, error) {
	lanes, err := r.lanes(ctx, list.Board)
	if err != nil {
		return nil, nil, err
	}
	totals, err := listing.CountLanes(ctx, list.Board, lanes, list.CountLimit)
	if err != nil {
		return nil, nil, err
	}
	columns := make([]schema.BoardColumnRecords, len(lanes))
	for i, lane := range lanes {
		columns[i] = schema.BoardColumnRecords{Value: lane.Value, Label: lane.Label, Total: totals[i]}
	}
	items := []any{}
	left := int(list.Schema.MaxSelectableRecords)
	if list.Schema.WithoutPagination != nil {
		// In the table's own order, which a reorder keeps.
		items, err = listing.OnBoard(ctx, list.Board, lanes).Get(ctx, 0, left)
		return items, columns, err
	}
	for i, lane := range lanes {
		limit := *query.PerPage
		if asked, ok := query.Limits[lane.Key()]; ok {
			limit = asked
		}
		size := int(min(limit, int64(left)))
		if size == 0 || totals[i] == 0 {
			continue
		}
		read, err := listing.Lane(ctx, list.Board, lane).Get(ctx, 0, size)
		if err != nil {
			return nil, nil, err
		}
		left -= len(read)
		items = append(items, read...)
	}

	return items, columns, nil
}
