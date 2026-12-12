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
		`<html lang="en" dir="ltr" class="h-full" data-appearance="system">`,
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

func TestTheFirstPagePreloadsTheChunksOfTheEntryAndOfItsPage(t *testing.T) {
	body := guestClient(t).Get("/admin/login").AssertOK().Body
	var preloads []string
	for _, tag := range strings.Split(body, `<link rel="modulepreload" href="`)[1:] {
		href, _, _ := strings.Cut(tag, `"`)
		preloads = append(preloads, href)
	}
	want := []string{"assets/shell.js", "assets/Auth-Login.js", "assets/form.js"}
	if len(preloads) != len(want) {
		t.Fatalf("the login page preloads %v, not %v", preloads, want)
	}
	for i, file := range want {
		if !strings.HasSuffix(preloads[i], "/vendor/halogen-fixture/"+file) {
			t.Errorf("the login page's preload %d is %s, not %s with no ?id=", i, preloads[i], file)
		}
	}
}

func TestTheRootViewPaintsARightToLeftLocaleRightToLeft(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", everyone()).Renderer(renderer).
		Locale("ar").
		Translations("ar", []byte(`{"layout.direction": "rtl", "auth.login.fields.password": "كلمة المرور"}`))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})

	response := client.Get("/admin/login").AssertOK().AssertProp("panel.locale", "ar")
	if want := `<html lang="ar" dir="rtl"`; !strings.Contains(response.Body, want) {
		t.Errorf("the login page doesn't hold %s:\n%s", want, response.Body)
	}
}

func TestAGuestGoesToThePanelsLoginPage(t *testing.T) {
	guestClient(t).WithoutRedirects().Get("/admin").AssertRedirect("/admin/login")
}

func TestEveryResponseCarriesThePolicyWithTheNonceOfItsTags(t *testing.T) {
	client := guestClient(t)
	nonces := map[string]bool{}
	for range 2 {
		response := client.Get("/admin/login").AssertOK()
		policy := response.Header.Get("Content-Security-Policy")
		_, rest, ok := strings.Cut(policy, "script-src 'nonce-")
		nonce, _, _ := strings.Cut(rest, "'")
		if !ok || nonce == "" {
			t.Fatalf("the policy has no nonce: %q", policy)
		}
		for _, tag := range []string{`<meta property="csp-nonce" nonce="` + nonce + `">`, `app.js?id=`, `nonce="` + nonce + `"></script>`} {
			if !strings.Contains(response.Body, tag) {
				t.Errorf("the page doesn't hold %s:\n%s", tag, response.Body)
			}
		}
		nonces[nonce] = true
	}
	if len(nonces) != 2 {
		t.Errorf("two requests share the nonce %v", nonces)
	}
	client.WithoutRedirects().Get("/admin").AssertHeaderPresent("Content-Security-Policy")
}
