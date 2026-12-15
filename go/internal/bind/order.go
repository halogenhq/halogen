package bind

import (
	"context"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/schema"
)

// orderTerm is one term of a list's order, which [ordered] gives a query of any model: an expression, a subquery's
// value, the count of a relationship, a named sort, a column's values in an order of their own, or a column.
type orderTerm struct {
	sql    string
	sub    *db.Query
	count  string
	named  func(query any, descending bool) any
	column string
	values []any

	descending bool
}

func ordered[M any](b *model.Builder[M], terms []orderTerm) *model.Builder[M] {
	for _, term := range terms {
		direction := db.Asc
		if term.descending {
			direction = db.Desc
		}
		switch {
		case term.sql != "":
			b = b.OrderByRaw(term.sql + " " + direction.String())
		case term.sub != nil && term.descending:
			b = b.OrderBySubDesc(term.sub)
		case term.sub != nil:
			b = b.OrderBySub(term.sub)
		case term.count != "" && term.descending:
			b = b.OrderByCountDesc(term.count)
		case term.count != "":
			b = b.OrderByCount(term.count)
		case term.named != nil:
			b = term.named(b, term.descending).(*model.Builder[M])
		case term.values != nil:
			b = b.InOrderOf(term.column, term.values...)
		default:
			b = b.OrderByDirection(term.column, direction)
		}
	}

	return b
}

// OrderBy orders b's records by column, a column of text that may hold
// NULL, with its nulls last in both directions on every database (D41).
func OrderBy[M any](ctx context.Context, b *model.Builder[M], column string, descending bool) *model.Builder[M] {
	return ordered(b, columnTerms(db.From(ctx).Dialect(), column, ordering{nullable: true, text: true}, descending))
}

// How a sort orders a column beyond its direction (D41).
type ordering struct {
	// Orders the records without a value apart from the others: first when nullsFirst, or else last.
	nullable, nullsFirst bool
	// Compares the text by code point when binary, or else alphabetically, upper and lower case together.
	text, binary bool
}

func columnTerms(d db.Dialect, column string, o ordering, descending bool) []orderTerm {
	var terms []orderTerm
	if o.nullable {
		terms = append(terms, orderTerm{sql: dialect.NullsKey(d, column, o.nullsFirst)})
	}
	if o.text {
		return append(terms, orderTerm{sql: dialect.Collated(d, column, o.binary), descending: descending})
	}

	return append(terms, orderTerm{column: column, descending: descending})
}

// The records that relate none, or one without a value, are last in both directions unless o puts them first.
func relatedTerms(d db.Dialect, column RelatedColumn, o ordering, descending bool) []orderTerm {
	terms := []orderTerm{{sub: column.held(), descending: !o.nullsFirst}}
	if o.text {
		return append(terms, orderTerm{sql: dialect.Collate(d, column.valueSQL(d), o.binary), descending: descending})
	}

	return append(terms, orderTerm{sub: column.value(), descending: descending})
}

func (c RelatedColumn) value() *db.Query {
	return db.Table(c.Table+" as "+relatedAlias).
		Select(relatedAlias+"."+c.Column).
		WhereColumn(relatedAlias+"."+c.Key, "=", c.Owner+"."+c.ForeignKey)
}

// A sort collates it.
func (c RelatedColumn) valueSQL(d db.Dialect) string {
	return "(select " + d.Quote(relatedAlias+"."+c.Column) + " from " + d.Quote(c.Table+" as "+relatedAlias) + " where " + c.where(d) + ")"
}

func (c RelatedColumn) held() *db.Query {
	return db.Table(c.Table+" as "+relatedAlias).
		SelectRaw("count(*)").
		WhereColumn(relatedAlias+"."+c.Key, "=", c.Owner+"."+c.ForeignKey).
		WhereNotNull(relatedAlias + "." + c.Column)
}

// One related record's rows stay together, since two related records may share a label.
func (t *Table) groupTerms(d db.Dialect, group Group, descending bool) []orderTerm {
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
		terms = append(terms, relatedTerms(d, *group.Related, t.relatedOrdering(group.Name, *group.Related), descending)...)
		return append(terms, orderTerm{column: column, descending: descending})
	}

	return append(terms, columnTerms(d, column, t.ordering(group.Column, group.Column), descending)...)
}

func (t *Table) sortTerms(d db.Dialect, level schema.SortLevel, filtered map[string]*db.Query) []orderTerm {
	if named, ok := t.NamedSorts[level.Name]; ok {
		return []orderTerm{{named: named.Order, descending: level.Descending}}
	}
	if relation, ok := t.Counts[level.Name]; ok {
		return []orderTerm{{sub: filtered[level.Name], count: relation, descending: level.Descending}}
	}
	if related, ok := t.Related[level.Name]; ok {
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

	return ordering{
		nullable:   slices.Contains(t.Nullable, column),
		nullsFirst: slices.Contains(t.NullsFirst, name),
		text:       slices.Contains(t.Text, column),
		binary:     slices.Contains(t.Binary, name),
	}
}

func (t *Table) relatedOrdering(name string, related RelatedColumn) ordering {
	return ordering{
		nullsFirst: slices.Contains(t.NullsFirst, name),
		text:       related.Text,
		binary:     slices.Contains(t.Binary, name),
	}
}
