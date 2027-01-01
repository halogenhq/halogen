package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"strings"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// LaneColumn is the column whose values are the columns of a board, or the rows of a planner, which a move writes as
// Editable's cell does.
type LaneColumn struct {
	Column   string
	Editable Editable
	// Nullable is whether the lanes start with the records without a value.
	Nullable bool
	// Limit is the most related records that have a lane, or nil for 50.
	Limit *int
}

// Board is the layout that groups a list's records into columns by the
// value of one of theirs, which a card's move writes.
type Board struct {
	LaneColumn
	// CanMove, when set, returns the refusal of a move of record to the
	// encoded value for the user on ctx, and Callback the model and the user
	// that it takes.
	CanMove  func(ctx context.Context, record any, to jsontext.Value) error
	Callback *Callback
}

// Lane is a column of a board or a row of a planner as a list's query reads it: a value of the layout's column, or nil
// for the records without one, and the title of the related record that it is the key of.
type Lane struct {
	Value *string
	Label *string
}

// Key is the lane's key in ?limits[key]=.
func (l Lane) Key() string {
	if l.Value == nil {
		return ""
	}

	return *l.Value
}

// Lanes returns the lanes of the column's values, whose related records are related for a relationship's.
func (c *LaneColumn) Lanes(related []schema.SelectOption) []Lane {
	var lanes []Lane
	if c.Nullable {
		lanes = append(lanes, Lane{})
	}
	for _, option := range related {
		lanes = append(lanes, Lane{Value: &option.Value, Label: &option.Label})
	}
	if c.Editable.Relationship == nil {
		for _, value := range c.Editable.Options {
			lanes = append(lanes, Lane{Value: &value})
		}
	}

	return lanes
}

// Constraint is what keeps the records of lane alone.
func (c *LaneColumn) Constraint(lane Lane) Constraint {
	if lane.Value == nil {
		return Constraint{Column: c.Column, Op: ConstraintNull}
	}

	return Constraint{Column: c.Column, Op: ConstraintEq, Values: []any{*lane.Value}}
}

// On keeps q's records to those of lanes.
func (c *LaneColumn) On(ctx context.Context, q rows.Rows, lanes []Lane) rows.Rows {
	if len(lanes) == 0 {
		return Constrain(ctx, q, []Constraint{{Column: c.Column, Op: ConstraintIn, Values: []any{}}})
	}
	groups := make([][]Constraint, len(lanes))
	for i, lane := range lanes {
		groups[i] = []Constraint{c.Constraint(lane)}
	}

	return Constrain(ctx, q, []Constraint{{Op: ConstraintAny, Groups: groups}})
}

// Lane returns the listing with the records of one of board's lanes alone.
func (l Listing) Lane(ctx context.Context, board *Board, lane Lane) Listing {
	l.matching = Constrain(ctx, l.matching, []Constraint{board.Constraint(lane)})

	return l
}

// OnBoard returns the listing with the records of lanes alone.
func (l Listing) OnBoard(ctx context.Context, board *Board, lanes []Lane) Listing {
	l.matching = board.On(ctx, l.matching, lanes)

	return l
}

// CountLanes returns how many records each of lanes holds, or counts limit
// of them and one more at most unless limit is 0.
func (l Listing) CountLanes(ctx context.Context, board *Board, lanes []Lane, limit int) ([]int64, error) {
	key := TableOf(l.matching.Model()) + "." + l.key
	kept := make([]*db.Query, len(lanes))
	for i, lane := range lanes {
		kept[i] = l.Lane(ctx, board, lane).matching.Reorder().Select(key)
	}

	return Counts(ctx, kept, limit)
}

// Decode returns the value of the type t that value encodes, a number also
// as its text, and whether it encodes one.
func Decode(t reflect.Type, value jsontext.Value) (reflect.Value, bool) {
	decoded := reflect.New(t)
	if json.Unmarshal(value, decoded.Interface()) == nil {
		return decoded.Elem(), true
	}
	var text string
	if json.Unmarshal(value, &text) == nil && json.Unmarshal([]byte(strings.TrimSpace(text)), decoded.Interface()) == nil {
		return decoded.Elem(), true
	}

	return reflect.Value{}, false
}
