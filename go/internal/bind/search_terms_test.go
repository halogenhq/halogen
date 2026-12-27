package bind

import (
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/schema"
)

func TestASearchKeepsAQuotedPhraseWholeAndBoundsItsWork(t *testing.T) {
	if terms := searchTerms(`  "rust release" notes `); !slices.Equal(terms, []string{"rust release", "notes"}) {
		t.Errorf("the terms are %q", terms)
	}
	many := strings.TrimSpace(strings.Repeat("w ", maxSearchTerms+1))
	if terms := searchTerms(many); !slices.Equal(terms, []string{many}) {
		t.Errorf("a search of %d words gives %d terms", maxSearchTerms+1, len(terms))
	}
	long := strings.Repeat("é", maxSearchLength+10)
	if terms := searchTerms(long); len(terms) != 1 || len([]rune(terms[0])) != maxSearchLength {
		t.Errorf("a long search keeps %d characters", len([]rune(terms[0])))
	}
}

func TestASearchOfOptionsReadsTheTrigramIndexesOfTheirTable(t *testing.T) {
	table := &Table{Searchable: []string{"email", "code", "bio"}, Exact: []string{"code"}, Translatable: []string{"bio"}, SearchMode: schema.SearchModeTrigram}
	trigrams := table.Trigrams()
	if !slices.Equal(trigrams, []string{"email"}) {
		t.Fatalf("the indexes hold %q", trigrams)
	}
	options := Searched{Columns: []string{"email", "name"}}.through(trigrams)
	for column, indexed := range map[string]bool{"email": true, "name": false} {
		if clause, _ := options.holds(db.Postgres, column, "lan", dialect.Within); strings.HasPrefix(clause, "immutable_unaccent(") != indexed {
			t.Errorf("a search of %s reads %s", column, clause)
		}
	}
	table.SearchMode = schema.SearchModeContains
	if trigrams := table.Trigrams(); len(trigrams) > 0 {
		t.Errorf("a table without the mode has the indexes of %q", trigrams)
	}
}
