// Package dialect writes the SQL that differs between the database engines
// that Laravel for Go's drivers speak: PostgreSQL, MySQL, MariaDB and SQLite.
// Halogen names no driver, so each function takes the dialect of the
// connection that runs the query, as db.From(ctx).Dialect() gives it (D41).
package dialect

import (
	"strings"
	"time"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/schema"
)

// likeEscape is the character that escapes the wildcards of a search's
// pattern. It isn't a backslash, which MySQL's string literals read as an
// escape of their own, so that one clause runs on every engine.
const likeEscape = "!"

// Pattern returns the like pattern of text that contains term, with the
// term's wildcards escaped so that they match only themselves, until
// Laravel for Go's WhereLike escapes them (LG9).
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

// Contains returns the condition that column contains term, with the value
// that it binds. Folded, it ignores case and accents, so that "pho" finds
// "Phở": unaccent and ilike on PostgreSQL, whose unaccent extension the
// database installs, and the accent- and case-insensitive collation of
// MySQL and MariaDB. SQLite's like folds the case of ASCII letters alone
// until Laravel for Go folds the others (LG9). Exact, it tells case and
// accents apart, as for paths and codes, and reads a column that isn't text
// as its text.
func Contains(d db.Dialect, column, term string, folded bool) (string, any) {
	quoted := d.Quote(column)
	escape := " escape '" + likeEscape + "'"
	switch {
	case d == db.Postgres && folded:
		return "unaccent(cast(" + quoted + " as text)) ilike unaccent(?)" + escape, Pattern(term)
	case d == db.Postgres:
		return "cast(" + quoted + " as text) like ?" + escape, Pattern(term)
	case d == db.MySQL && folded:
		return quoted + " collate utf8mb4_0900_ai_ci like ?" + escape, Pattern(term)
	case d == db.MariaDB && folded:
		return quoted + " collate utf8mb4_uca1400_ai_ci like ?" + escape, Pattern(term)
	case d == db.MySQL || d == db.MariaDB:
		return quoted + " like ? collate utf8mb4_bin" + escape, Pattern(term)
	case folded:
		return quoted + " like ?" + escape, Pattern(term)
	}
	// SQLite's like ignores the case of ASCII letters, so the exact match
	// finds the term as it is.
	return "instr(" + quoted + ", ?) > 0", term
}

// Trigram returns the condition that column contains term as Contains
// does, but that a folded match on PostgreSQL reads through
// immutable_unaccent(column), unaccent marked immutable, which a gin_trgm_ops
// index of pg_trgm can hold where unaccent can't be indexed. The host's
// migration creates the function and the index.
func Trigram(d db.Dialect, column, term string, folded bool) (string, any) {
	if d != db.Postgres || !folded {
		return Contains(d, column, term, folded)
	}

	return "immutable_unaccent(" + d.Quote(column) + ") ilike immutable_unaccent(?) escape '" + likeEscape + "'", Pattern(term)
}

// NullsKey returns the key that orders column's records without a value
// apart from the others, first or else last, before the column orders the
// rest in either direction: PostgreSQL puts NULLs last going up and first
// going down, and the other engines the other way round, until Laravel for
// Go orders NULLs itself (LG8).
func NullsKey(d db.Dialect, column string, first bool) string {
	held, missing := "0", "1"
	if first {
		held, missing = missing, held
	}

	return "case when " + d.Quote(column) + " is null then " + missing + " else " + held + " end"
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
		return sql + " collate utf8mb4_bin"
	case !binary && d == db.SQLite:
		return sql + " collate nocase"
	}

	return sql
}

// bucketLayouts are the layouts of the buckets' keys by interval, which
// [Bucket]'s SQL writes and [ParseBucket] reads.
var bucketLayouts = map[schema.Interval]string{
	schema.IntervalMinute: "2006-01-02 15:04",
	schema.IntervalHour:   "2006-01-02 15",
	schema.IntervalDay:    time.DateOnly,
	schema.IntervalMonth:  "2006-01",
	schema.IntervalYear:   "2006",
}

// Bucket returns the SQL of the key of the bucket of interval that holds
// column's moment, column being SQL already, in the engine's own function.
// A week's buckets are days, which the caller gathers from its first day.
func Bucket(d db.Dialect, interval schema.Interval, column string) string {
	switch d {
	case db.Postgres:
		return "to_char(" + column + ", '" + map[schema.Interval]string{
			schema.IntervalMinute: "YYYY-MM-DD HH24:MI", schema.IntervalHour: "YYYY-MM-DD HH24",
			schema.IntervalDay: "YYYY-MM-DD", schema.IntervalMonth: "YYYY-MM", schema.IntervalYear: "YYYY",
		}[interval] + "')"
	case db.SQLite:
		return "strftime('" + map[schema.Interval]string{
			schema.IntervalMinute: "%Y-%m-%d %H:%M", schema.IntervalHour: "%Y-%m-%d %H",
			schema.IntervalDay: "%Y-%m-%d", schema.IntervalMonth: "%Y-%m", schema.IntervalYear: "%Y",
		}[interval] + "', " + column + ")"
	}

	return "date_format(" + column + ", '" + map[schema.Interval]string{
		schema.IntervalMinute: "%Y-%m-%d %H:%i", schema.IntervalHour: "%Y-%m-%d %H",
		schema.IntervalDay: "%Y-%m-%d", schema.IntervalMonth: "%Y-%m", schema.IntervalYear: "%Y",
	}[interval] + "')"
}

// ParseBucket returns the first moment of the bucket of interval whose key
// [Bucket] wrote as key, in UTC.
func ParseBucket(interval schema.Interval, key string) (time.Time, error) {
	return time.ParseInLocation(bucketLayouts[interval], key, time.UTC)
}
