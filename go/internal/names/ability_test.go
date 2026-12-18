package names

import (
	"encoding/json/v2"
	"os"
	"testing"
)

func TestEveryAbilityNameIsTheVectors(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/ability-names.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []struct {
			Go   string  `json:"go"`
			Name *string `json:"name"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("ability-names.json has no cases")
	}
	for _, c := range vectors.Cases {
		want := ""
		if c.Name != nil {
			want = *c.Name
		}
		if name := Ability(c.Go); name != want {
			t.Errorf("%s names %q, not %q", c.Go, name, want)
		}
	}
}

func TestAMethodsOwnerIsItsType(t *testing.T) {
	for function, owner := range map[string]string{
		"demo/policies.PostPolicy.ViewAny-fm":            "PostPolicy",
		"demo/policies.(*APIKeyPolicy).ViewAny-fm":       "ApiKeyPolicy",
		"redirects.RedirectPolicy[...].ViewAny-fm":       "RedirectPolicy",
		"demo/policies.ViewAnyPosts":                     "",
		"demo/admin.(*PostResource).Form.func1":          "",
		"halogenhq.dev/halogen/activitylog.ViewAny[...]": "",
	} {
		if got := Owner(function); got != owner {
			t.Errorf("%s is a method of %q, not %q", function, got, owner)
		}
	}
}

func TestAFunctionIsNamedAsGoWritesIt(t *testing.T) {
	for runtimeName, function := range map[string]string{
		"demo/policies.ViewAnyPosts":                     "policies.ViewAnyPosts",
		"demo/policies.(*PostPolicy).ViewAny-fm":         "policies.PostPolicy.ViewAny",
		"redirects.RedirectPolicy[...].ViewAny-fm":       "redirects.RedirectPolicy.ViewAny",
		"halogenhq.dev/halogen/activitylog.ViewAny[...]": "activitylog.ViewAny",
	} {
		if got := Function(runtimeName); got != function {
			t.Errorf("%s is %q, not %q", runtimeName, got, function)
		}
	}
}
