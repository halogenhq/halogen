package halogen_test

import (
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"
	"testing/fstest"

	"go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/doctor"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/savedviews"
	"halogenhq.dev/halogen/schema"
)

// checkup returns the findings of panel's checkup in an application whose
// local disk change sets.
func checkup(t *testing.T, panel *halogen.Panel[user], local func(disk *config.LocalDisk)) []string {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	options := laravel.Options{Packages: []laravel.Package{panel.Renderer(renderer), renderer}}
	client := laraveltest.New(t, options, laraveltest.FakeDisk("local"), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		configure := options.Configure
		options.Configure = func(cfg *config.Config, env *config.Env) {
			if configure != nil {
				configure(cfg, env)
			}
			disk := cfg.Filesystems.Disks["local"].(config.LocalDisk)
			local(&disk)
			cfg.Filesystems.Disks["local"] = disk
		}
	}))
	report, err := panel.Checkup(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return report.Findings
}

func TestTheDoctorWritesToTheFilesDiskAndFindsAPublicOne(t *testing.T) {
	writable := checkup(t, halogen.NewPanel("admin", everyone()).FilesDisk("local"), func(*config.LocalDisk) {})
	if len(writable) != 0 {
		t.Errorf("a writable files disk is found with %q", writable)
	}

	file := filepath.Join(t.TempDir(), "storage")
	if err := os.WriteFile(file, nil, 0o644); err != nil {
		t.Fatal(err)
	}
	unwritable := checkup(t, halogen.NewPanel("admin", everyone()).FilesDisk("local"), func(disk *config.LocalDisk) { disk.Root = file })
	if !slices.ContainsFunc(unwritable, func(finding string) bool {
		return strings.HasPrefix(finding, "The panel's files disk `local` can't be written to: ")
	}) {
		t.Errorf("a files disk under a file is found with %q", unwritable)
	}

	public := checkup(t, halogen.NewPanel("admin", everyone()).FilesDisk("local").AllowPublicFilesDisk(), func(*config.LocalDisk) {})
	if !slices.Equal(public, []string{"AllowPublicFilesDisk lets anyone with a link download the uploads, exports and failed import rows."}) {
		t.Errorf("a panel that allows a public files disk is found with %q", public)
	}
}

func TestANilNotificationOrSavedViewStoreLeavesItsFeatureOff(t *testing.T) {
	var notifications *databasenotifications.Notifications
	var views *savedviews.Views
	panel := halogen.NewPanel("admin", everyone()).FilesDisk("local").DatabaseNotifications(notifications).SavedViews(views)
	if findings := checkup(t, panel, func(*config.LocalDisk) {}); len(findings) != 0 {
		t.Errorf("a panel with nil stores is found with %q", findings)
	}
}

// bannerPlugin is a plugin with an asset module of the fixture renderer's
// and one of custom elements, whose settings the panel checks.
type bannerPlugin struct{}

func (bannerPlugin) ID() string           { return "banner" }
func (bannerPlugin) Schema() int          { return schema.VersionNumber }
func (bannerPlugin) CheckSettings() error { return nil }
func (bannerPlugin) Register(panel *halogen.Panel[user]) {
	files := fstest.MapFS{"banner.js": {Data: []byte("export {};\n")}, "notice.js": {Data: []byte("export {};\n")}}
	panel.AssetModules(
		halogen.NewEmbeddedAssetModule(halogentest.NewFixtureRenderer(), "banner", files, "banner.js").Schema(schema.VersionNumber),
		halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "banner", files, "notice.js").Schema(schema.VersionNumber),
	)
}

func TestTheDoctorListsThePanelsPluginsWithTheirModules(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", everyone()).Renderer(renderer).Plugins(bannerPlugin{}, otherRedirects{})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}, laraveltest.FakeDisk("local"))
	report, err := panel.Checkup(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	fixture := "fixture"
	// The test binary builds the plugins from this module's own source.
	devel := "(devel)"
	want := []doctor.Plugin{
		{
			ID: "banner", Name: "halogen_test.bannerPlugin", Version: &devel, Schema: schema.VersionNumber, Settings: "checked",
			AssetModules: []doctor.AssetModule{{Module: "banner/banner.js", Renderer: &fixture}, {Module: "banner/notice.js"}},
		},
		{ID: "redirects", Name: "halogen_test.otherRedirects", Version: &devel, Schema: 1, Settings: "none", AssetModules: []doctor.AssetModule{}},
	}
	if !reflect.DeepEqual(report.Plugins, want) {
		t.Errorf("the plugins are %+v", report.Plugins)
	}
}
