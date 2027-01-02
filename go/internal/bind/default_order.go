package bind

import (
	"context"
	"slices"
	"strings"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/schema"
)

// DefaultOrder is the order that a list opens in, which halogen:doctor
// compares with the indexes of its table.
type DefaultOrder struct {
	dialect db.Dialect
	key     string
	// The columns that the default tab and the filters' defaults compare with a value.
	equal []string
	// The columns that the list keeps to NULL, such as that of a soft delete.
	null []string
	// The order, with the key last.
	terms   []orderPart
	indexes []orderIndex
}

// orderPart is a term of an order or a part of an index: a column or an expression, as [comparable] writes it.
type orderPart struct {
	sql                    string
	descending, nullsFirst bool
}

type orderIndex struct {
	name   string
	unique bool
	// The condition on the rows that a partial index holds.
	predicate string
	parts     []orderPart
}

// DefaultOrder returns the order that the list opens in, whose records
// have key and whose deletedAt, unless it is "", is NULL outside the trash,
// with the indexes that the table has in the database on ctx. It returns
// nil for an order that no index can hold: the key's own, or one by a
// relationship's column, a total, a group's labels or a function.
func (t *Table) DefaultOrder(ctx context.Context, key, deletedAt string) (*DefaultOrder, error) {
	connection := db.From(ctx)
	order := t.defaultOrder(connection.Dialect(), key, deletedAt)
	if order == nil {
		return nil, nil
	}
	query := ParseQuery("", t)
	var constraints []Constraint
	for _, filter := range t.Filters {
		if value, ok := query.Filters[filter.Name]; ok {
			filtered, err := filter.Constrain(ctx, value)
			if err != nil {
				return nil, err
			}
			constraints = append(constraints, filtered...)
		}
	}
	if tab, ok := t.OpenTab(""); ok {
		constraints = append(constraints, tab.Constraints...)
	}
	for _, constraint := range constraints {
		switch constraint.Op {
		case ConstraintEq:
			order.equal = append(order.equal, constraint.Column)
		case ConstraintNull:
			order.null = append(order.null, constraint.Column)
		}
	}
	var err error
	order.indexes, err = orderIndexes(ctx, connection, TableOf(t.Model))

	return order, err
}

func (t *Table) defaultOrder(d db.Dialect, key, deletedAt string) *DefaultOrder {
	query := ParseQuery("", t)
	// The order alone: a search and a page change nothing of it.
	terms := t.order(d, schema.TableQuery{Sort: query.Sort, Group: query.Group}, key, Totals{})
	order := &DefaultOrder{dialect: d, key: key}
	if deletedAt != "" {
		order.null = []string{deletedAt}
	}
	table := strings.ToLower(TableOf(t.Model)) + "."
	for _, term := range terms {
		sql := comparable(term.sql + term.column)
		if len(term.joins) > 0 || term.sub != nil || term.count != "" || term.named != nil || term.values != nil {
			return nil
		}
		part := newOrderPart(d, strings.Replace(sql, table, "", 1), term.descending)
		if term.nulls != "" {
			part.nullsFirst = term.nulls == "nulls first"
		}
		if !slices.ContainsFunc(order.terms, func(ordered orderPart) bool { return ordered.sql == part.sql }) {
			order.terms = append(order.terms, part)
		}
	}
	if order.terms[0].sql == key {
		return nil
	}

	return order
}

// newOrderPart returns sql in a direction, with its NULLs where d puts them.
func newOrderPart(d db.Dialect, sql string, descending bool) orderPart {
	return orderPart{sql: comparable(sql), descending: descending, nullsFirst: dialect.NullsFirst(d, descending)}
}

func (p orderPart) reversed() orderPart {
	return orderPart{sql: p.sql, descending: !p.descending, nullsFirst: !p.nullsFirst}
}

func (p orderPart) isExpression() bool { return strings.Contains(p.sql, " ") }

var comparableSQL = strings.NewReplacer(`"`, "", "`", "", "(", "", ")", "")

// Two spellings of one column or expression compare in lower case, without quotes and parentheses, which the engines'
// catalogs write in their own way.
func comparable(sql string) string {
	return strings.ToLower(strings.TrimSpace(comparableSQL.Replace(sql)))
}

// spelled returns an expression that comparable read, as a migration writes it.
func spelled(sql string) string {
	if text, rest, ok := strings.Cut(sql, " using utf8mb4 "); ok {
		return "convert(" + strings.TrimPrefix(text, "convert") + " using utf8mb4) " + rest
	}

	return strings.Replace(sql, " collate c", ` collate "C"`, 1)
}

// MissingIndex returns the columns of the index that would hold the order
// for a list whose every query compares the scope columns with one value,
// such as "publication_id, stage, published_at desc, id desc". It returns
// "" when an index holds it already, and when the engine has no such index:
// MariaDB indexes no expression, and SQLite holds the rows without a value
// at one end.
func (o *DefaultOrder) MissingIndex(scope []string) string {
	if o == nil || slices.ContainsFunc(o.indexes, func(index orderIndex) bool { return o.reads(index, scope) }) {
		return ""
	}
	parts := slices.Clone(scope)
	for i, term := range o.terms {
		sql := spelled(term.sql)
		if term.isExpression() {
			if o.dialect == db.MariaDB {
				return ""
			}
			sql = "(" + sql + ")"
		}
		if term.descending {
			sql += " desc"
		}
		if term.nullsFirst != dialect.NullsFirst(o.dialect, term.descending) {
			switch {
			case o.dialect == db.SQLite && i > 0:
				return ""
			case o.dialect == db.Postgres && term.nullsFirst:
				sql += " nulls first"
			case o.dialect == db.Postgres:
				sql += " nulls last"
			}
		}
		parts = append(parts, sql)
	}

	return strings.Join(parts, ", ")
}

// An index holds the order when it has the order's terms one after the other, forward or backward, behind the columns
// that every query of the list compares with one value, those of scope among them.
func (o *DefaultOrder) reads(index orderIndex, scope []string) bool {
	if column, ok := strings.CutSuffix(index.predicate, " is null"); index.predicate != "" && (!ok || !slices.Contains(o.null, column)) {
		return false
	}
	lead := 0
	for lead < len(index.parts) {
		column := index.parts[lead].sql
		// PostgreSQL doesn't take an index's rows of one NULL as rows in the order of its next column.
		isNull := o.dialect != db.Postgres && slices.Contains(o.null, column)
		if !slices.Contains(scope, column) && !slices.Contains(o.equal, column) && !isNull {
			break
		}
		lead++
	}
	for _, column := range scope {
		if !holdsColumn(index.parts[:lead], column) {
			return false
		}
	}
	rest := slices.Clone(index.parts[lead:])
	// Every index of InnoDB and SQLite ends in the key.
	if o.dialect != db.Postgres && !holdsColumn(rest, o.key) {
		rest = append(rest, newOrderPart(o.dialect, o.key, false))
	}
	terms := o.terms
	// A unique index leaves no ties for the key to break.
	if index.unique && len(rest) < len(terms) {
		terms = terms[:len(terms)-1]
	}
	if len(rest) < len(terms) {
		return false
	}
	forward, backward := true, true
	for i, term := range terms {
		forward = forward && o.holds(rest[i], term, i)
		backward = backward && o.holds(rest[i], term.reversed(), i)
	}

	return forward || backward
}

// SQLite's catalog names no expression, and it reads the first term's rows without a value from either end of an index.
func (o *DefaultOrder) holds(part, term orderPart, at int) bool {
	if o.dialect == db.SQLite && part.descending == term.descending {
		return (part.sql == term.sql && (at == 0 || part.nullsFirst == term.nullsFirst)) || (part.sql == "" && term.isExpression())
	}

	return part == term
}

func holdsColumn(parts []orderPart, column string) bool {
	return slices.ContainsFunc(parts, func(part orderPart) bool { return part.sql == column })
}

// Laravel Go's schema inspection leaves out the direction of an index's parts, and its expressions.
func orderIndexes(ctx context.Context, connection *db.DB, table string) ([]orderIndex, error) {
	var query string
	switch connection.Dialect() {
	case db.Postgres:
		table = db.Postgres.Quote(table)
		query = `select ic.relname::text as name, i.indisunique::int as is_unique,
coalesce(pg_get_expr(i.indpred, i.indrelid), '') as predicate,
coalesce(a.attname::text, pg_get_indexdef(i.indexrelid, k.n, true))
|| case when exists (select 1 from pg_collation c where c.oid = i.indcollation[k.n - 1]
and c.oid is distinct from a.attcollation and c.collname = 'C') then ' collate c' else '' end as part,
coalesce(pg_index_column_has_property(i.indexrelid, k.n, 'desc'), false)::int as descending,
coalesce(pg_index_column_has_property(i.indexrelid, k.n, 'nulls_first'), false)::int as nulls_first
from pg_index i join pg_class ic on ic.oid = i.indexrelid
cross join lateral generate_series(1, i.indnkeyatts::int) as k(n)
left join pg_attribute a on a.attrelid = i.indrelid and a.attnum = i.indkey[k.n - 1]
where i.indrelid = to_regclass(?) and i.indisvalid order by 1, k.n`
	case db.SQLite:
		query = `select l.name as name, l."unique" as is_unique, case when l.partial then (select lower(sql) from sqlite_master
where type = 'index' and name = l.name) else '' end as predicate,
coalesce(x.name, '') || case upper(x.coll) when 'NOCASE' then ' collate nocase' else '' end as part,
x."desc" as descending, 1 - x."desc" as nulls_first
from pragma_index_list(?) l, pragma_index_xinfo(l.name) x where x.key = 1 order by l.name, x.seqno`
	default:
		part := "concat(column_name, if(sub_part is null, '', ' prefix'))"
		if connection.Dialect() == db.MySQL {
			part = "coalesce(" + part + ", expression)"
		}
		query = `select index_name as name, (non_unique = 0) as is_unique, '' as predicate, cast(` + part + ` as char) as part,
(collation <=> 'D') as descending, (collation <=> 'A') as nulls_first
from information_schema.statistics where table_schema = database() and table_name = ? order by index_name, seq_in_index`
	}
	rows, err := connection.Select[struct {
		Name       string
		IsUnique   int
		Predicate  string
		Part       string
		Descending int
		NullsFirst int
	}](ctx, query, table)
	if err != nil {
		return nil, err
	}
	var indexes []orderIndex
	for _, row := range rows {
		if len(indexes) == 0 || indexes[len(indexes)-1].name != row.Name {
			predicate := row.Predicate
			if at := strings.LastIndex(predicate, "where "); at >= 0 {
				predicate = predicate[at+len("where "):]
			}
			indexes = append(indexes, orderIndex{name: row.Name, unique: row.IsUnique != 0, predicate: comparable(predicate)})
		}
		last := &indexes[len(indexes)-1]
		last.parts = append(last.parts, orderPart{sql: comparable(row.Part), descending: row.Descending != 0, nullsFirst: row.NullsFirst != 0})
	}

	return indexes, nil
}
