package bind

import (
	"context"
	"fmt"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

const (
	// The most records that a page counts for its record's place, where the table's CountLimit isn't lower (D42).
	maxCounted = 10_000
	// The most keys that a page reads of a list whose order SQL only sorts by, to find its record among them.
	maxListed = 1_000
	// The most records on each side of its own that a page asks the policy about.
	maxRefused = 100
)

// How many of those records each read takes: most policies allow the first.
var neighbourReads = []int{1, 9, 90}

// Neighbours finds the records beside a page's own in the list that the page
// was opened from.
type Neighbours struct {
	Listing Listing
	Table   *Table
	// Reached is the query of the records that the user may reach, those in
	// the trash included.
	Reached rows.Rows
	// RouteKey returns the key of record in its page's URL, or "" for one
	// whose page the user may not open.
	RouteKey func(ctx context.Context, record any) (string, error)
}

// Of returns the place of the record whose key is key in the list, and the
// nearest records before and after it whose pages the user may open.
func (n Neighbours) Of(ctx context.Context, key any) (schema.RecordNavigation, error) {
	terms, ok := n.terms(db.From(ctx).Dialect())
	if !ok {
		return n.amongKeys(ctx, key)
	}

	return n.around(ctx, key, terms)
}

func (n Neighbours) countLimit() int {
	if limit := n.Table.CountLimit; limit > 0 {
		return min(limit, maxCounted)
	}

	return maxCounted
}

// The list's order by terms that SQL also compares, which a named sort's function and a search's ranks don't give.
func (n Neighbours) terms(d db.Dialect) ([]orderTerm, bool) {
	var terms []orderTerm
	for _, term := range n.Listing.order {
		switch {
		case term.named != nil || term.isRank():
			return nil, false
		case term.values != nil:
			term = orderTerm{sql: placeSQL(d, term), args: term.values}
		case term.isExpression() && slices.ContainsFunc(terms, func(before orderTerm) bool {
			return before.isExpression() && before.expression(d) == term.expression(d)
		}):
			// As the group's column, which the default sort orders by again.
			continue
		}
		terms = append(terms, term)
	}

	return terms, true
}

// The place of a column's value among the term's, as InOrderOf orders it.
func placeSQL(d db.Dialect, term orderTerm) string {
	var sql strings.Builder
	sql.WriteString("case")
	for i := range term.values {
		sql.WriteString(" when " + d.Quote(term.column) + " = ? then " + strconv.Itoa(i))
	}
	sql.WriteString(" else " + strconv.Itoa(len(term.values)) + " end")

	return sql.String()
}

// SQL compares the records with the page's own, whose values each condition reads for itself, so that the neighbours of
// a record that left the list, as an approved comment leaves the pending ones, are still found where it was.
func (n Neighbours) around(ctx context.Context, key any, terms []orderTerm) (schema.RecordNavigation, error) {
	own := n.Reached.Where(n.Listing.key, "=", key)
	values, err := n.ownValues(ctx, own, terms)
	if err != nil {
		return schema.RecordNavigation{}, err
	}
	d := db.From(ctx).Dialect()
	before, after := n.past(d, fromEnd(terms), values), n.past(d, terms, values)

	counted := []*db.Query{n.keys(n.Listing.matching, nil), n.keys(n.Listing.matching.Where(n.Listing.key, "=", key), nil)}
	for _, side := range before {
		counted = append(counted, n.keys(side.rows, terms))
	}
	limit := n.countLimit()
	counts, err := Counts(ctx, counted, limit)
	if err != nil {
		return schema.RecordNavigation{}, err
	}
	navigation := schema.RecordNavigation{Total: within(counts[0], limit)}
	if counts[1] > 0 {
		position := int64(1)
		for _, count := range counts[2:] {
			position += count
		}
		navigation.Position = within(position, limit)
	}
	if navigation.Previous, err = n.nearest(ctx, n.readers(before, terms)); err != nil {
		return schema.RecordNavigation{}, err
	}
	navigation.Next, err = n.nearest(ctx, n.readers(after, terms))

	return navigation, err
}

func (n Neighbours) amongKeys(ctx context.Context, key any) (schema.RecordNavigation, error) {
	keys, err := n.Listing.Keys(ctx, maxListed+1)
	if err != nil {
		return schema.RecordNavigation{}, err
	}
	limit := min(n.countLimit(), maxListed)
	navigation := schema.RecordNavigation{Total: within(int64(len(keys)), limit)}
	own := fmt.Sprint(key)
	at := slices.IndexFunc(keys, func(listed any) bool { return fmt.Sprint(listed) == own })
	if at < 0 {
		return navigation, nil
	}
	navigation.Position = within(int64(at)+1, limit)
	before := slices.Clone(keys[:at])
	slices.Reverse(before)
	if navigation.Previous, err = n.nearest(ctx, []keyReader{listedKeys(before)}); err != nil {
		return schema.RecordNavigation{}, err
	}
	navigation.Next, err = n.nearest(ctx, []keyReader{listedKeys(keys[at+1:])})

	return navigation, err
}

func within(count int64, limit int) *int64 {
	if count > int64(limit) {
		return nil
	}

	return &count
}

// An ownValue is what the page's record holds of a term: no value, the query that reads it where it is compared, in the
// column's own type and precision, or a relationship's count.
type ownValue struct {
	isNull bool
	sub    *db.Query
	count  int
}

func (n Neighbours) ownValues(ctx context.Context, own rows.Rows, terms []orderTerm) ([]ownValue, error) {
	d := db.From(ctx).Dialect()
	values := make([]ownValue, len(terms))
	var nullable []int
	var without []*db.Query
	for i, term := range terms {
		switch {
		case term.sub != nil:
			values[i].sub = own.Select().SelectSub(term.sub, "own_value")
		case term.count != "":
			count, err := n.ownCount(ctx, own, term.count)
			if err != nil {
				return nil, err
			}
			values[i].count = count
		default:
			values[i].sub, _ = joined(own.Select().SelectRaw(term.expression(d), term.args...), terms[i:i+1])
		}
		if term.nullable {
			nullable = append(nullable, i)
			without = append(without, n.keys(own.WhereRaw(term.expression(d)+" is null"), terms[i:i+1]))
		}
	}
	counts, err := Counts(ctx, without, 1)
	if err != nil {
		return nil, err
	}
	for i, count := range counts {
		values[nullable[i]].isNull = count > 0
	}

	return values, nil
}

func (n Neighbours) ownCount(ctx context.Context, own rows.Rows, relation string) (int, error) {
	at := slices.IndexFunc(n.Table.Aggregates, func(a Aggregate) bool { return a.Fn == "count" && a.Relation.Name == relation })
	record, err := own.WithCount(relation).First(ctx)
	if err != nil {
		return 0, err
	}
	count := reflect.Indirect(reflect.ValueOf(record).Elem().FieldByIndex(n.Table.Aggregates[at].Field.Index))
	if count.CanUint() {
		return int(count.Uint()), nil
	}

	return int(count.Int()), nil
}

func (t orderTerm) isExpression() bool {
	return t.sub == nil && t.count == ""
}

func (t orderTerm) expression(d db.Dialect) string {
	if t.sql != "" {
		return t.sql
	}

	return d.Quote(t.column)
}

func (t orderTerm) hasNullsFirst(d db.Dialect) bool {
	return t.nulls == "nulls first" || t.nulls == "" && dialect.NullsFirst(d, t.descending)
}

// The operator that compares the page's own value with a record's, for each that compares a record's with it.
var flipped = map[string]string{"=": "=", "<": ">", ">": "<"}

func (t orderTerm) compared(d db.Dialect, q rows.Rows, operator string, own ownValue) rows.Rows {
	switch {
	case own.isNull:
		return q.WhereRaw(t.expression(d) + " is null")
	case t.sub != nil:
		return q.WhereSub(own.sub, flipped[operator], t.sub)
	case t.count != "":
		return q.HasCount(t.count, operator, own.count)
	}

	return q.WhereSub(own.sub, flipped[operator], db.Raw(t.expression(d), t.args...))
}

// Records of the list on one side of the page's own, in the order of terms, the nearest first.
type neighbourSide struct {
	rows  rows.Rows
	terms []orderTerm
}

// The records past the page's own in the order of terms: those that share its values down to a term and come after it
// there, for each term from the last. One condition for them all would be an OR, from which no engine reads a range of
// an index.
func (n Neighbours) past(d db.Dialect, terms []orderTerm, own []ownValue) []neighbourSide {
	var sides []neighbourSide
	for i, term := range slices.Backward(terms) {
		alike := n.Listing.matching
		for j, shared := range terms[:i] {
			alike = shared.compared(d, alike, "=", own[j])
		}
		// A NULL is left out of these, and an order that names its place reads no index.
		from := slices.Clone(terms[i:])
		from[0].nulls = ""
		switch {
		case !own[i].isNull:
			operator := ">"
			if term.descending {
				operator = "<"
			}
			sides = append(sides, neighbourSide{term.compared(d, alike, operator, own[i]), from})
			if term.nullable && !term.hasNullsFirst(d) {
				sides = append(sides, neighbourSide{alike.WhereRaw(term.expression(d) + " is null"), terms[i+1:]})
			}
		case term.hasNullsFirst(d):
			sides = append(sides, neighbourSide{alike.WhereRaw(term.expression(d) + " is not null"), from})
		}
	}

	return sides
}

// The keys of the records of q, whose conditions may read what any of terms joins.
func (n Neighbours) keys(q rows.Rows, terms []orderTerm) *db.Query {
	keys, _ := joined(q.Select(TableOf(q.Model())+"."+n.Listing.key), terms)

	return keys
}

// A keyReader returns limit keys at most, after the first offset of them.
type keyReader func(ctx context.Context, offset, limit int) ([]any, error)

func (n Neighbours) readers(sides []neighbourSide, terms []orderTerm) []keyReader {
	readers := make([]keyReader, len(sides))
	for i, side := range sides {
		readers[i] = func(ctx context.Context, offset, limit int) ([]any, error) {
			window := ordered(side.rows, side.terms).Offset(offset).Limit(limit)
			return pluckKeys(ctx, n.keys(window, terms), TableOf(window.Model())+"."+n.Listing.key)
		}
	}

	return readers
}

func listedKeys(keys []any) keyReader {
	return func(_ context.Context, offset, limit int) ([]any, error) {
		offset = min(offset, len(keys))
		return keys[offset:min(offset+limit, len(keys))], nil
	}
}

func (n Neighbours) nearest(ctx context.Context, readers []keyReader) (*string, error) {
	refused := 0
	for _, read := range readers {
		offset := 0
		for _, limit := range neighbourReads {
			keys, err := read(ctx, offset, limit)
			if err != nil {
				return nil, err
			}
			key, err := n.opened(ctx, keys)
			if err != nil || key != nil {
				return key, err
			}
			refused += len(keys)
			if refused >= maxRefused {
				return nil, nil
			}
			if len(keys) < limit {
				break
			}
			offset += limit
		}
	}

	return nil, nil
}

// The route key of the first record of keys whose page the user may open.
func (n Neighbours) opened(ctx context.Context, keys []any) (*string, error) {
	if len(keys) == 0 {
		return nil, nil
	}
	records, err := n.Reached.WhereIn(n.Listing.key, keys).InOrderOf(n.Listing.key, keys...).Get(ctx)
	if err != nil {
		return nil, err
	}
	for _, record := range records {
		if key, err := n.RouteKey(ctx, record); err != nil || key != "" {
			return &key, err
		}
	}

	return nil, nil
}
