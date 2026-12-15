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

// uptime is a plugin with a custom-element module.
type uptime struct{}

func (uptime) ID() string  { return "uptime" }
func (uptime) Schema() int { return schema.VersionNumber }
func (uptime) Register(panel *halogen.Panel[operator]) {
	files := fstest.MapFS{"uptime.js": {Data: []byte("export {};\n")}}
	panel.AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "uptime", files, "uptime.js").Schema(schema.VersionNumber))
}

func TestTheDoctorPrintsThePanelsPlugins(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel[operator]("admin", func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }).Renderer(renderer).Plugins(uptime{})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{renderer, panel}, Commands: Commands(panel)}, laraveltest.FakeDisk("local"))

	client.Command("halogen:doctor").AssertSuccessful().
		AssertOutputContains("uptime (console.uptime)").
		AssertOutputContains("uptime/uptime.js (custom elements)").
		AssertOutputContains("none")
	client.Command("halogen:doctor --json").AssertSuccessful().
		AssertOutputContains(`"assetModules": [`).
		AssertOutputContains(`"module": "uptime/uptime.js",`).
		AssertOutputContains(`"renderer": null`).
		AssertOutputContains(`"settings": "none"`)
}
