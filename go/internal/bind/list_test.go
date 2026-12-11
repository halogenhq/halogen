package bind_test

import (
	"encoding/json/v2"
	"os"
	"path/filepath"
	"slices"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestAContainsPatternMatchesTheUsersTextLiterally(t *testing.T) {
	for term, want := range map[string]string{
		"rust":     "%rust%",
		"100%":     "%100!%%",
		"snake_ca": "%snake!_ca%",
		"wow!":     "%wow!!%",
	} {
		if got := bind.ContainsPattern(term); got != want {
			t.Errorf("the pattern of %q is %q, not %q", term, got, want)
		}
	}
}

// fieldStateCase is a case of conformance/vectors/field-state-cases.json.
type fieldStateCase struct {
	Name   string `json:"name"`
	Fields []struct {
		Name         string       `json:"name"`
		VisibleWhen  *schema.Expr `json:"visibleWhen"`
		HiddenWhen   *schema.Expr `json:"hiddenWhen"`
		RequiredWhen *schema.Expr `json:"requiredWhen"`
		DisabledWhen *schema.Expr `json:"disabledWhen"`
	} `json:"fields"`
	Values    map[string]any `json:"values"`
	Excluded  []string       `json:"excluded"`
	Required  []string       `json:"required"`
	Unsettled []string       `json:"unsettled"`
}

func TestTheStatesAgreeWithEveryFieldStateCase(t *testing.T) {
	data, err := os.ReadFile(filepath.Join("..", "..", "..", "conformance", "vectors", "field-state-cases.json"))
	if err != nil {
		t.Fatal(err)
	}
	var file struct {
		Cases []fieldStateCase `json:"cases"`
	}
	if err := json.Unmarshal(data, &file); err != nil {
		t.Fatal(err)
	}
	for _, c := range file.Cases {
		t.Run(c.Name, func(t *testing.T) {
			var inputs []bind.Input
			for _, field := range c.Fields {
				inputs = append(inputs, bind.Input{
					Field: bind.Field{Column: field.Name},
					Conditions: bind.Conditions{
						VisibleWhen:  field.VisibleWhen,
						HiddenWhen:   field.HiddenWhen,
						RequiredWhen: field.RequiredWhen,
						DisabledWhen: field.DisabledWhen,
					},
				})
			}
			states, unsettled, settled := bind.ResolveStates(inputs, c.Values, schema.OperationEdit, bind.Access{})
			if c.Unsettled != nil {
				if settled || !slices.Equal(unsettled, c.Unsettled) {
					t.Errorf("the fields settle %v with %v unsettled, not %v", settled, unsettled, c.Unsettled)
				}
				return
			}
			if !settled {
				t.Fatalf("the fields never settle: %v", unsettled)
			}
			var excluded, required []string
			for _, field := range c.Fields {
				if states.IsExcluded(field.Name) {
					excluded = append(excluded, field.Name)
				}
				if states.IsRequired(field.Name) {
					required = append(required, field.Name)
				}
			}
			if !slices.Equal(excluded, c.Excluded) && len(excluded)+len(c.Excluded) > 0 {
				t.Errorf("the excluded fields are %v, not %v", excluded, c.Excluded)
			}
			if !slices.Equal(required, c.Required) && len(required)+len(c.Required) > 0 {
				t.Errorf("the required fields are %v, not %v", required, c.Required)
			}
		})
	}
}
