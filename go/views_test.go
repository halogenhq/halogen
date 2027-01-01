package halogen_test

import (
	"net/url"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func guestClient(t *testing.T) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", everyone).Renderer(renderer)

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
}

func TestTheRootViewPaintsTheLoginsShellBeforeTheBundleRuns(t *testing.T) {
	response := guestClient(t).Get("/admin/login").AssertOK()
	for _, want := range []string{
		`<html lang="en" dir="ltr" class="h-full" data-appearance="system">`,
		// The safe areas' insets are 0 on iOS unless the page covers the whole screen.
		`<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">`,
		`<div data-halogen-shell="auth" data-halogen-auth-page>`,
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

// linked returns what body links with the attributes kind, in order: a file of
// the fixture's bundle by its path there, and any other by its URL.
func linked(body, kind string) []string {
	var files []string
	for _, tag := range strings.Split(body, `<link `+kind+` href="`)[1:] {
		href, _, _ := strings.Cut(tag, `"`)
		if _, file, ok := strings.Cut(href, "/vendor/halogen-fixture/"); ok {
			href = file
		}
		files = append(files, href)
	}

	return files
}

func TestTheFirstPagePreloadsItsMessagesThenTheChunksOfTheEntryAndOfItsPage(t *testing.T) {
	body := guestClient(t).Get("/admin/login").AssertOK().Body
	got := linked(body, `rel="modulepreload"`)
	if len(got) == 0 || !strings.HasPrefix(got[0], "/admin/lang/en.js?id=") {
		t.Fatalf("the login page preloads %v, and not its messages first", got)
	}
	want := []string{"assets/shell.js", "assets/Auth-Login.js", "assets/form.js"}
	if got := got[1:]; !slices.Equal(got, want) {
		t.Errorf("the login page preloads %v, not %v with no ?id=", got, want)
	}
}

// A guest's next page is one of the panel's: the login page has the chunk of
// each, but no guest page's, nor the error page's, nor the shared chunk, which
// it preloads, nor the screens', which load on intent.
func TestTheFirstPagePrefetchesThePanelsOtherPages(t *testing.T) {
	body := guestClient(t).Get("/admin/login").AssertOK().Body
	want := []string{
		"assets/Dashboard.js",
		"assets/Pages-Show.js",
		"assets/Resources-Index.js",
		"assets/Resources-Create.js",
		"assets/Resources-Edit.js",
		"assets/Resources-View.js",
		"assets/Resources-Related.js",
		"assets/Activity-Index.js",
	}
	if got := linked(body, `rel="prefetch" as="script" crossorigin`); !slices.Equal(got, want) {
		t.Errorf("the login page prefetches %v, not %v", got, want)
	}
}

func TestTheRootViewPaintsARightToLeftLocaleRightToLeft(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", everyone).Renderer(renderer).
		Locale("ar").
		Translations("ar", []byte(`{"layout.direction": "rtl", "auth.login.fields.password": "كلمة المرور"}`))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	response := client.Get("/admin/login").AssertOK().AssertProp("panel.locale", "ar")
	if want := `<html lang="ar" dir="rtl"`; !strings.Contains(response.Body, want) {
		t.Errorf("the login page doesn't hold %s:\n%s", want, response.Body)
	}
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
		for _, tag := range []string{`<meta property="csp-nonce" nonce="` + nonce + `">`, `<script type="module" data-cfasync="false" src="`, `app.js?id=`, `nonce="` + nonce + `"></script>`} {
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

func TestAnOpenPageReloadsWithTheApplicationWhileViteRunsInDebugMode(t *testing.T) {
	base := t.TempDir()
	if err := os.Mkdir(filepath.Join(base, "public"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(base, "public", "hot"), []byte("http://[::1]:5173\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	for _, debug := range []bool{true, false} {
		panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer())
		response := laraveltest.New(t, laravel.Options{
			Packages:  []laravel.Package{panel},
			Configure: func(cfg *config.Config, _ *config.Env) { cfg.App.BasePath, cfg.App.Debug = base, debug },
		}).Get("/admin/login").AssertOK()
		if policy := response.Header.Get("Content-Security-Policy"); strings.Contains(policy, "connect-src 'self' ws:;") != debug {
			t.Errorf("with debug %t, the policy is %q", debug, policy)
		}
		for _, want := range []string{`<script type="module" src="http://[::1]:5173/@vite/client" nonce="`, "laravel:reload"} {
			if strings.Contains(response.Body, want) != debug {
				t.Errorf("with debug %t, the page holds %s: %t", debug, want, !debug)
			}
		}
	}
}

func TestTheRootViewDrawsALoginFormThatLogsInBeforeTheBundleRuns(t *testing.T) {
	guest := guestClient(t).NewBrowser()
	page := guest.Get("/admin/login").AssertOK()
	for _, want := range []string{
		`<form class="card" method="post" action="http://example.com/admin/login" data-halogen-login>`,
		`<input type="hidden" name="_token" value="`,
		`<h1>Log in to your account</h1>`,
		`<label for="halogen-login-email">Email address</label>`,
		`<input id="halogen-login-email" name="email" type="email" autocomplete="username" required autofocus value="">`,
		`<label for="halogen-login-password">Password</label>`,
		`<input name="remember" type="checkbox" value="1">`,
		`<button type="submit">Log in</button>`,
	} {
		if !strings.Contains(page.Body, want) {
			t.Errorf("the login page doesn't hold %s:\n%s", want, page.Body)
		}
	}

	token := strings.SplitN(strings.SplitN(page.Body, `name="_token" value="`, 2)[1], `"`, 2)[0]
	refused := guest.From("/admin/login").Post("/admin/login", url.Values{"_token": {token}, "email": {"ada at example"}, "password": {"secret"}, "remember": {"1"}}).AssertOK()
	for _, want := range []string{
		`value="ada at example" aria-invalid="true" aria-describedby="halogen-login-error">`,
		`<p id="halogen-login-error" class="error">`,
		`<input name="remember" type="checkbox" value="1" checked>`,
	} {
		if !strings.Contains(refused.Body, want) {
			t.Errorf("the refused login's page doesn't hold %s:\n%s", want, refused.Body)
		}
	}
}
