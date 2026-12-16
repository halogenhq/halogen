package halogen_test

import (
	"context"
	"encoding/json/v2"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"sync"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/console"
	"halogenhq.dev/halogen/halogentest"
)

const (
	drawn      = `{"head": ["<title data-inertia=\"title\">Dashboard</title>"], "body": "<div data-server-rendered=\"true\" id=\"app\">Drawn on the server</div>"}`
	appShell   = `<div data-halogen-shell="app"`
	staleFiles = "`bootstrap/ssr` lacks this build's pages"
	// The address of a server that a command needs none of.
	unasked = "http://127.0.0.1:13714"
)

type askedPage struct {
	Component string `json:"component"`
	Version   string `json:"version"`
	Props     struct {
		Panel struct {
			CatalogURL string `json:"catalogUrl"`
		} `json:"panel"`
	} `json:"props"`
}

// askedServer stands in for Inertia's SSR server: it gives every page the same
// answer and keeps the pages that it was asked for.
type askedServer struct {
	url   string
	mu    sync.Mutex
	pages []askedPage
}

func answering(t *testing.T, status int, answer string) *askedServer {
	t.Helper()
	asked := &askedServer{}
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		var page askedPage
		if err := json.UnmarshalRead(r.Body, &page); err != nil || r.URL.Path != "/render" {
			t.Errorf("the server was asked for %s: %v", r.URL.Path, err)
		}
		asked.mu.Lock()
		asked.pages = append(asked.pages, page)
		asked.mu.Unlock()
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(status)
		_, _ = io.WriteString(w, answer)
	}))
	t.Cleanup(server.Close)
	asked.url = server.URL

	return asked
}

func (s *askedServer) components() []string {
	s.mu.Lock()
	defer s.mu.Unlock()
	components := []string{}
	for _, page := range s.pages {
		components = append(components, page.Component)
	}

	return components
}

func staffPanel(id string, renderer halogen.Renderer) *halogen.Panel[member] {
	return halogen.NewPanel(id, func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer)
}

func ssrClient(t *testing.T, base, url string, enabled bool, renderer laravel.Package, panels ...*halogen.Panel[member]) *laraveltest.Client {
	t.Helper()
	packages := []laravel.Package{renderer}
	for _, panel := range panels {
		packages = append(packages, panel)
	}

	return laraveltest.New(t, laravel.Options{
		Packages: packages,
		Commands: console.Commands(panels...),
		Configure: func(cfg *config.Config, _ *config.Env) {
			cfg.App.BasePath, cfg.Inertia.SSR, cfg.Inertia.SSRURL = base, enabled, url
		},
	}, laraveltest.FakeDisk("local"))
}

func TestAPanelAsksTheSSRServerForItsPagesOnlyWithSSR(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	for name, test := range map[string]struct {
		panel   *halogen.Panel[member]
		enabled bool
		asked   []string
	}{
		"by default":          {staffPanel("admin", renderer), true, []string{}},
		"with SSR":            {staffPanel("admin", renderer).SSR(), true, []string{"Halogen/Dashboard"}},
		"without INERTIA_SSR": {staffPanel("admin", renderer).SSR(), false, []string{}},
	} {
		t.Run(name, func(t *testing.T) {
			server := answering(t, http.StatusOK, drawn)
			client := ssrClient(t, t.TempDir(), server.url, test.enabled, renderer, test.panel)
			body := client.ActingAs(&member{ID: 1}).Get("/admin").AssertOK().Body
			if asked := server.components(); !reflect.DeepEqual(asked, test.asked) {
				t.Errorf("the server was asked for %v, not %v", asked, test.asked)
			}
			if len(test.asked) == 0 {
				if !strings.Contains(body, appShell) || strings.Contains(body, "Drawn on the server") {
					t.Errorf("the page isn't the painted shell:\n%s", body)
				}
				return
			}
			if !strings.Contains(body, "Drawn on the server") || strings.Contains(body, "data-halogen-shell") || strings.Count(body, "<title") != 1 {
				t.Errorf("the page isn't the server's alone:\n%s", body)
			}
		})
	}
}

func TestAGuestsPageStaysInTheBrowser(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	server := answering(t, http.StatusOK, drawn)
	client := ssrClient(t, t.TempDir(), server.url, true, renderer, staffPanel("admin", renderer).SSR())
	body := client.Get("/admin/login").AssertOK().Body
	if !strings.Contains(body, "data-halogen-login") || len(server.components()) != 0 {
		t.Errorf("the login page is the server's, which was asked for %v:\n%s", server.components(), body)
	}
}

func TestAFailedRenderAnswersWithThePaintedShell(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	for name, answer := range map[string]struct {
		status int
		body   string
	}{
		"thrown":   {http.StatusInternalServerError, `{"error": "document is not defined"}`},
		"declined": {http.StatusOK, "null"},
	} {
		t.Run(name, func(t *testing.T) {
			server := answering(t, answer.status, answer.body)
			client := ssrClient(t, t.TempDir(), server.url, true, renderer, staffPanel("admin", renderer).SSR())
			body := client.ActingAs(&member{ID: 1}).Get("/admin").AssertOK().Body
			if !strings.Contains(body, appShell) || len(server.components()) != 1 {
				t.Errorf("the page isn't the painted shell, after the server was asked for %v:\n%s", server.components(), body)
			}
		})
	}
}

func TestTheCommandWritesTheServerOfEveryPanelWithSSR(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	server := answering(t, http.StatusOK, drawn)
	base := t.TempDir()
	write := staffPanel("write", renderer).Path("/write").Translations("vi", []byte(vietnamese)).SSR()
	client := ssrClient(t, base, server.url, true, renderer, staffPanel("admin", renderer).SSR(), write, staffPanel("desk", renderer).Path("/desk"))
	client.Command("halogen:doctor").AssertErrorOutputContains(staleFiles)

	client.Command("halogen:ssr").AssertSuccessful()

	read := func(file string) string {
		content, err := os.ReadFile(filepath.Join(base, "bootstrap", "ssr", file))
		if err != nil {
			t.Fatal(err)
		}
		return string(content)
	}
	if app := read("app.js"); app != "import { serve } from './halogen.js';\n\nawait serve();\n" {
		t.Errorf("app.js is %q", app)
	}
	bundled, err := renderer.Bundle().Assets.Open("ssr.js")
	if err != nil {
		t.Fatal(err)
	}
	if content, err := io.ReadAll(bundled); err != nil || read("halogen.js") != string(content) {
		t.Errorf("halogen.js is %q: %v", read("halogen.js"), err)
	}
	var written struct {
		Messages map[string]map[string]string `json:"messages"`
		Versions []string                     `json:"versions"`
	}
	if err := json.Unmarshal([]byte(read("halogen.json")), &written); err != nil {
		t.Fatal(err)
	}
	if len(written.Messages) != 3 {
		t.Errorf("the server has the messages of %d locales, not of the two panels' three", len(written.Messages))
	}

	// A page names its messages and its version as the server knows them.
	client.ActingAs(&member{ID: 1}).Get("/write").AssertOK()
	page := server.pages[0]
	if written.Messages[page.Props.Panel.CatalogURL]["layout.direction"] != "ltr" || !strings.Contains(strings.Join(written.Versions, ","), page.Version) {
		t.Errorf("the server doesn't know the page at %s of %s", page.Version, page.Props.Panel.CatalogURL)
	}
	result := client.Command("halogen:doctor")
	if strings.Contains(result.ErrorOutput, staleFiles) {
		t.Errorf("the doctor reports the files that the command wrote:\n%s", result.ErrorOutput)
	}
}

func TestTheCommandKeepsTheApplicationsOwnServer(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	base := t.TempDir()
	own := "import { render } from './halogen.js';\n"
	file := filepath.Join(base, "bootstrap", "ssr", "app.js")
	if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(file, []byte(own), 0o644); err != nil {
		t.Fatal(err)
	}

	ssrClient(t, base, unasked, true, renderer, staffPanel("admin", renderer).SSR()).Command("halogen:ssr").AssertSuccessful().
		AssertErrorOutputContains("`bootstrap/ssr/app.js` is the application's own")

	if content, err := os.ReadFile(file); err != nil || string(content) != own {
		t.Errorf("app.js is %q: %v", content, err)
	}
}

func TestTheCommandFailsWhenNoPanelRendersOnTheServer(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	ssrClient(t, t.TempDir(), unasked, true, renderer, staffPanel("admin", renderer)).Command("halogen:ssr").AssertFailed().
		AssertErrorOutputContains("no panel renders on the server: add SSR() to one")
}

// browserOnly is the fixture without its server module.
type browserOnly struct{ *halogentest.FixtureRenderer }

func (r browserOnly) Bundle() halogen.RendererBundle {
	built := r.FixtureRenderer.Bundle()
	assets := fstest.MapFS{}
	for name, file := range built.Assets.(fstest.MapFS) {
		if name != "ssr.js" {
			assets[name] = file
		}
	}
	built.Assets = assets

	return built
}

func TestARendererWithoutAServerModuleFailsTheBootWithSSR(t *testing.T) {
	renderer := browserOnly{halogentest.NewFixtureRenderer()}
	if err := staffPanel("admin", renderer).Check(); err != nil {
		t.Errorf("a panel without SSR doesn't boot: %v", err)
	}
	err := staffPanel("admin", renderer).SSR().Check()
	if err == nil || !strings.Contains(err.Error(), "the renderer fixture's bundle has no ssr.js") {
		t.Errorf("the panel with SSR answers %v", err)
	}
}
