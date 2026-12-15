package halogen_test

import (
	"bufio"
	"compress/gzip"
	"context"
	"encoding/json/v2"
	"io"
	"net/http"
	"net/http/httptest"
	"regexp"
	"slices"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/crypt"
	"go.laravel.com/laraveltest"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

var rows = strings.Repeat("id,title\n", 100)

// The stream at /progress sends its second line once the first has arrived.
func compressedPanel(arrived <-chan struct{}) []laravel.Package {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(renderer).
		Routes(func(route *routing.Router) {
			route.Get("/status", func(*web.Request) *web.Response { return web.JSON(map[string]string{"rows": rows}) })
			route.Get("/chart.png", func(*web.Request) *web.Response { return web.Text(rows).WithHeader("Content-Type", "image/png") })
			route.Get("/inter.woff2", func(*web.Request) *web.Response { return web.Text(rows).WithHeader("Content-Type", "font/woff2") })
			route.Get("/rows.csv", func(*web.Request) *web.Response {
				return web.Text(rows).WithHeader("Content-Type", "text/csv; charset=utf-8")
			})
			route.Get("/export", func(*web.Request) *web.Response {
				return web.StreamDownload("rows.csv", func(w io.Writer) error {
					_, err := io.WriteString(w, rows)
					return err
				})
			})
			route.Get("/events", func(*web.Request) *web.Response {
				return web.Events(slices.Values([]web.Event{{Data: rows}}))
			})
			route.Get("/progress", func(*web.Request) *web.Response {
				return web.Stream(func(w io.Writer) error {
					if _, err := io.WriteString(w, "started\n"); err != nil {
						return err
					}
					<-arrived
					_, err := io.WriteString(w, "finished\n")
					return err
				})
			})
		})

	return []laravel.Package{panel, renderer}
}

func gunzip(t *testing.T, body string) string {
	t.Helper()
	reader, err := gzip.NewReader(strings.NewReader(body))
	if err != nil {
		t.Fatalf("the body isn't gzip: %v", err)
	}
	plain, err := io.ReadAll(reader)
	if err != nil {
		t.Fatal(err)
	}

	return string(plain)
}

func TestAPanelsDocumentsAndJSONArriveCompressed(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Packages: compressedPanel(nil)})
	compressed := client.WithHeader("Accept-Encoding", "gzip, deflate, br, zstd")
	document := compressed.Get("/admin/login").AssertOK().AssertHeader("Content-Encoding", "gzip")
	_, nonce, ok := strings.Cut(document.Header.Get("Content-Security-Policy"), "'nonce-")
	nonce, _, _ = strings.Cut(nonce, "'")
	if html := gunzip(t, document.Body); !ok || !strings.Contains(html, `nonce="`+nonce+`"`) {
		t.Errorf("the document's scripts don't carry its policy's nonce %q:\n%s", nonce, html)
	}

	version := regexp.MustCompile(`"version":"([0-9a-f]{16})"`).FindStringSubmatch(client.Get("/admin/login").AssertOK().Body)
	if version == nil {
		t.Fatal("the document's page has no version")
	}
	visit := compressed.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version[1]).
		Get("/admin/login").AssertOK().AssertHeader("Content-Encoding", "gzip")
	vary := strings.Join(visit.Header.Values("Vary"), ", ")
	if !strings.Contains(vary, "X-Inertia") || !strings.Contains(vary, "Accept-Encoding") {
		t.Errorf("a visit varies by %q, not by X-Inertia and Accept-Encoding", vary)
	}
	var page struct {
		Component string `json:"component"`
	}
	if err := json.Unmarshal([]byte(gunzip(t, visit.Body)), &page); err != nil || page.Component != string(schema.PageComponentAuthLogin) {
		t.Errorf("the visit's page is %q: %v", page.Component, err)
	}

	if body := gunzip(t, compressed.Get("/admin/status").AssertOK().AssertHeader("Content-Encoding", "gzip").Body); !strings.Contains(body, "id,title") {
		t.Errorf("the JSON reads back as %q", body)
	}
	if plain := client.Get("/admin/status").AssertOK().AssertHeaderMissing("Content-Encoding"); !strings.Contains(plain.Header.Get("Vary"), "Accept-Encoding") {
		t.Errorf("the plain JSON varies by %q, not by Accept-Encoding", plain.Header.Values("Vary"))
	}
}

func TestAPanelsImagesFontsDownloadsAndStreamsArriveAsTheyAre(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Packages: compressedPanel(nil)}).WithHeader("Accept-Encoding", "gzip, deflate, br, zstd")
	for _, path := range []string{"chart.png", "inter.woff2", "rows.csv", "export"} {
		if body := client.Get("/admin/" + path).AssertOK().AssertHeaderMissing("Content-Encoding").Body; body != rows {
			t.Errorf("%s arrives as %d bytes, not %d", path, len(body), len(rows))
		}
	}
	if body := client.Get("/admin/events").AssertOK().AssertHeaderMissing("Content-Encoding").Body; !strings.Contains(body, "id,title") {
		t.Errorf("the events arrive as %q", body)
	}
}

func TestAStreamedResponseArrivesAsItIsWritten(t *testing.T) {
	arrived := make(chan struct{})
	app, err := laravel.New(laravel.Options{
		Packages: compressedPanel(arrived),
		Env: config.NewEnv(map[string]string{
			"APP_ENV":        string(config.Testing),
			"APP_KEY":        crypt.GenerateKey(crypt.AES256CBC),
			"CACHE_STORE":    "memory",
			"SESSION_DRIVER": "memory",
		}),
	})
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = app.Close() }()
	server := httptest.NewServer(app)
	defer server.Close()

	// A line held back would end the request at the deadline.
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()
	request, err := http.NewRequestWithContext(ctx, http.MethodGet, server.URL+"/admin/progress", nil)
	if err != nil {
		t.Fatal(err)
	}
	request.Header.Set("Accept-Encoding", "gzip")
	response, err := server.Client().Do(request)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = response.Body.Close() }()
	if encoding := response.Header.Get("Content-Encoding"); encoding != "" {
		t.Errorf("the stream arrives as %q", encoding)
	}
	lines := bufio.NewReader(response.Body)
	first, err := lines.ReadString('\n')
	close(arrived)
	if err != nil || first != "started\n" {
		t.Fatalf("the first line arrives as %q before the second is written: %v", first, err)
	}
	if rest, err := io.ReadAll(lines); err != nil || string(rest) != "finished\n" {
		t.Errorf("the stream ends with %q: %v", rest, err)
	}
}
