package console

import (
	"context"
	"strings"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/advisories"
	"halogenhq.dev/halogen/internal/doctor"
	"halogenhq.dev/halogen/schema"
)

type uptime struct{}

func (uptime) ID() string  { return "uptime" }
func (uptime) Schema() int { return schema.VersionNumber }
func (uptime) Register(panel *halogen.Panel[operator]) {
	files := fstest.MapFS{"uptime.js": {Data: []byte("export {};\n")}}
	panel.AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "uptime", files, "uptime.js").Schema(schema.VersionNumber))
}

func TestTheDoctorPrintsThePanelsPluginsThemesAndIconSets(t *testing.T) {
	panel := halogen.NewPanel[operator]("admin", func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }).Renderer(halogentest.NewFixtureRenderer()).Plugins(uptime{}).
		ThemePreset(halogen.NewTheme("soft-theme", 3, fstest.MapFS{"theme.css": {}})).
		IconSet(halogen.NewIconSet("doctor-icons", []byte(`{"doctor-icons-mark": [["circle", {"cx": "12", "cy": "12", "r": "8"}]]}`)))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator](), panel}}, laraveltest.FakeDisk("local"))

	client.Command("halogen:doctor").AssertSuccessful().
		AssertOutputContains("uptime (console.uptime)").
		AssertOutputContains("uptime/uptime.js (custom elements)").
		AssertOutputContains("none").
		AssertOutputContains("Theme contract").
		AssertOutputContains("soft-theme").
		AssertOutputContains("Icon set").
		AssertOutputContains("doctor-icons")
	client.Command("halogen:doctor --json").AssertSuccessful().
		AssertOutputContains(`"assetModules": [`).
		AssertOutputContains(`"module": "uptime/uptime.js",`).
		AssertOutputContains(`"renderer": null`).
		AssertOutputContains(`"settings": "none"`).
		AssertOutputContains(`"id": "soft-theme",`).
		AssertOutputContains(`"contract": 3`).
		AssertOutputContains(`"iconSets": [`).
		AssertOutputContains(`"id": "doctor-icons"`)
}

func TestTheDoctorListsTheColorsThatALookLeavesHardToRead(t *testing.T) {
	panel := func() *halogen.Panel[operator] {
		return halogen.NewPanel[operator]("admin", func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }).Renderer(halogentest.NewFixtureRenderer())
	}
	faded := fstest.MapFS{"theme.css": {Data: []byte(":root { --muted-foreground: #a3a6ad; }")}}
	const pair = "--muted-foreground on --background is "
	command := func(panel *halogen.Panel[operator]) *laraveltest.CommandResult {
		client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator](), panel}}, laraveltest.FakeDisk("local"))

		return client.Command("halogen:doctor").AssertSuccessful()
	}

	command(panel().ThemePreset(halogen.NewTheme("faded-theme", 3, faded)).DefaultThemeMode(schema.ThemeModeLight).WithoutThemeSwitcher()).
		AssertOutputContains("Colors that are hard to read").
		AssertOutputContains(pair).
		AssertOutputMissing("in dark mode")
	// Halogen's own look keeps the rules, so the renderer's stylesheet alone isn't measured.
	command(panel()).AssertOutputMissing(pair)
}

func TestTheDoctorNamesALanguageWithoutMessages(t *testing.T) {
	panel := halogen.NewPanel[operator]("admin", func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }).Renderer(halogentest.NewFixtureRenderer()).Locale("pt_BR")
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator](), panel}}, laraveltest.FakeDisk("local"))

	client.Command("halogen:doctor").AssertSuccessful().
		AssertErrorOutputContains("The panel's locale pt-BR has no messages: add them to lang/pt_BR.json with halogen:lang pt_BR")
}

func TestAChoiceThatTheCodeStatesStopsNoRelease(t *testing.T) {
	chosen := func() *halogen.Panel[operator] {
		return halogen.NewPanel[operator]("admin", func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }).
			Renderer(halogentest.NewFixtureRenderer()).WithoutHistoryEncryption().AllowPublicFilesDisk()
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator](), chosen()}}, laraveltest.FakeDisk("local"))
	client.Command("halogen:doctor --strict").AssertSuccessful().
		AssertErrorOutputContains("WithoutHistoryEncryption lets a browser's history restore the pages").
		AssertErrorOutputContains("AllowPublicFilesDisk lets anyone with a link download").
		AssertErrorOutputContains("No problems found.")

	client = laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator](), chosen().Locale("pt_BR")}}, laraveltest.FakeDisk("local"))
	client.Command("halogen:doctor --strict").AssertExitCode(1).AssertErrorOutputContains("1 problem found.")
}

func TestAResourcesChoiceCountsAsNoProblem(t *testing.T) {
	report := doctor.Report{
		Findings:  []doctor.Finding{doctor.Choice("stated"), doctor.Advice("unsafe")},
		Resources: []doctor.Resource{{Findings: []doctor.Finding{doctor.Choice("stated"), doctor.Blocker("missing")}}},
	}
	if count := report.Count(); count != 2 {
		t.Errorf("the report counts %d problems, not 2", count)
	}
}

func TestTheDoctorReadsTheDirectorysAdvisoriesOnlyWhenAsked(t *testing.T) {
	panel := halogen.NewPanel[operator]("admin", func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }).Renderer(halogentest.NewFixtureRenderer()).Plugins(uptime{})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator](), panel}}, laraveltest.FakeDisk("local"))
	directory := httpclienttest.New(client).
		Respond(advisories.URL, httpclienttest.Text("")).
		PreventStrayRequests()

	client.Command("halogen:doctor").AssertSuccessful()
	directory.AssertNothingSent()

	// The test's own module has no version, which no advisory names.
	client.Command("halogen:doctor --advisories").AssertSuccessful().
		AssertOutputContains("No advisories name the plugins' versions.")
	client.Command("halogen:doctor --advisories --json").AssertSuccessful().
		AssertOutputContains(`"advisories": []`)
}

func TestAnAdvisorysWarningNamesTheVersionThatFixesIt(t *testing.T) {
	plugin := doctor.Plugin{ID: "redirects", Version: new("v0.2.0")}
	advisory := doctor.Advisory{ID: "HALOGEN-2026-0001", Severity: "high", Summary: "An old link redirects to another origin", URL: "https://github.com/halogenhq/plugins/issues/1", Fixed: new("v0.3.4")}

	want := "The `redirects` plugin v0.2.0 has a high severity advisory, HALOGEN-2026-0001: An old link redirects to another origin. Update it to v0.3.4: https://github.com/halogenhq/plugins/issues/1"
	if line := advisoryLine(plugin, advisory); line != want {
		t.Errorf("the warning is %q", line)
	}
	advisory.Fixed = nil
	if line := advisoryLine(plugin, advisory); !strings.Contains(line, ". No version fixes it yet: https://") {
		t.Errorf("the warning is %q", line)
	}
}

func TestTheDoctorFailsWithoutTheAdvisoriesItWasAskedFor(t *testing.T) {
	panel := halogen.NewPanel[operator]("admin", func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }).Renderer(halogentest.NewFixtureRenderer()).Plugins(uptime{})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator](), panel}}, laraveltest.FakeDisk("local"))
	httpclienttest.New(client).Respond(advisories.URL, httpclienttest.Status(404))

	client.Command("halogen:doctor --advisories").AssertExitCode(1).
		AssertErrorOutputContains("the plugin directory's advisories couldn't be fetched from " + advisories.URL)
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
