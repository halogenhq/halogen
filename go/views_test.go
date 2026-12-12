package halogen_test

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

// guestClient returns a client of an application with a panel that the
// fixture renderer draws, for a guest, who reads its login page alone.
func guestClient(t *testing.T) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", everyone()).Renderer(renderer)

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
}

func TestTheRootViewPaintsTheLoginsShellBeforeTheBundleRuns(t *testing.T) {
	response := guestClient(t).Get("/admin/login").AssertOK()
	for _, want := range []string{
		`<html lang="en" dir="ltr" class="h-full">`,
		`<div data-halogen-shell="auth" aria-hidden="true">`,
		`#app:not(:empty) ~ [data-halogen-shell] { display: none; }`,
		`/vendor/halogen-fixture/app.js?id=`,
		`/vendor/halogen-fixture/app.css?id=`,
		`/vendor/halogen-fixture/fonts.css?id=`,
	} {
		if !strings.Contains(response.Body, want) {
			t.Errorf("the login page doesn't hold %s:\n%s", want, response.Body)
		}
	}
}

func TestAnEntryThatImportsNoChunkPreloadsNothing(t *testing.T) {
	body := guestClient(t).Get("/admin/login").AssertOK().Body
	if strings.Contains(body, `rel="modulepreload"`) {
		t.Errorf("the page preloads a chunk that the entry doesn't import:\n%s", body)
	}
}

func TestAGuestGoesToThePanelsLoginPage(t *testing.T) {
	guestClient(t).WithoutRedirects().Get("/admin").AssertRedirect("/admin/login")
}
