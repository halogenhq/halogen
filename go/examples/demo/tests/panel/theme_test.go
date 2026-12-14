package panel

import (
	"regexp"
	"strings"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestTheWayHomeWearsTheAnvilOfTheMagazinesLogo(t *testing.T) {
	client := tests.New(t)
	halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor").
		Get("/admin/forge").
		AssertProp("panel.icons", map[string]any{"dashboardNavigationItem": "anvil"})
}

func TestThePanelShowsTheMagazinesBranding(t *testing.T) {
	tests.New(t).Get("/admin/login").AssertOK().
		AssertProp("panel.brandName", "The Forge").
		AssertProp("panel.brandLogo", "/logo.svg").
		AssertProp("panel.darkModeBrandLogo", "/logo-dark.svg").
		AssertProp("panel.brandLogoHeight", "2rem").
		AssertProp("panel.brandLogoCollapsed", "/logo-mark.svg")
}

func TestStaffPinThePanelToTheirPhonesInTheMagazinesColors(t *testing.T) {
	client := tests.New(t)
	login := client.Get("/admin/login").AssertOK()
	for _, tag := range []string{
		`<link rel="icon" href="/favicon.ico">`,
		`<link rel="apple-touch-icon" href="/apple-touch-icon.png">`,
		`<link rel="manifest" href="/admin/manifest.webmanifest">`,
		`<meta name="theme-color" content="#f8f9fb" data-light="#f8f9fb" data-dark="#0d0e11">`,
	} {
		if !strings.Contains(login.Body, tag) {
			t.Errorf("the login page's head has no %s", tag)
		}
	}
	// The accent is the blue of the logo's anvil.
	if !strings.Contains(login.Body, "--primary:") {
		t.Error("the login page's head sets no primary color")
	}
	client.Get("/admin/manifest.webmanifest").AssertOK().
		AssertHeader("Content-Type", "application/manifest+json").
		AssertJSONPath("name", "The Forge").
		AssertJSONPath("theme_color", "#f8f9fb")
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

func TestEachStaffMemberShowsWithTheirPortrait(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	editor := actAs(client.Client.NewBrowser(), "editor").Get("/admin/forge").AssertOK()
	if url := editor.Prop[*string]("auth.user.avatarUrl"); url == nil || !strings.HasPrefix(*url, "/storage/") {
		t.Errorf("the editor's avatar is %v", url)
	}
}
