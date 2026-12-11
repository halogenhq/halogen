package halogen_test

import (
	"encoding/json/v2"
	"io/fs"
	"regexp"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
)

// guestClient returns a client of an application with a panel that the real
// renderer draws, for a guest, who reads its login page alone.
func guestClient(t *testing.T) *laraveltest.Client {
	t.Helper()
	renderer := react.New()
	panel := halogen.NewPanel("admin", everyone()).Renderer(renderer)

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
}

func TestTheRootViewPaintsTheLoginsShellBeforeTheBundleRuns(t *testing.T) {
	response := guestClient(t).Get("/admin/login").AssertOK()
	for _, want := range []string{
		`<html lang="en" dir="ltr" class="h-full">`,
		`<div data-halogen-shell="auth" aria-hidden="true">`,
		`#app:not(:empty) ~ [data-halogen-shell] { display: none; }`,
		`/vendor/halogen-react/app.js?id=`,
		`/vendor/halogen-react/app.css?id=`,
	} {
		if !strings.Contains(response.Body, want) {
			t.Errorf("the login page doesn't hold %s:\n%s", want, response.Body)
		}
	}
}

func TestTheRootViewPreloadsTheChunksThatTheEntryImports(t *testing.T) {
	manifest, err := fs.ReadFile(react.New().Assets(), "manifest.json")
	if err != nil {
		t.Fatal(err)
	}
	var chunks map[string]struct {
		File    string   `json:"file"`
		IsEntry bool     `json:"isEntry"`
		Imports []string `json:"imports"`
	}
	if err := json.Unmarshal(manifest, &chunks); err != nil {
		t.Fatal(err)
	}
	var imports []string
	for _, chunk := range chunks {
		if chunk.IsEntry && chunk.File == "app.js" {
			imports = chunk.Imports
		}
	}
	if len(imports) == 0 {
		t.Fatal("the bundle's entry imports no chunk")
	}

	body := guestClient(t).Get("/admin/login").AssertOK().Body
	for _, name := range imports {
		// The URL that the entry's import resolves to, with no ?id=, so the
		// browser fetches the chunk once.
		want := regexp.MustCompile(`<link rel="modulepreload" href="[^"]*/vendor/halogen-react/` + regexp.QuoteMeta(chunks[name].File) + `"`)
		if !want.MatchString(body) {
			t.Errorf("the page doesn't preload %s:\n%s", chunks[name].File, body)
		}
	}
}

func TestAGuestGoesToThePanelsLoginPage(t *testing.T) {
	guestClient(t).WithoutRedirects().Get("/admin").AssertRedirect("/admin/login")
}
