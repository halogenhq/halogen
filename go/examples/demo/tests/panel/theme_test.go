package panel

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"

	"demo/models"
	"demo/tests"
)

func TestStaffPinThePanelToTheirPhonesInTheMagazinesColors(t *testing.T) {
	client := tests.New(t)
	login := client.Get("/admin/login").AssertOK()
	for _, tag := range []string{
		`<link rel="icon" href="/favicon.ico">`,
		`<link rel="apple-touch-icon" href="/apple-touch-icon.png">`,
		`<link rel="manifest" href="/admin/manifest.webmanifest">`,
		`<meta name="theme-color" content="#fafaf9" data-light="#fafaf9" data-dark="#10110f">`,
	} {
		if !strings.Contains(login.Body, tag) {
			t.Errorf("the login page's head has no %s", tag)
		}
	}
	// The portal has an accent of its own, and the staff's panel Halogen's.
	if strings.Contains(login.Body, ":root{--primary:") {
		t.Error("the staff's login page sets a primary color")
	}
	if signUp := client.Get("/write/register").AssertOK(); !strings.Contains(signUp.Body, ":root{--primary:") {
		t.Error("the portal's sign-up sets no primary color")
	}
	client.Get("/admin/manifest.webmanifest").AssertOK().
		AssertHeader("Content-Type", "application/manifest+json").
		AssertJSONPath("name", "The Forge").
		AssertJSONPath("theme_color", "#fafaf9")
}

func TestThePublicDeploymentSaysThatItIsTheDemo(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{"APP_ENV": "production", "APP_URL": "http://example.com"}))
	client.Get("/admin/login").AssertOK().
		AssertProp("panel.environment", map[string]any{"label": "Demo", "color": "info"})
}

func TestThePanelLoadsTheMagazinesAssetModuleAndTheme(t *testing.T) {
	login := tests.New(t).Get("/admin/login").AssertOK()
	module := regexp.MustCompile(`"/build/halogen-extensions/extensions\.js\?id=[0-9a-f]{16}"`)
	if !strings.Contains(login.Body, `<script type="importmap"`) || !module.MatchString(login.Body) {
		t.Error("the login page imports no asset module at its hash")
	}
	theme := regexp.MustCompile(`<link rel="stylesheet" href="/build/halogen/theme\.css\?id=[0-9a-f]{16}">`)
	if !theme.MatchString(login.Body) || strings.Contains(login.Body, "/vendor/halogen-react/app.css") {
		t.Error("the login page loads the renderer's stylesheet in place of the magazine's theme")
	}
}

func TestBothPanelsLayerTheHouseStyleOverTheirStylesheet(t *testing.T) {
	client := tests.New(t)
	for _, page := range []string{"/admin/login", "/write/register"} {
		body := client.Get(page).AssertOK().Body
		stylesheet, style := strings.Index(body, "/build/halogen/theme.css?id="), strings.Index(body, "/vendor/forge-theme/theme.css?id=")
		if stylesheet < 0 || style < stylesheet {
			t.Errorf("%s links the house style at %d and its stylesheet at %d", page, style, stylesheet)
		}
	}
}

func TestTheThemeAndTheAssetModuleArriveCompressedAndStayInTheBrowser(t *testing.T) {
	client := tests.New(t)
	login := client.Get("/admin/login").AssertOK()
	for path, contentType := range map[string]string{
		"/build/halogen/theme.css":                "css",
		"/build/halogen-extensions/extensions.js": "javascript",
	} {
		file, err := os.ReadFile(filepath.Join("..", "..", "public", path))
		if err != nil {
			t.Fatal(err)
		}
		url := regexp.MustCompile(regexp.QuoteMeta(path) + `\?id=[0-9a-f]{16}`).FindString(login.Body)
		plain := client.Get(url).AssertOK().
			AssertHeaderContains("Content-Type", contentType).
			AssertHeader("Cache-Control", "public, max-age=31536000, immutable").
			AssertHeaderMissing("Content-Encoding")
		if plain.Body != string(file) {
			t.Errorf("%s arrives as %d bytes, not the file's %d", path, len(plain.Body), len(file))
		}
		compressed := client.WithHeader("Accept-Encoding", "gzip, deflate, br, zstd").Get(url).AssertOK().
			AssertHeader("Content-Encoding", "gzip").
			AssertHeader("Vary", "Accept-Encoding").
			AssertHeader("ETag", plain.Header.Get("ETag"))
		if len(compressed.Body) >= len(file) {
			t.Errorf("%s's %d bytes arrive as %d", path, len(file), len(compressed.Body))
		}
		// Only the content's own hash makes the URL immutable.
		for _, stale := range []string{path, path + "?id=0000000000000000"} {
			client.Get(stale).AssertOK().AssertHeader("Cache-Control", "no-cache")
		}
	}

	// The module's chunks are named by their content, and what the panel doesn't name stays the framework's to serve.
	chunks, err := filepath.Glob(filepath.Join("..", "..", "public", "build", "halogen-extensions", "map-picker-*.js"))
	if err != nil || len(chunks) != 1 {
		t.Fatalf("the map picker's chunks are %v: %v", chunks, err)
	}
	client.Get("/build/halogen-extensions/"+filepath.Base(chunks[0])).AssertOK().
		AssertHeader("Cache-Control", "public, max-age=31536000, immutable")
	client.Get("/build/halogen-extensions/manifest.json").AssertOK()
}

func TestAWriterShowsWithTheirPortraitAndAnEditorWithTheirInitials(t *testing.T) {
	client := tests.New(t)
	author := tests.As(t, client, models.RoleAuthor).Get("/admin/forge").AssertOK()
	if url := author.Prop[*string]("auth.user.avatarUrl"); url == nil || !strings.HasPrefix(*url, "/storage/") {
		t.Errorf("the author's avatar is %v", url)
	}
	tests.As(t, client, models.RoleEditor).Get("/admin/forge").AssertOK().AssertProp("auth.user.avatarUrl", nil)
}
