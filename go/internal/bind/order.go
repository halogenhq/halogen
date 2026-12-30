package bind

import (
	"context"
	"slices"
	"strings"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// orderTerm is one term of a list's order, which [ordered] gives a query of any model: an expression, a subquery's
// value, the count of a relationship, a named sort, a column's values in an order of their own, or a column.
type orderTerm struct {
	sql    string
	args   []any
	sub    *db.Query
	count  string
	named  func(query rows.Rows, descending bool) rows.Rows
	column string
	values []any

	// The joins that sql or column reads.
	joins []*orderJoin

	descending bool
	// Whether a row may have no value of it.
	nullable bool
	// Where the rows without a value of sql go, when the engine would put them at the other end: nulls first or nulls
	// last.
	nulls string
}

// orderJoin is a subquery that an order reads, left joined under alias to the records whose column holds its key.
type orderJoin struct {
	sub                *db.Query
	alias, key, column string
}

func (j *orderJoin) read(terms []orderTerm) []orderTerm {
	for i := range terms {
		terms[i].joins = []*orderJoin{j}
	}

	return terms
}

// A model's builder joins no subquery, and counts in queries of their own once it joins a table, so a page ordered by
// these reads its keys first.
func joined(q *db.Query, terms []orderTerm) (*db.Query, bool) {
	var aliases []string
	for _, term := range terms {
		for _, join := range term.joins {
			if !slices.Contains(aliases, join.alias) {
				aliases = append(aliases, join.alias)
				q = q.LeftJoinSub(join.sub, join.alias, join.alias+"."+join.key, "=", join.column)
			}
		}
	}

	return q, len(aliases) > 0
}

func ordered(q rows.Rows, terms []orderTerm) rows.Rows {
	for _, term := range terms {
		direction := db.Asc
		if term.descending {
			direction = db.Desc
		}
		switch {
		case term.sql != "":
			q = q.OrderByRaw(strings.TrimSpace(term.sql+" "+direction.String()+" "+term.nulls), term.args...)
		case term.sub != nil && term.descending:
			q = q.OrderBySubDesc(term.sub)
		case term.sub != nil:
			q = q.OrderBySub(term.sub)
		case term.count != "" && term.descending:
			q = q.OrderByCountDesc(term.count)
		case term.count != "":
			q = q.OrderByCount(term.count)
		case term.named != nil:
			q = term.named(q, term.descending)
		case term.values != nil:
			q = q.InOrderOf(term.column, term.values...)
		default:
			q = q.OrderByDirection(term.column, direction)
		}
	}

	return q
}

// The terms from the other end, which only those by a column or an expression have, and not a search's ranks.
func reversed(terms []orderTerm) ([]orderTerm, bool) {
	if slices.ContainsFunc(terms, func(term orderTerm) bool {
		return term.isRank() || term.sub != nil || term.count != "" || term.named != nil || term.values != nil
	}) {
		return nil, false
	}

	return fromEnd(terms), true
}

func fromEnd(terms []orderTerm) []orderTerm {
	backward := slices.Clone(terms)
	for i, term := range terms {
		backward[i].descending = !term.descending
		switch term.nulls {
		case "nulls first":
			backward[i].nulls = "nulls last"
		case "nulls last":
			backward[i].nulls = "nulls first"
		}
	}

	return backward
}

func (t orderTerm) isRank() bool {
	return slices.ContainsFunc(t.joins, func(join *orderJoin) bool { return join.alias == rankedAlias })
}

// OrderBy orders q's records by column, a column of text that may hold
// NULL, with its nulls last in both directions on every database (D41).
func OrderBy(ctx context.Context, q rows.Rows, column string, descending bool) rows.Rows {
	return ordered(q, columnTerms(db.From(ctx).Dialect(), column, ordering{nullable: true, text: true}, descending))
}

// OrderByTitle orders q's records of model by column, which titles them, in
// the direction of OrderBy: by its value in the request's content locale
// where the panel's driver translates it, as a list sorts by it.
func OrderByTitle(ctx context.Context, q rows.Rows, model any, column string) rows.Rows {
	if len(TranslatedColumns(ctx, model, []string{column})) == 0 {
		return OrderBy(ctx, q, column, false)
	}

	return ordered(q, translationTerms(db.From(ctx).Dialect(), column, ShownContentLocale(ctx), ordering{}, false))
}

// The terms of the text that the JSON column holds in locale, which a record may lack.
func translationTerms(d db.Dialect, column, locale string, o ordering, descending bool) []orderTerm {
	o.nullable, o.text = true, true

	return sqlTerms(d, dialect.CollateJSONText(d, dialect.JSONText(d, column, locale), o.binary), o, descending)
}

// How a sort orders a column beyond its direction (D41).
type ordering struct {
	// Orders the records without a value apart from the others: first when nullsFirst, or else last.
	nullable, nullsFirst bool
	// Compares the text by code point when binary, or else alphabetically, upper and lower case together.
	text, binary bool
}

func columnTerms(d db.Dialect, column string, o ordering, descending bool) []orderTerm {
	switch {
	case o.text:
		return sqlTerms(d, dialect.Collated(d, column, o.binary), o, descending)
	case o.nullable:
		return sqlTerms(d, d.Quote(column), o, descending)
	}

	return []orderTerm{{column: column, descending: descending}}
}

// A record that relates none has no value, as one whose related record has none. The join is a left one even over a
// foreign key that is never null: no model says whether a constraint holds the key to a record, and an inner join would
// drop the records whose key points nowhere.
func relatedTerms(d db.Dialect, column RelatedColumn, o ordering, descending bool) []orderTerm {
	join := column.join()
	sql := d.Quote(join.alias + "." + relatedValue)
	if o.text {
		sql = dialect.Collate(d, sql, o.binary)
	}

	return join.read(sqlTerms(d, sql, o, descending))
}

// An engine reads its own order of the missing values from an index, so a term says where they go only when o asks for
// the other end. MySQL and MariaDB can't say it, and order by whether a value is missing first.
func sqlTerms(d db.Dialect, sql string, o ordering, descending bool) []orderTerm {
	term := orderTerm{sql: sql, descending: descending, nullable: o.nullable}
	switch {
	case !o.nullable || dialect.NullsFirst(d, descending) == o.nullsFirst:
	case !dialect.PlacesNulls(d):
		// Parenthesized for a comparison, since x = y is null reads as (x = y) is null.
		return []orderTerm{{sql: "(" + sql + " is null)", descending: o.nullsFirst}, term}
	case o.nullsFirst:
		term.nulls = "nulls first"
	default:
		term.nulls = "nulls last"
	}

	return []orderTerm{term}
}

const (
	relatedKey   = "halogen_related_key"
	relatedValue = "halogen_related_value"
)

// Its columns have names of their own, so that a raw condition on the list names only the list's columns.
func (c RelatedColumn) join() *orderJoin {
	return &orderJoin{
		sub:    c.shown().Select(relatedAlias+"."+c.Key+" as "+relatedKey, relatedAlias+"."+c.Column+" as "+relatedValue),
		alias:  c.Name(),
		key:    relatedKey,
		column: c.Owner + "." + c.ForeignKey,
	}
}

// One related record's rows stay together, since two related records may share a label, and so do the rows that show none.
func (t *Table) groupTerms(d db.Dialect, group Group, locale string, descending bool) []orderTerm {
	column := TableOf(t.Model) + "." + group.Column
	var terms []orderTerm
	if len(group.Labels) > 0 {
		values := make([]any, len(group.Labels))
		for i, label := range group.Labels {
			values[i] = label.Value
		}
		if descending {
			slices.Reverse(values)
		}
		terms = append(terms, orderTerm{column: column, values: values})
	}
	if group.Related != nil {
		join, o := group.Related.join(), t.relatedOrdering(group.Name, *group.Related)
		if group.Related.Translated {
			terms = append(terms, join.read(translationTerms(d, join.alias+"."+relatedValue, locale, o, descending))...)
		} else {
			terms = append(terms, relatedTerms(d, *group.Related, o, descending)...)
		}
		return append(terms, join.read([]orderTerm{{column: join.alias + "." + relatedKey, descending: descending, nullable: true}})...)
	}

	return append(terms, columnTerms(d, column, t.ordering(group.Column, group.Column), descending)...)
}

// A translatable column orders by its value in locale, the request's content locale, with the records without one apart.
func (t *Table) sortTerms(d db.Dialect, level schema.SortLevel, locale string, totals Totals) []orderTerm {
	if named, ok := t.NamedSorts[level.Name]; ok {
		return []orderTerm{{named: named.Order, descending: level.Descending}}
	}
	if locale != "" && slices.Contains(t.Translatable, level.Name) {
		o := ordering{nullsFirst: slices.Contains(t.NullsFirst, level.Name), binary: slices.Contains(t.Binary, level.Name)}

		return translationTerms(d, TableOf(t.Model)+"."+level.Name, locale, o, level.Descending)
	}
	if relation, ok := t.Counts[level.Name]; ok {
		return []orderTerm{{sub: totals.Values[level.Name], count: relation, descending: level.Descending}}
	}
	if total, ok := t.total(level.Name); ok {
		return t.totalTerms(d, total, totals.Related[level.Name], level.Descending)
	}
	if related, ok := t.Related[level.Name]; ok {
		if t.Cursor {
			// A cursor pages by the joined value itself, which the table's boot keeps from NULL.
			join := related.join()
			return join.read([]orderTerm{{column: join.alias + "." + relatedValue, descending: level.Descending}})
		}
		return relatedTerms(d, related, t.relatedOrdering(level.Name, related), level.Descending)
	}
	columns, ok := t.SortBy[level.Name]
	if !ok {
		columns = []string{level.Name}
	}
	var terms []orderTerm
	for _, column := range columns {
		terms = append(terms, columnTerms(d, TableOf(t.Model)+"."+column, t.ordering(level.Name, column), level.Descending)...)
	}

	return terms
}

// A cursor pages by the columns' own values, and so orders them by those alone.
func (t *Table) ordering(name, column string) ordering {
	if t.Cursor {
		return ordering{}
	}

	binary := slices.Contains(t.Binary, name)

	return ordering{
		nullable:   slices.Contains(t.Nullable, column),
		nullsFirst: slices.Contains(t.NullsFirst, name),
		text:       slices.Contains(t.Text, column) && (binary || !slices.Contains(t.Enums, column)),
		binary:     binary,
	}
}

func (t *Table) relatedOrdering(name string, related RelatedColumn) ordering {
	return ordering{
		nullable:   true,
		nullsFirst: slices.Contains(t.NullsFirst, name),
		text:       related.Text,
		binary:     slices.Contains(t.Binary, name),
	}
}
