package halogen_test

import (
	"encoding/base64"
	"encoding/json/v2"
	"os"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

// TestATabShowsTheBrandsInitialsUnlessThePanelSetsAnIcon runs every case of
// conformance/vectors/brand-icons.json, which every language passes.
func TestATabShowsTheBrandsInitialsUnlessThePanelSetsAnIcon(t *testing.T) {
	file, err := os.ReadFile("../conformance/vectors/brand-icons.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []struct {
			BrandName string `json:"brandName"`
			SVG       string `json:"svg"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("brand-icons.json has no cases")
	}
	for _, c := range vectors.Cases {
		panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).BrandName(c.BrandName)
		client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
		want := `<link rel="icon" href="data:image/svg+xml;base64,` + base64.StdEncoding.EncodeToString([]byte(c.SVG)) + `">`
		if body := client.Get("/admin/login").AssertOK().Body; !strings.Contains(body, want) {
			t.Errorf("the page of %q doesn't hold %s", c.BrandName, want)
		}
	}
}
