// Package fulltext writes the queries of a table's full-text search for each
// engine's index (D41): PostgreSQL's websearch_to_tsquery, the boolean mode
// of MySQL's and MariaDB's FULLTEXT index, and on SQLite, where Laravel for
// Go's WhereFullText doesn't run, the FTS5 table that holds the model's
// index.
package fulltext

import (
	"cmp"
	"slices"
	"strings"
	"unicode"
	"unicode/utf8"

	"go.laravel.com/db"
)

// MaxEngineResults is the most keys that a search engine's search reads.
// Past it, the list shows the first ones and asks the user to refine the
// search.
const MaxEngineResults = 1000

// InnoDB's default stop words (INFORMATION_SCHEMA.INNODB_FT_DEFAULT_STOPWORD), which its index leaves out.
var innodbStopwords = []string{
	"a", "about", "an", "are", "as", "at", "be", "by", "com", "de", "en", "for", "from", "how", "i", "in", "is", "it",
	"la", "of", "on", "or", "that", "the", "this", "to", "was", "what", "when", "where", "who", "will", "with", "und",
	"www",
}

// InnoDB's default innodb_ft_min_token_size and innodb_ft_max_token_size.
const (
	innodbMinWord = 3
	innodbMaxWord = 84
)

// Table returns the FTS5 table that holds the full-text index of the model
// table table on SQLite.
func Table(table string) string {
	return table + "_fts"
}

// Postgres returns the search's terms as websearch_to_tsquery reads them:
// each a quoted phrase, all of which a record must hold. The configuration
// leaves out its stop words.
func Postgres(terms []string) string {
	return strings.Join(quoted(terms), " ")
}

// MySQL returns the search's terms as the boolean mode of MySQL and MariaDB
// reads them, each a quoted phrase that a record must hold, and the terms that
// InnoDB's index holds no word of, which a record's text must contain instead,
// since a required phrase without an indexed word matches nothing. A term of
// stop words alone is left out beside other terms, as PostgreSQL leaves it out.
func MySQL(terms []string) (query string, unindexed []string) {
	var phrases, stopped []string
	for _, term := range terms {
		term = unquoted(term)
		words := innodbWords(term)
		switch {
		case term == "":
		case slices.ContainsFunc(words, isIndexed):
			phrases = append(phrases, `+"`+term+`"`)
		case len(words) > 0 && !slices.ContainsFunc(words, func(word string) bool { return !isStopword(word) }):
			stopped = append(stopped, term)
		default:
			unindexed = append(unindexed, term)
		}
	}
	if len(phrases) == 0 && len(unindexed) == 0 {
		unindexed = stopped
	}

	return strings.Join(phrases, " "), unindexed
}

// InnoDB's parser ends a word at any character but a letter, a digit and an underscore, so 1.92 is two words.
func innodbWords(term string) []string {
	return strings.FieldsFunc(term, func(r rune) bool { return !unicode.IsLetter(r) && !unicode.IsNumber(r) && r != '_' })
}

func isIndexed(word string) bool {
	length := utf8.RuneCountInString(word)

	return length >= innodbMinWord && length <= innodbMaxWord && !isStopword(word)
}

func isStopword(word string) bool {
	return slices.Contains(innodbStopwords, strings.ToLower(word))
}

// Score returns the SQL of the score that a row of PostgreSQL, MySQL or
// MariaDB has for a search of its columns, higher the more relevant, whose
// one value is the text that [Postgres] or [MySQL] returns. The language is
// PostgreSQL's text search configuration, or "" for english.
func Score(d db.Dialect, columns []string, language string) string {
	texts := make([]string, len(columns))
	for i, column := range columns {
		texts[i] = d.Quote(column)
	}
	if d != db.Postgres {
		return "match (" + strings.Join(texts, ", ") + ") against (? in boolean mode)"
	}
	configuration := "'" + cmp.Or(language, "english") + "'"
	for i, text := range texts {
		texts[i] = "to_tsvector(" + configuration + ", coalesce(" + text + ", ''))"
	}

	return "ts_rank(" + strings.Join(texts, " || ") + ", websearch_to_tsquery(" + configuration + ", ?))"
}

// The language binds as text, which only PostgreSQL turns into a configuration.
const vectorQuery = "websearch_to_tsquery(cast(cast(? as text) as regconfig), ?)"

// VectorMatch returns the SQL of the condition that a row of the model table
// table matches a search in its search_vector column, a stored tsvector of
// PostgreSQL, whose two values are the text search configuration and the
// text that [Postgres] returns.
func VectorMatch(d db.Dialect, table string) string {
	return d.Quote(table+".search_vector") + " @@ " + vectorQuery
}

// VectorScore returns the SQL of the score that such a row has, with the
// values of [VectorMatch].
func VectorScore(d db.Dialect, table string) string {
	return "ts_rank(" + d.Quote(table+".search_vector") + ", " + vectorQuery + ")"
}

// FTS5 returns the search's terms as an FTS5 query in columns of the FTS5
// table alone, which are named after the model's: each a quoted phrase, all
// of which a record must hold in those columns, so that a column of the
// index that the user may not search matches nothing. Empty without a
// column or a term.
func FTS5(columns, terms []string) string {
	phrases := quoted(terms)
	if len(columns) == 0 || len(phrases) == 0 {
		return ""
	}

	return "{" + strings.Join(columns, " ") + "} : (" + strings.Join(phrases, " ") + ")"
}

func quoted(terms []string) []string {
	var phrases []string
	for _, term := range terms {
		if term = unquoted(term); term != "" {
			phrases = append(phrases, `"`+term+`"`)
		}
	}

	return phrases
}

func unquoted(term string) string {
	return strings.TrimSpace(strings.ReplaceAll(term, `"`, ""))
}
