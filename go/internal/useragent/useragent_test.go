package useragent

import (
	"encoding/json/v2"
	"os"
	"reflect"
	"testing"

	"halogenhq.dev/halogen/schema"
)

type vectorRule struct {
	Name   string            `json:"name"`
	Kind   schema.DeviceKind `json:"kind"`
	Tokens []string          `json:"tokens"`
	With   []string          `json:"with"`
}

func TestEveryUserAgentReadsAsTheVectors(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/user-agents.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Rules struct {
			Browsers []vectorRule `json:"browsers"`
			Systems  []vectorRule `json:"systems"`
		} `json:"rules"`
		Cases []struct {
			Name      string `json:"name"`
			UserAgent string `json:"userAgent"`
			Device    struct {
				Browser string            `json:"browser"`
				System  string            `json:"system"`
				Kind    schema.DeviceKind `json:"kind"`
			} `json:"device"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("user-agents.json has no cases")
	}
	for _, c := range vectors.Cases {
		if got := Read(c.UserAgent); got != Agent(c.Device) {
			t.Errorf("%s reads as %+v, not %+v", c.Name, got, c.Device)
		}
	}
	for _, list := range []struct {
		rules   []rule
		vectors []vectorRule
	}{{browsers, vectors.Rules.Browsers}, {systems, vectors.Rules.Systems}} {
		var rules []vectorRule
		for _, r := range list.rules {
			rules = append(rules, vectorRule{Name: r.name, Kind: r.kind, Tokens: r.tokens, With: r.with})
		}
		if !reflect.DeepEqual(rules, list.vectors) {
			t.Errorf("the rules are %+v, not %+v", rules, list.vectors)
		}
	}
}
