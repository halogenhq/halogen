package console

import (
	"context"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

type uptime struct{}

func (uptime) ID() string  { return "uptime" }
func (uptime) Schema() int { return schema.VersionNumber }
func (uptime) Register(panel *halogen.Panel[operator]) {
	files := fstest.MapFS{"uptime.js": {Data: []byte("export {};\n")}}
	panel.AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "uptime", files, "uptime.js").Schema(schema.VersionNumber))
}

func TestTheDoctorPrintsThePanelsPluginsAndThemes(t *testing.T) {
	panel := halogen.NewPanel[operator]("admin", func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }).Renderer(halogentest.NewFixtureRenderer()).Plugins(uptime{}).
		ThemePreset(halogen.NewTheme("soft-theme", 1, fstest.MapFS{"theme.css": {}}))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator](), panel}}, laraveltest.FakeDisk("local"))

	client.Command("halogen:doctor").AssertSuccessful().
		AssertOutputContains("uptime (console.uptime)").
		AssertOutputContains("uptime/uptime.js (custom elements)").
		AssertOutputContains("none").
		AssertOutputContains("Theme contract").
		AssertOutputContains("soft-theme")
	client.Command("halogen:doctor --json").AssertSuccessful().
		AssertOutputContains(`"assetModules": [`).
		AssertOutputContains(`"module": "uptime/uptime.js",`).
		AssertOutputContains(`"renderer": null`).
		AssertOutputContains(`"settings": "none"`).
		AssertOutputContains(`"id": "soft-theme",`).
		AssertOutputContains(`"contract": 1`)
}

type customer struct{ operator }

func TestTheCommandsReadThePanelsOfEveryUserWhereverTheyAreListed(t *testing.T) {
	everyone := func() auth.Ability[customer] { return func(context.Context, *customer) error { return nil } }
	staff := halogen.NewPanel[operator]("admin", func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }).Renderer(halogentest.NewFixtureRenderer())
	store := halogen.NewPanel[customer]("store", everyone).Renderer(halogentest.NewFixtureRenderer())
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{staff, New[operator](), store}}, laraveltest.FakeDisk("local"))

	client.Command("halogen:doctor --json").AssertSuccessful().
		AssertOutputContains(`"id": "admin"`).
		AssertOutputContains(`"id": "store"`)
}
