package names

import (
	"encoding/json/v2"
	"os"
	"testing"
)

type nameVectors struct {
	Cases []struct {
		Name             string `json:"name"`
		ID               string `json:"id"`
		Title            string `json:"title"`
		Slug             string `json:"slug"`
		ModelLabel       string `json:"modelLabel"`
		PluralModelLabel string `json:"pluralModelLabel"`
		NavigationLabel  string `json:"navigationLabel"`
	} `json:"cases"`
	Labels []struct {
		Label string `json:"label"`
		Key   string `json:"key"`
	} `json:"labels"`
}

func readNameVectors(t *testing.T) nameVectors {
	t.Helper()
	file, err := os.ReadFile("../../../conformance/vectors/names.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors nameVectors
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 || len(vectors.Labels) == 0 {
		t.Fatal("names.json has no cases or no labels")
	}

	return vectors
}

// TestEveryNameCaseDerivesAsTheContractSays runs the contract's naming rule
// over every case of conformance/vectors/names.json, which every language
// passes.
func TestEveryNameCaseDerivesAsTheContractSays(t *testing.T) {
	vectors := readNameVectors(t)
	for _, c := range vectors.Cases {
		t.Run(c.Name, func(t *testing.T) {
			if id := Kebab(c.Name); id != c.ID {
				t.Errorf("the ID is %q, not %q", id, c.ID)
			}
			if title := Headline(c.Name); title != c.Title {
				t.Errorf("the title is %q, not %q", title, c.Title)
			}
			want := Labels{Slug: c.Slug, Model: c.ModelLabel, Plural: c.PluralModelLabel, Navigation: c.NavigationLabel}
			if labels := LabelsOf(c.Name); labels != want {
				t.Errorf("the labels are %+v, not %+v", labels, want)
			}
			if !IsKebab(c.ID) || !IsKebab(c.Slug) {
				t.Errorf("%q or %q isn't in kebab case", c.ID, c.Slug)
			}
		})
	}
}

// TestEveryLabelDerivesItsKey holds a tab's and a step's key to the labels of
// names.json.
func TestEveryLabelDerivesItsKey(t *testing.T) {
	for _, c := range readNameVectors(t).Labels {
		if key := Kebab(c.Label); key != c.Key {
			t.Errorf("%q derives %q, not %q", c.Label, key, c.Key)
		}
	}
}

func TestOnlyKebabCaseIsKebab(t *testing.T) {
	for _, id := range []string{"", "-posts", "posts-", "blog--posts", "Blog-posts", "blog_posts", "blog posts", "bài-viết"} {
		if IsKebab(id) {
			t.Errorf("%q is kebab case", id)
		}
	}
	for _, id := range []string{"posts", "blog-posts", "top10-posts", "2fa"} {
		if !IsKebab(id) {
			t.Errorf("%q isn't kebab case", id)
		}
	}
}

func TestAPanelKeepsItsOwnSegments(t *testing.T) {
	for segment, want := range map[string]bool{"Logout": true, "api": true, "uploads": true, "new": false, "login": false, "activity": false, "manifest.webmanifest": false, "posts": false} {
		if got := IsReserved(segment); got != want {
			t.Errorf("IsReserved(%q) = %v", segment, got)
		}
	}
	for segment, want := range map[string]bool{"New": true, "login": true, "manifest.webmanifest": true, "logout": true, "activity": false, "anvil": false} {
		if got := IsReservedTenantSlug(segment); got != want {
			t.Errorf("IsReservedTenantSlug(%q) = %v", segment, got)
		}
	}
	if !IsRecordSegment("edit") || !IsRecordSegment("expansion") || !IsRecordSegment("peek") || IsRecordSegment("comments") {
		t.Error("a record's own segments are edit, its reads and their siblings, not a relation's")
	}
}
