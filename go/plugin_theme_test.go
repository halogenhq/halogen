package halogen_test

import (
	"context"
	"regexp"
	"strings"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

func soft() *halogen.Theme {
	return halogen.NewTheme("soft-theme", 3, fstest.MapFS{"theme.css": {Data: []byte(":root { --radius: 1rem; }\n")}}).
		Density(schema.DensityCompact).Colors(halogen.NewColors().Primary("#7c3aed"))
}

func TestAThemePresetLayersOverTheRenderersStylesheetOnce(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	theme := soft()
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).
		ThemePreset(theme).ThemePreset(theme)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	page := client.Get("/admin/login").AssertOK().AssertProp("panel.density", "compact")
	body := page.Body
	link := strings.Index(body, "/vendor/soft-theme/theme.css?id=")
	if strings.Count(body, "/vendor/soft-theme/theme.css?id=") != 1 || link < strings.Index(body, "app.css") {
		t.Errorf("the theme isn't linked once after the renderer's stylesheet:\n%s", body)
	}
	if colors := strings.Index(body, "--primary-foreground:"); colors < link {
		t.Errorf("the theme's colors don't follow its stylesheet:\n%s", body)
	}
	client.Get("/vendor/soft-theme/theme.css").AssertOK()

	compact := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).
		Density(schema.DensityComfortable).ThemePreset(soft())
	laraveltest.New(t, laravel.Options{Packages: []laravel.Package{compact}}).
		Get("/admin/login").AssertOK().AssertProp("panel.density", "comfortable")
}

func TestAPanelRefusesThemesItCantServe(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	err := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(renderer).
		ThemePreset(halogen.NewTheme("halogen-soft", 3, fstest.MapFS{"theme.css": {}})).
		ThemePreset(halogen.NewTheme("bare", 3, fstest.MapFS{"fonts/inter.woff2": {}})).
		ThemePreset(halogen.NewTheme("tests", 3, fstest.MapFS{"theme.css": {}})).
		AssetModules(testModule(renderer)).Check()
	for _, want := range []string{
		`the admin panel's theme halogen-soft: its ID "halogen-soft" isn't a plain name of its own`,
		"the admin panel's theme bare: its files have no theme.css: embed the directory that holds it",
		"the admin panel's theme tests takes the namespace of an asset module",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
}

func TestAPanelRefusesAThemeForAnotherVersionOfTheThemeContract(t *testing.T) {
	files := fstest.MapFS{"theme.css": {}}
	err := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).Renderer(halogentest.NewFixtureRenderer()).
		ThemePreset(halogen.NewTheme("behind", 2, files)).
		ThemePreset(halogen.NewTheme("ahead", 4, files)).
		ThemePreset(soft()).Check()
	for _, want := range []string{
		"the admin panel's theme behind: it targets version 2 of the theme contract, but this Halogen draws version 3: update the theme to its release for version 3",
		"the admin panel's theme ahead: it targets version 4 of the theme contract, but this Halogen draws version 3: update Halogen to a release that draws version 4, or take the theme's release for version 3",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
	if err != nil && strings.Contains(err.Error(), "soft-theme") {
		t.Errorf("the boot refuses a theme for its own version:\n%v", err)
	}
}

func TestAPanelRefusesAThemeThatLoadsWhatItCantServe(t *testing.T) {
	theme := halogen.NewTheme("remote", 3, fstest.MapFS{"theme.css": {Data: []byte(
		"@import url(missing.css);\n@font-face { font-family: Remote; src: url(https://fonts.example.com/remote.woff2); }\n")}})
	everyone := func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }
	boot := func(panel *halogen.Panel[member]) string {
		err := panel.Renderer(halogentest.NewFixtureRenderer()).ThemePreset(theme).Check()
		if err == nil {
			t.Fatal("the panel boots")
		}

		return err.Error()
	}
	const (
		missing = "halogen: the admin panel's theme remote: theme.css loads missing.css, but the theme's files have no missing.css: embed it"
		remote  = "halogen: the admin panel's theme remote: theme.css loads https://fonts.example.com/remote.woff2 from an origin that the panel's Content Security Policy doesn't allow for font-src: " +
			"embed the file in the theme, or allow the origin with the panel's ContentSecurityPolicy(halogen.DirectiveFontSrc, ...)"
	)
	if err := boot(halogen.NewPanel("admin", everyone)); !strings.Contains(err, missing) || !strings.Contains(err, remote) {
		t.Errorf("the boot refuses with\n%s", err)
	}
	allowed := halogen.NewPanel("admin", everyone).ContentSecurityPolicy(halogen.DirectiveFontSrc, "https://fonts.example.com")
	if err := boot(allowed); !strings.Contains(err, missing) || strings.Contains(err, "fonts.example.com") {
		t.Errorf("the boot of a panel that allows the origin refuses with\n%s", err)
	}
}

func TestAChangeToAStylesheetThatAThemeImportsChangesTheAssetVersion(t *testing.T) {
	version := func(radius string) string {
		theme := halogen.NewTheme("soft-theme", 3, fstest.MapFS{
			"theme.css":  {Data: []byte("@import url('tokens.css');\n")},
			"tokens.css": {Data: []byte(":root { --radius: " + radius + "; }\n")},
		})
		panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
			Renderer(halogentest.NewFixtureRenderer()).ThemePreset(theme)

		page := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).Get("/admin/login").AssertOK()

		return regexp.MustCompile(`"version":"[0-9a-f]{16}"`).FindString(page.Body)
	}
	if before := version("0.5rem"); before == "" || before == version("0.75rem") {
		t.Error("a deploy with another imported stylesheet keeps the asset version")
	}
}
