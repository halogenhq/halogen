package bind

import (
	"reflect"
	"slices"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/rows"
)

// Aggregate describes a relationship calculation and its destination field.
type Aggregate struct {
	Fn, Column string
	Relation   Relation
	Field      Field
	// Related is the model of the relationship's records, nil for a count
	// and an exists.
	Related rows.Model

	reach RelatedColumn
}

// AggregateOf returns the calculation fn, such as sum, over the records that
// relation relates to each of the probe's records: of the column that column
// names, or of the records themselves for a count and an exists.
func (p *Probe) AggregateOf(relation Relation, fn string, column RelatedColumns) (Aggregate, error) {
	a := Aggregate{Fn: fn, Column: column.Name(), Relation: relation, Related: column.Rows}
	var err error
	if fn == "count" {
		a.Field, err = p.Count(relation)
	} else {
		a.Field, err = p.Aggregate(relation, fn, a.Column)
	}
	if err != nil {
		return Aggregate{}, err
	}
	a.reach, err = p.RelatedColumnOf(relation, a.Column)

	return a, err
}

// Rows returns the records that the calculation is over, nil for a count and
// an exists. The framework queries no element that holds its join row.
func (a Aggregate) Rows() *db.Query {
	switch {
	case a.Related == nil:
		return nil
	case HoldsJoinRow(a.Relation.Related):
		return db.Table(TableOf(RecordOf(a.Relation.Related)))
	}

	return a.Related.Scoped(a.Related.Query(), a.Relation.Scope).Select().Reorder()
}

// Of returns the calculation over related, rows of the related model, for the
// record of the list's query that it is a subquery of.
func (a Aggregate) Of(d db.Dialect, related *db.Query) *db.Query {
	q, owner := a.reach.reached(d, db.TableSub(related, relatedAlias))

	return q.WhereColumn(owner, "=", a.reach.Owner+"."+a.reach.ForeignKey).SelectRaw(a.sql(d))
}

func (a Aggregate) sql(d db.Dialect) string {
	switch a.Fn {
	case "count":
		return "count(*)"
	case "exists":
		return "count(*) > 0"
	case "sum":
		return "coalesce(sum(" + d.Quote(relatedAlias+"."+a.Column) + "), 0)"
	}

	return a.Fn + "(" + d.Quote(relatedAlias+"."+a.Column) + ")"
}

// Totals are the queries of a list's calculations.
type Totals struct {
	// Values are the subqueries of the calculations that the framework can't
	// keep to the records that the list counts, by their columns.
	Values map[string]*db.Query
	// Related are the related rows of the calculations that the list sorts
	// by, by their columns.
	Related map[string]*db.Query
}

// The calculation of every record at once, which a sort by it reads anyway. A record that relates none has no row.
func (a Aggregate) join(d db.Dialect, related *db.Query) *orderJoin {
	join := &orderJoin{alias: a.Field.Column, key: relatedKey, column: a.reach.Owner + "." + a.reach.ForeignKey}
	if related != nil {
		q, owner := a.reach.reached(d, db.TableSub(related, relatedAlias))
		join.sub = q.Select(owner + " as " + relatedKey).SelectRaw(a.sql(d) + " as " + relatedValue).GroupBy(owner)
	}

	return join
}

func (t *Table) total(name string) (Aggregate, bool) {
	at := slices.IndexFunc(t.Aggregates, func(a Aggregate) bool { return a.Field.Column == name && a.Fn != "count" })
	if at < 0 {
		return Aggregate{}, false
	}

	return t.Aggregates[at], true
}

func (t *Table) totalTerms(d db.Dialect, a Aggregate, related *db.Query, descending bool) []orderTerm {
	name := a.Field.Column
	join := a.join(d, related)
	sql := d.Quote(join.alias + "." + relatedValue)
	if a.Fn == "sum" {
		return join.read(sqlTerms(d, "coalesce("+sql+", 0)", ordering{}, descending))
	}
	o := ordering{nullable: true, nullsFirst: slices.Contains(t.NullsFirst, name), text: ValueType(a.Field.Type).Kind() == reflect.String, binary: slices.Contains(t.Binary, name)}
	if o.text {
		sql = dialect.Collate(d, sql, o.binary)
	}

	return join.read(sqlTerms(d, sql, o, descending))
}
