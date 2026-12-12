package bind

import (
	"slices"
	"strings"
	"testing"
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
