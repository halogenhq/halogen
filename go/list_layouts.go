package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/pagination"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// lanes returns the columns of a board or the rows of a planner for the user on ctx. A relationship's are the related
// resource's records.
func (r *resource) lanes(ctx context.Context, column *bind.LaneColumn) ([]bind.Lane, error) {
	relationship := column.Editable.Relationship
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
	if err := panel.refusesReached(ctx, related); web.StatusOf(err) == http.StatusPaymentRequired {
		return board.Lanes(nil), nil
	} else if err != nil {
		return nil, err
	}
	first := pagination.Page{Number: 1, Size: optionsLimit}
	if column.Limit != nil {
		first.Size = *column.Limit
	}
	found, err := relationship.Page(ctx, related.offered(ctx, ""), first)
	if err != nil {
		return nil, err
	}

	return column.Lanes(found.Items()), nil
}

// onLayout keeps q to the records of the board, the calendar or the planner that query lays the list out as, so that a
// selection of every match holds none that the layout leaves out.
func (r *resource) onLayout(ctx context.Context, q rows.Rows, list *bind.Table, query schema.TableQuery) (rows.Rows, error) {
	switch {
	case query.Layout == schema.ListLayoutCalendar && list.Calendar != nil:
		return list.Calendar.On(ctx, q, query), nil
	case query.Layout == schema.ListLayoutPlanner && list.Planner != nil:
		rows, err := r.lanes(ctx, &list.Planner.Rows)
		if err != nil {
			return nil, err
		}
		return list.Planner.On(ctx, q, rows, query), nil
	case query.Layout != schema.ListLayoutBoard || list.Board == nil:
		return q, nil
	}
	lanes, err := r.lanes(ctx, &list.Board.LaneColumn)
	if err != nil {
		return nil, err
	}

	return list.Board.On(ctx, q, lanes), nil
}

// recordsOfDays returns the records of the days that a calendar or a planner shows, as many as a selection may hold, with
// how many there are.
func (r *resource) recordsOfDays(ctx context.Context, list *bind.Table, listing bind.Listing) ([]any, int, error) {
	most := int(list.Schema.MaxSelectableRecords)
	items, err := listing.Get(ctx, 0, most)
	if err != nil || len(items) < most {
		return items, len(items), err
	}
	total, err := listing.Count(ctx, list.CountLimit)

	return items, max(total, most), err
}

// checkSpan fails when values would end current before it starts on the list's calendar or its planner. The form's own
// rules read the values of the request alone, and a resize sends no start.
func (r *resource) checkSpan(ctx context.Context, current any, values map[string]jsontext.Value) error {
	spans := r.resolved.list.Spans()
	written := slices.IndexFunc(spans, func(span bind.Span) bool {
		return span.End != "" && (values[span.Start] != nil || values[span.End] != nil)
	})
	if written < 0 {
		return nil
	}
	span := spans[written]
	stored, err := wire.Record(current)
	if err != nil {
		return err
	}
	moment := func(column string) string {
		value, ok := values[column]
		if !ok {
			value = stored[column]
		}
		var text string
		if json.Unmarshal(value, &text) != nil {
			return ""
		}
		return text
	}
	if !span.IsBackwards(moment(span.Start), moment(span.End)) {
		return nil
	}
	label := func(column string) string {
		for _, input := range r.resolved.inputs {
			if input.Field.Column == column {
				return input.AttributeIn(ctx)
			}
		}
		return column
	}
	message := messages.Attribute(messages.Message(ctx, "validation.after_or_equal"), label(span.End))
	var invalid validation.Errors
	invalid.Add(span.End, strings.ReplaceAll(message, ":date", label(span.Start)))

	return &web.InputError{Fields: invalid}
}

// boardRecords returns the first records of each column of the list's board, one column after another, with how many
// each holds.
func (r *resource) boardRecords(ctx context.Context, list *bind.Table, listing bind.Listing, query schema.TableQuery) ([]any, []schema.BoardColumnRecords, error) {
	lanes, err := r.lanes(ctx, &list.Board.LaneColumn)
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
		limit := int64(list.PageSize(query))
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
