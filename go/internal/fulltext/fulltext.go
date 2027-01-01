// Package fulltext writes the queries of a table's full-text search for each
// engine's index (D41): PostgreSQL's to_tsquery, which alone matches the
// start of a word and which Laravel for Go's WhereFullText has no mode for,
// the boolean mode of MySQL's and MariaDB's FULLTEXT index, and on SQLite,
// where WhereFullText doesn't run, the FTS5 table that holds the model's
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

// Postgres returns the search's terms as to_tsquery reads them, all of which
// a record must hold: a word, which the start of a longer one matches, or a
// phrase. The configuration leaves out its stop words.
func Postgres(terms []string) string {
	var parts []string
	for _, term := range terms {
		term = unquoted(term)
		if term == "" {
			continue
		}
		part := "'" + strings.NewReplacer(`\`, `\\`, "'", "''").Replace(term) + "'"
		if isWord(term) {
			part += ":*"
		}
		parts = append(parts, part)
	}

	return strings.Join(parts, " & ")
}

// MySQL returns the search's terms as the boolean mode of MySQL and MariaDB
// reads them, each a word, which the start of a longer one matches, or a quoted
// phrase that a record must hold, and the terms that InnoDB's index holds no
// word of, which a record's text must contain instead, since a required phrase
// without an indexed word matches nothing. A term of stop words alone is left
// out beside other terms, as PostgreSQL leaves it out.
func MySQL(terms []string) (query string, unindexed []string) {
	var indexed, stopped []string
	for _, term := range terms {
		term = unquoted(term)
		words := innodbWords(term)
		switch {
		case term == "":
		case slices.ContainsFunc(words, isIndexed) && isWord(term):
			indexed = append(indexed, "+"+term+"*")
		case slices.ContainsFunc(words, isIndexed):
			indexed = append(indexed, `+"`+term+`"`)
		case len(words) > 0 && !slices.ContainsFunc(words, func(word string) bool { return !isStopword(word) }):
			stopped = append(stopped, term)
		default:
			unindexed = append(unindexed, term)
		}
	}
	if len(indexed) == 0 && len(unindexed) == 0 {
		unindexed = stopped
	}

	return strings.Join(indexed, " "), unindexed
}

// InnoDB's parser ends a word at any character but a letter, a digit and an underscore, so 1.92 is two words.
func innodbWords(term string) []string {
	return strings.FieldsFunc(term, splits)
}

func splits(r rune) bool {
	return !unicode.IsLetter(r) && !unicode.IsNumber(r) && r != '_'
}

// The engines split any other term, such as node.js, into words that stand side by side, where MySQL's and MariaDB's
// match no prefix.
func isWord(term string) bool {
	return !strings.ContainsFunc(term, splits)
}

func isIndexed(word string) bool {
	length := utf8.RuneCountInString(word)

	return length >= innodbMinWord && length <= innodbMaxWord && !isStopword(word)
}

func isStopword(word string) bool {
	return slices.Contains(innodbStopwords, strings.ToLower(word))
}

// Score returns the SQL of the score that a row of MySQL or MariaDB has for a
// search of its columns, higher the more relevant, whose one value is the text
// that [MySQL] returns.
func Score(d db.Dialect, columns []string) string {
	texts := make([]string, len(columns))
	for i, column := range columns {
		texts[i] = d.Quote(column)
	}

	return "match (" + strings.Join(texts, ", ") + ") against (? in boolean mode)"
}

// Vector returns the SQL of the tsvector of PostgreSQL that a full-text index
// of the columns holds, as a migration's FullText writes it: a null column
// would make the whole vector null. The language is a text search
// configuration, or "" for english.
func Vector(d db.Dialect, columns []string, language string) string {
	vectors := make([]string, len(columns))
	for i, column := range columns {
		vectors[i] = "to_tsvector(" + configuration(language) + ", coalesce(" + d.Quote(column) + ", ''))"
	}

	return strings.Join(vectors, " || ")
}

// VectorMatch returns the SQL of the condition that a row matches a search in
// a tsvector, whose one value is the text that [Postgres] returns.
func VectorMatch(vector, language string) string {
	return "(" + vector + ") @@ " + query(language)
}

// VectorScore returns the SQL of the score that such a row has, higher the
// more relevant, with the value of [VectorMatch].
func VectorScore(vector, language string) string {
	return "ts_rank(" + vector + ", " + query(language) + ")"
}

func query(language string) string {
	return "to_tsquery(" + configuration(language) + ", ?)"
}

// A literal, which an index of the columns' own tsvector needs to match its expression.
func configuration(language string) string {
	return "'" + strings.ReplaceAll(cmp.Or(language, "english"), "'", "''") + "'"
}

// FTS5 returns the search's terms as an FTS5 query in columns of the FTS5
// table alone, which are named after the model's, all of which a record must
// hold in those columns: a word, which the start of a longer one matches, or
// a phrase. A column of the index that the user may not search matches
// nothing. Empty without a column or a term.
func FTS5(columns, terms []string) string {
	var parts []string
	for _, term := range terms {
		term = unquoted(term)
		if term == "" {
			continue
		}
		part := `"` + term + `"`
		if isWord(term) {
			part += " *"
		}
		parts = append(parts, part)
	}
	if len(columns) == 0 || len(parts) == 0 {
		return ""
	}

	return "{" + strings.Join(columns, " ") + "} : (" + strings.Join(parts, " ") + ")"
}

func unquoted(term string) string {
	return strings.TrimSpace(strings.ReplaceAll(term, `"`, ""))
}
