// Package fulltext writes the queries of a table's full-text search for each
// engine's index (D41): PostgreSQL's websearch_to_tsquery, the boolean mode
// of MySQL's and MariaDB's FULLTEXT index, and on SQLite, where Laravel for
// Go's WhereFullText doesn't run, the FTS5 table that holds the model's
// index.
package fulltext

import (
	"slices"
	"strings"
	"unicode/utf8"
)

// MaxEngineResults is the most keys that a search engine's search reads.
// Past it, the list shows the first ones and asks the user to refine the
// search.
const MaxEngineResults = 1000

// innodbStopwords are the words that InnoDB's full-text indexes leave out by
// default (INFORMATION_SCHEMA.INNODB_FT_DEFAULT_STOPWORD), which a MySQL or
// MariaDB search can't require.
var innodbStopwords = []string{
	"a", "about", "an", "are", "as", "at", "be", "by", "com", "de", "en", "for", "from", "how", "i", "in", "is", "it",
	"la", "of", "on", "or", "that", "the", "this", "to", "was", "what", "when", "where", "who", "will", "with", "und",
	"www",
}

// innodbMinWord is the shortest word that InnoDB's full-text indexes hold by
// default (innodb_ft_min_token_size).
const innodbMinWord = 3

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
// reads them: each a quoted phrase, required with + unless InnoDB's index
// can't hold it, as a stop word or a word shorter than its default
// innodb_ft_min_token_size, which a record then need not hold.
func MySQL(terms []string) string {
	phrases := make([]string, 0, len(terms))
	for _, term := range terms {
		term = unquoted(term)
		if term == "" {
			continue
		}
		phrase := `"` + term + `"`
		if utf8.RuneCountInString(term) >= innodbMinWord && !slices.Contains(innodbStopwords, strings.ToLower(term)) {
			phrase = "+" + phrase
		}
		phrases = append(phrases, phrase)
	}

	return strings.Join(phrases, " ")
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

// quoted returns terms, each between double quotes without the ones that it
// held, leaving out those that hold nothing else.
func quoted(terms []string) []string {
	var phrases []string
	for _, term := range terms {
		if term = unquoted(term); term != "" {
			phrases = append(phrases, `"`+term+`"`)
		}
	}

	return phrases
}

// unquoted returns term without the double quotes that would end its phrase.
func unquoted(term string) string {
	return strings.TrimSpace(strings.ReplaceAll(term, `"`, ""))
}
