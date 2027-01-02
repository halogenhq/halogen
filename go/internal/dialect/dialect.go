// Package dialect writes the SQL that differs between the database engines
// that Laravel Go's drivers speak: PostgreSQL, MySQL, MariaDB and SQLite.
// Halogen names no driver, so each function takes the dialect of the
// connection that runs the query, as db.From(ctx).Dialect() gives it (D41).
package dialect

import (
	"context"
	"encoding/json"
	"fmt"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/schema"
)

// Now returns the time in UTC at the precision that ctx's connection stores, so
// that a time reads back as it was written.
func Now(ctx context.Context) time.Time {
	return date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())
}

// Not a backslash, which MySQL's string literals read as an escape of their own, so one clause runs on every engine.
const likeEscape = "!"

// Pattern returns the like pattern of text that contains term, with the
// term's wildcards escaped so that they match only themselves, until
// Laravel Go's WhereLike escapes them (LG9).
func Pattern(term string) string {
	return "%" + Escaped(term) + "%"
}

// Escaped returns term with its like wildcards escaped, so that they match
// only themselves in a pattern.
func Escaped(term string) string {
	return strings.NewReplacer(likeEscape, likeEscape+likeEscape, "%", likeEscape+"%", "_", likeEscape+"_").Replace(term)
}

// Like returns the condition that column matches pattern, whose wildcards
// [Escaped] escaped, whatever the case of its letters, or with negated that
// it doesn't: ilike on PostgreSQL, and like on the engines whose collations
// fold case already, ASCII letters alone on SQLite. A NULL matches neither.
func Like(d db.Dialect, column, pattern string, negated bool) (string, any) {
	not := ""
	if negated {
		not = "not "
	}
	if d == db.Postgres {
		return "cast(" + d.Quote(column) + " as text) " + not + "ilike ? escape '" + likeEscape + "'", pattern
	}

	return d.Quote(column) + " " + not + "like ? escape '" + likeEscape + "'", pattern
}

// Whole returns the condition that compares column, an integer of any width,
// with the int64 that it binds: PostgreSQL would read the value as the
// column's own type, which a narrower column's can't hold.
func Whole(d db.Dialect, column, operator string) string {
	value := "?"
	if d == db.Postgres {
		value = "cast(? as bigint)"
	}

	return d.Quote(column) + " " + operator + " " + value
}

// UnsignedWhole returns the condition that compares column with the whole
// number past an int64's that it binds as text, and false for an engine whose
// integers are all signed.
func UnsignedWhole(d db.Dialect, column, operator string) (string, bool) {
	if d == db.Postgres || d == db.SQLite {
		return "", false
	}

	return d.Quote(column) + " " + operator + " cast(? as unsigned)", true
}

// Contains returns the condition that column contains term, with the value
// that it binds. Folded, it ignores case and accents, so that "pho" finds
// "Phở": unaccent and ilike on PostgreSQL, whose unaccent extension the
// database installs, and the accent- and case-insensitive collation of
// MySQL and MariaDB. SQLite's like folds the case of ASCII letters alone
// until Laravel Go folds the others (LG9). Exact, it tells case and
// accents apart, as for paths and codes, and reads a column that isn't text
// as its text.
func Contains(d db.Dialect, column, term string, folded bool) (string, any) {
	return Matches(d, column, term, folded, Within)
}

// Matches returns the condition that column holds term at place, as Contains
// compares them.
func Matches(d db.Dialect, column, term string, folded bool, place Place) (string, any) {
	text := d.Quote(column)
	if d == db.Postgres {
		text = "cast(" + text + " as text)"
	}

	return MatchesText(d, text, term, folded, place)
}

// Trigram returns the condition that column holds term at place as Matches
// does, but that a folded match on PostgreSQL reads through
// immutable_unaccent(column), unaccent marked immutable, which a gin_trgm_ops
// index of pg_trgm can hold where unaccent can't be indexed. The host's
// migration creates the function and the index.
func Trigram(d db.Dialect, column, term string, folded bool, place Place) (string, any) {
	if d != db.Postgres || !folded {
		return Matches(d, column, term, folded, place)
	}

	return "immutable_unaccent(" + d.Quote(column) + ") ilike immutable_unaccent(?) escape '" + likeEscape + "'", place.pattern(term)
}

// NullsFirst reports whether d's own order puts the rows without a value
// before the others: PostgreSQL's going down, and the other engines' going
// up, as their indexes hold them.
func NullsFirst(d db.Dialect, descending bool) bool {
	return descending == (d == db.Postgres)
}

// PlacesNulls reports whether an order by of d says where the rows without a
// value go, with nulls first or nulls last, which MySQL and MariaDB can't,
// until Laravel Go places them itself (LG8).
func PlacesNulls(d db.Dialect) bool {
	return d == db.Postgres || d == db.SQLite
}

// Collated returns column, quoted, as a sort compares its text: by code
// point when binary, which tells case apart and puts upper case first, or
// else alphabetically with upper and lower case together. Binary is "C" on
// PostgreSQL and utf8mb4_bin on MySQL and MariaDB, where the database's own
// collation folds case, and SQLite's own BINARY. Case-insensitive is the
// database's own collation, which a UTF-8 database orders by language, and
// NOCASE on SQLite, which folds the case of ASCII letters alone.
func Collated(d db.Dialect, column string, binary bool) string {
	return Collate(d, d.Quote(column), binary)
}

// Collate returns sql, an expression of text such as a subquery of a
// related record's column, as Collated compares a column's.
func Collate(d db.Dialect, sql string, binary bool) string {
	switch {
	case binary && d == db.Postgres:
		return sql + ` collate "C"`
	case binary && (d == db.MySQL || d == db.MariaDB):
		return converted(sql) + " collate utf8mb4_bin"
	case !binary && d == db.SQLite:
		return sql + " collate nocase"
	}

	return sql
}

// MySQL and MariaDB refuse a collation of utf8mb4 on a column of another
// character set, such as latin1.
func converted(sql string) string {
	return "convert(" + sql + " using utf8mb4)"
}

// JSONText returns the SQL of the text that column, a JSON column quoted for
// d, holds under locale, as each engine's manual words a member's text: ->>
// on PostgreSQL, json_extract on SQLite, and json_unquote(json_extract(..))
// on MySQL and MariaDB, where a JSON null would read as the text null
// without the json_type check. A missing key or a null is NULL. locale is
// one of the panel's content locales, a BCP 47 tag of letters, digits and
// dashes, which the panel checked as it booted.
func JSONText(d db.Dialect, column, locale string) string {
	quoted := d.Quote(column)
	switch d {
	case db.Postgres:
		return "(" + quoted + " ->> '" + locale + "')"
	case db.MySQL, db.MariaDB:
		value := "json_extract(" + quoted + `, '$."` + locale + `"')`
		return "(case when json_type(" + value + ") <> 'NULL' then json_unquote(" + value + ") end)"
	}

	return "json_extract(" + quoted + `, '$."` + locale + `"')`
}

// ArrayHolds returns a condition, with its one argument, that column, a JSON
// array of objects, holds one whose member is value: containment on
// PostgreSQL, MySQL and MariaDB, and json_each on SQLite, whose json_extract
// reads each item. member is a fixed name of letters.
func ArrayHolds(d db.Dialect, column, member, value string) (string, any) {
	quoted := d.Quote(column)
	contained, _ := json.Marshal([]map[string]string{{member: value}})
	switch d {
	case db.Postgres:
		return "(" + quoted + ")::jsonb @> ?::jsonb", string(contained)
	case db.MySQL, db.MariaDB:
		return "json_contains(" + quoted + ", ?)", string(contained)
	}

	return "exists (select 1 from json_each(" + quoted + ") where json_extract(json_each.value, '$." + member + "') = ?)", value
}

// CollateJSONText returns sql, the text of a JSON column's member that
// JSONText reads, as Collate compares a column's. MySQL's and MariaDB's JSON
// functions return their text in utf8mb4_bin, which tells case apart, so
// alphabetical order names their case- and accent-insensitive collation
// where a column would keep its own.
func CollateJSONText(d db.Dialect, sql string, binary bool) string {
	switch {
	case !binary && d == db.MySQL:
		return sql + " collate utf8mb4_0900_ai_ci"
	case !binary && d == db.MariaDB:
		return sql + " collate utf8mb4_uca1400_ai_ci"
	}

	return Collate(d, sql, binary)
}

// ContainsText returns the condition that sql, an expression of text such
// as JSONText's, contains term, as Contains matches a column's.
func ContainsText(d db.Dialect, sql, term string, folded bool) (string, any) {
	return MatchesText(d, sql, term, folded, Within)
}

// Place is where a text holds a term.
type Place int

// The places that a search ranks a text by.
const (
	Within Place = iota
	AtStart
	Entirely
)

func (p Place) pattern(term string) string {
	pattern := Escaped(term)
	if p == Within {
		pattern = "%" + pattern
	}
	if p != Entirely {
		pattern += "%"
	}

	return pattern
}

// MatchesText returns the condition that sql, an expression of text, holds
// term at place, as Contains compares them.
func MatchesText(d db.Dialect, sql, term string, folded bool, place Place) (string, any) {
	escape, pattern := " escape '"+likeEscape+"'", place.pattern(term)
	switch {
	case d == db.Postgres && folded:
		return "unaccent(" + sql + ") ilike unaccent(?)" + escape, pattern
	case d == db.Postgres:
		return sql + " like ?" + escape, pattern
	case d == db.MySQL && folded:
		return converted(sql) + " collate utf8mb4_0900_ai_ci like ?" + escape, pattern
	case d == db.MariaDB && folded:
		return converted(sql) + " collate utf8mb4_uca1400_ai_ci like ?" + escape, pattern
	case d == db.MySQL || d == db.MariaDB:
		return sql + " like ? collate utf8mb4_bin" + escape, pattern
	case folded:
		return sql + " like ?" + escape, pattern
	}
	// SQLite's like ignores the case of ASCII letters, so the exact match
	// finds the term as it is.
	switch place {
	case AtStart:
		return "instr(" + sql + ", ?) = 1", term
	case Entirely:
		return "cast(" + sql + " as text) = ? collate binary", term
	}

	return "instr(" + sql + ", ?) > 0", term
}

// Untranslated returns the condition that the JSON column column, quoted for
// d, holds no text under locale: no such key, a null, or blank text.
func Untranslated(d db.Dialect, column, locale string) string {
	return "coalesce(trim(" + JSONText(d, column, locale) + "), '') = ''"
}

var bucketLayouts = map[schema.Interval]string{
	schema.IntervalMinute: "2006-01-02 15:04",
	schema.IntervalHour:   "2006-01-02 15",
	schema.IntervalDay:    time.DateOnly,
	schema.IntervalMonth:  "2006-01",
	schema.IntervalYear:   "2006",
}

// Stretch is a span of moments over which a clock keeps its offset from UTC.
type Stretch struct {
	// Until is the moment after its last.
	Until time.Time
	// Offset is how many seconds the clock is ahead of UTC.
	Offset int
}

// Bucket returns the SQL of the key of the bucket of interval that holds
// column's moment, column being SQL already, in the engine's own function,
// with the values that it binds. A week's buckets are days, which the caller
// gathers from its first day. The bucket is one of the clock that stretches
// describe, or of the column's own without any: an offset for each stretch
// reads alike on every engine, where SQLite knows no zone by its name and
// MySQL only those that its server has loaded.
func Bucket(d db.Dialect, interval schema.Interval, column string, stretches []Stretch) (string, []any) {
	switch d {
	case db.Postgres:
		offset, args := offsetAt(column, stretches, "interval '%d seconds'")
		if offset != "" {
			column += " + " + offset
		}
		return "to_char(" + column + ", '" + map[schema.Interval]string{
			schema.IntervalMinute: "YYYY-MM-DD HH24:MI", schema.IntervalHour: "YYYY-MM-DD HH24",
			schema.IntervalDay: "YYYY-MM-DD", schema.IntervalMonth: "YYYY-MM", schema.IntervalYear: "YYYY",
		}[interval] + "')", args
	case db.SQLite:
		offset, args := offsetAt(column, stretches, "'%d seconds'")
		if offset != "" {
			column += ", " + offset
		}
		return "strftime('" + map[schema.Interval]string{
			schema.IntervalMinute: "%Y-%m-%d %H:%M", schema.IntervalHour: "%Y-%m-%d %H",
			schema.IntervalDay: "%Y-%m-%d", schema.IntervalMonth: "%Y-%m", schema.IntervalYear: "%Y",
		}[interval] + "', " + column + ")", args
	}
	offset, args := offsetAt(column, stretches, "%d")
	if offset != "" {
		column += " + interval (" + offset + ") second"
	}

	return "date_format(" + column + ", '" + map[schema.Interval]string{
		schema.IntervalMinute: "%Y-%m-%d %H:%i", schema.IntervalHour: "%Y-%m-%d %H",
		schema.IntervalDay: "%Y-%m-%d", schema.IntervalMonth: "%Y-%m", schema.IntervalYear: "%Y",
	}[interval] + "')", args
}

// offsetAt returns the SQL of the offset at column's moment, each written as
// seconds has it.
func offsetAt(column string, stretches []Stretch, seconds string) (string, []any) {
	if len(stretches) == 0 {
		return "", nil
	}
	last := len(stretches) - 1
	sql, args := fmt.Sprintf(seconds, stretches[last].Offset), make([]any, 0, last)
	if last == 0 {
		return sql, args
	}
	var cases strings.Builder
	for _, stretch := range stretches[:last] {
		cases.WriteString(" when " + column + " < ? then " + fmt.Sprintf(seconds, stretch.Offset))
		args = append(args, stretch.Until)
	}

	return "case" + cases.String() + " else " + sql + " end", args
}

// ParseBucket returns the start of the bucket of interval whose key [Bucket]
// wrote as key, by its clock, as a time in UTC.
func ParseBucket(interval schema.Interval, key string) (time.Time, error) {
	return time.ParseInLocation(bucketLayouts[interval], key, time.UTC)
}
