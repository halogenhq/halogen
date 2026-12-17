package schema_test

import (
	"encoding/json/v2"
	"os"
	"path/filepath"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestTheEvaluatorAgreesWithEveryExpressionCase(t *testing.T) {
	data, err := os.ReadFile(filepath.Join(suites, "vectors", "expr-cases.json"))
	if err != nil {
		t.Fatal(err)
	}
	var fixture struct {
		Cases []struct {
			Name         string         `json:"name"`
			Expr         schema.Expr    `json:"expr"`
			Values       map[string]any `json:"values"`
			Translatable []string       `json:"translatable"`
			Locale       string         `json:"locale"`
			Expected     bool           `json:"expected"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(data, &fixture); err != nil {
		t.Fatal(err)
	}
	if len(fixture.Cases) == 0 {
		t.Fatal("the fixture has no case")
	}
	for _, c := range fixture.Cases {
		if got := c.Expr.Evaluate(schema.InLocale(c.Values, c.Translatable, c.Locale)); got != c.Expected {
			t.Errorf("%s: evaluates to %v", c.Name, got)
		}
	}
}
