package halogen_test

import (
	"context"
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
	return halogen.NewTheme("soft-theme", 1, fstest.MapFS{"theme.css": {Data: []byte(":root { --radius: 1rem; }\n")}}).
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
		ThemePreset(halogen.NewTheme("halogen-soft", 1, fstest.MapFS{"theme.css": {}})).
		ThemePreset(halogen.NewTheme("bare", 1, fstest.MapFS{"fonts/inter.woff2": {}})).
		ThemePreset(halogen.NewTheme("tests", 1, fstest.MapFS{"theme.css": {}})).
		AssetModules(testModule(renderer)).Check()
	for _, want := range []string{
		`the admin panel's theme "halogen-soft" isn't a plain name of its own`,
		"the admin panel's theme bare has no theme.css among its files",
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
		ThemePreset(halogen.NewTheme("behind", 0, files)).
		ThemePreset(halogen.NewTheme("ahead", 2, files)).
		ThemePreset(soft()).Check()
	for _, want := range []string{
		"the admin panel's theme behind targets version 0 of the theme contract, but this Halogen draws version 1: update the theme to its release for version 1",
		"the admin panel's theme ahead targets version 2 of the theme contract, but this Halogen draws version 1: update Halogen to a release that draws version 2, or take the theme's release for version 1",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
	if err != nil && strings.Contains(err.Error(), "soft-theme") {
		t.Errorf("the boot refuses a theme for its own version:\n%v", err)
	}
}
