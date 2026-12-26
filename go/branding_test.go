package halogen_test

import (
	"net/http"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// A guest's client, whose login page shows the brand.
func brandedClient(t *testing.T, brand func(panel *halogen.Panel[user]) *halogen.Panel[user]) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	panel := brand(halogen.NewPanel("admin", everyone).Renderer(renderer).BrandName("The Forge"))

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
}

func TestTheFirstPageCarriesTheBrandsIconsColorsAndFonts(t *testing.T) {
	client := brandedClient(t, func(panel *halogen.Panel[user]) *halogen.Panel[user] {
		return panel.Favicon("/favicon.ico").TouchIcon("/apple-touch-icon.png").Manifest().
			ThemeColor(halogen.NewThemeColor("#fafaf9").Dark("#10110f")).
			Colors(halogen.NewColors().Primary("#1447e6")).
			Font(halogen.NewFont("Lexend").URL("/fonts/lexend.css"))
	})
	body := client.Get("/admin/login").AssertOK().Body
	for _, want := range []string{
		`<link rel="icon" href="/favicon.ico">`,
		`<link rel="apple-touch-icon" href="/apple-touch-icon.png">`,
		`<link rel="manifest" href="/admin/manifest.webmanifest">`,
		`<meta name="theme-color" content="#fafaf9" data-light="#fafaf9" data-dark="#10110f">`,
		`<link rel="stylesheet" href="/fonts/lexend.css">`,
		`:root{--font-sans:&#34;Lexend&#34;`,
		`--primary:#`,
	} {
		if !strings.Contains(body, want) && !strings.Contains(body, strings.ReplaceAll(want, "&#34;", `"`)) {
			t.Errorf("the page doesn't hold %s:\n%s", want, body)
		}
	}
	if icons := strings.Count(body, `<link rel="icon"`); icons != 1 {
		t.Errorf("the page links %d icons, not the panel's own alone", icons)
	}
	client.SetCookie("appearance", "dark")
	dark := client.Get("/admin/login").AssertOK()
	if !strings.Contains(dark.Body, `class="h-full dark" data-appearance="dark"`) || !strings.Contains(dark.Body, `content="#10110f"`) {
		t.Errorf("the user's dark choice doesn't paint the page dark:\n%s", dark.Body)
	}
	if dark.Header.Get("Accept-CH") != "Sec-CH-Prefers-Color-Scheme" {
		t.Errorf("the page doesn't ask for the color scheme's hint: %v", dark.Header)
	}
}

func TestTheSystemChoiceFollowsTheHintUnlessThePanelForcesAMode(t *testing.T) {
	system := brandedClient(t, func(panel *halogen.Panel[user]) *halogen.Panel[user] { return panel })
	if body := system.WithHeader("Sec-CH-Prefers-Color-Scheme", `"dark"`).Get("/admin/login").Body; !strings.Contains(body, `class="h-full dark" data-appearance="system"`) {
		t.Errorf("the system's dark scheme doesn't paint the page dark:\n%s", body)
	}
	forced := brandedClient(t, func(panel *halogen.Panel[user]) *halogen.Panel[user] {
		return panel.DefaultThemeMode(schema.ThemeModeLight).WithoutThemeSwitcher()
	})
	forced.SetCookie("appearance", "dark")
	page := forced.Get("/admin/login").Body
	if !strings.Contains(page, `class="h-full" data-appearance="light"`) {
		t.Errorf("a panel of one light theme paints a page dark:\n%s", page)
	}
	if !strings.Contains(page, `"withoutThemeSwitcher":true`) {
		t.Errorf("the panel prop doesn't say that a user has no choice of theme:\n%s", page)
	}
}

func TestTheManifestInstallsThePanelAsAnApp(t *testing.T) {
	client := brandedClient(t, func(panel *halogen.Panel[user]) *halogen.Panel[user] {
		return panel.TouchIcon("/apple-touch-icon.png").Manifest().ThemeColor(halogen.NewThemeColor("#fafaf9"))
	})
	response := client.Get("/admin/manifest.webmanifest").AssertOK()
	if got := response.Header.Get("Content-Type"); got != "application/manifest+json" {
		t.Errorf("the manifest is served as %q", got)
	}
	for _, want := range []string{`"name":"The Forge"`, `"start_url":"/admin"`, `"scope":"/admin"`, `"display":"standalone"`, `"icons":[{"src":"/apple-touch-icon.png","sizes":"180x180"}]`, `"theme_color":"#fafaf9"`} {
		if !strings.Contains(response.Body, want) {
			t.Errorf("the manifest doesn't hold %s: %s", want, response.Body)
		}
	}
	brandedClient(t, func(panel *halogen.Panel[user]) *halogen.Panel[user] { return panel }).Get("/admin/manifest.webmanifest").AssertStatus(http.StatusNotFound)
}

func TestTheSidebarCollapsesAsItsCookieSays(t *testing.T) {
	client := brandedClient(t, func(panel *halogen.Panel[user]) *halogen.Panel[user] {
		return panel.Sidebar(halogen.NewSidebar().FullyCollapsible().Width("18rem").Breakpoint(schema.ScreenSizeMD))
	})
	client.SetCookie("sidebar_state", "false")
	if body := client.Get("/admin/login").Body; !strings.Contains(body, `"sidebar":{"breakpoint":"md","collapsible":"offcanvas","isCollapsed":true,"width":"18rem"}`) {
		t.Errorf("the sidebar isn't collapsed as its cookie says:\n%s", body)
	}

	client = brandedClient(t, func(panel *halogen.Panel[user]) *halogen.Panel[user] { return panel })
	client.SetCookie("sidebar_state", "false")
	if body := client.Get("/admin/login").Body; !strings.Contains(body, `"sidebar":{"isCollapsed":true}`) {
		t.Errorf("the sidebar that the panel doesn't set isn't collapsed as its cookie says:\n%s", body)
	}
}

func TestTheBootRefusesBrandingThatBreaksOutOfItsTags(t *testing.T) {
	err := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).
		ThemeColor(halogen.NewThemeColor("red;}")).
		Font(halogen.NewFont(`Lexend"`)).
		Colors(halogen.NewColors().Primary("cobalt").Register("primary", "#000")).
		Sidebar(halogen.NewSidebar().Width("18rem}")).
		Theme("build/theme.css").
		Check()
	for _, want := range []string{
		`"red;}" isn't a CSS color`,
		`"Lexend\"" isn't a font family`,
		`"cobalt" isn't a brand color`,
		`the color primary is one of the panel's own`,
		`the sidebar's width "18rem}" isn't a CSS length`,
		`the theme "build/theme.css" isn't a path of the public directory`,
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot doesn't refuse with %q:\n%v", want, err)
		}
	}
}
