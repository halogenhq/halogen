package halogen_test

import (
	"context"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
)

// member is a user of a panel whose time zone is their own.
type member struct {
	ID       int64  `json:"id"`
	Email    string `json:"email"`
	Timezone string `json:"timezone"`
}

func (m member) AuthIdentifier() string    { return strconv.FormatInt(m.ID, 10) }
func (m member) AuthPassword() string      { return "" }
func (m member) AuthRememberToken() string { return "" }

const vietnamese = `{"auth.login.fields.password": "Mật khẩu", "resources.created": "Đã tạo."}`

// languagesClient returns a client of an application whose panel speaks
// Vietnamese to a browser that asks for it, and reads dates in Hanoi's time
// unless the member sets their own zone.
func languagesClient(t *testing.T, configure func(panel *halogen.Panel[member]) *halogen.Panel[member]) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(renderer).
		Translations("vi", []byte(vietnamese)).
		LocaleFunc(func(r *web.Request, _ *member) (string, error) { return r.Header.Get("Accept-Language"), nil }).
		Timezone("Asia/Ho_Chi_Minh").
		TimezoneFunc(func(m *member) string { return m.Timezone })

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{configure(panel), renderer}})
}

func TestAPageSpeaksTheLocaleThatLocaleFuncPicks(t *testing.T) {
	client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] { return panel })

	page := client.WithHeader("Accept-Language", "vi-VN").Get("/admin/login").AssertOK()
	if !strings.Contains(page.Body, `<html lang="vi" dir="ltr"`) {
		t.Errorf("the page isn't in Vietnamese:\n%s", page.Body)
	}
	page.AssertProp("panel.locale", "vi").
		AssertProp("panel.formattingLocale", "vi").
		AssertProp("panel.timezone", "Asia/Ho_Chi_Minh").
		AssertProp("form.components.1.label", "Mật khẩu")
	translations := page.Prop[map[string]string]("translations")
	if translations["resources.created"] != "Đã tạo." || translations["resources.saved"] != "Saved." {
		t.Errorf("the catalog holds %q and %q", translations["resources.created"], translations["resources.saved"])
	}

	english := client.WithHeader("Accept-Language", "fr").Get("/admin/login").AssertOK()
	english.AssertProp("panel.locale", "en").AssertProp("form.components.1.label", "Password")
	if got := english.Prop[map[string]string]("translations")["resources.created"]; got != "Created." {
		t.Errorf("a French browser reads %q", got)
	}
}

func TestAPanelWritesNumbersInItsFormattingLocale(t *testing.T) {
	client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] {
		return panel.FormattingLocale("en-GB")
	})

	client.WithHeader("Accept-Language", "vi").Get("/admin/login").AssertOK().
		AssertProp("panel.locale", "vi").
		AssertProp("panel.formattingLocale", "en-GB")
}

func TestAMemberReadsDatesInTheirOwnTimeZone(t *testing.T) {
	client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] { return panel })

	client.ActingAs(&member{ID: 1, Timezone: "Europe/Berlin"}).Get("/admin").AssertOK().
		AssertProp("panel.timezone", "Europe/Berlin")
	client.ActingAs(&member{ID: 2, Timezone: "Mars/Olympus"}).Get("/admin").AssertOK().
		AssertProp("panel.timezone", "Asia/Ho_Chi_Minh")
	client.ActingAs(&member{ID: 3}).Get("/admin").AssertOK().
		AssertProp("panel.timezone", "Asia/Ho_Chi_Minh")
}

func TestAPanelRefusesItsLanguagesProblemsAtOnce(t *testing.T) {
	err := boot(t, halogen.NewPanel("admin", everyone).
		Locale("fr").
		Translations("vi", []byte(`{"resources.creatd": "Đã tạo."}`)).
		Translations("v i", []byte(`{}`)).
		Translations("pt-BR", []byte(`{}`)).
		Timezone("Mars/Olympus").
		FormattingLocale("vi_VN").
		Catalog(i18n.NewCatalog("forge", "calendar").Messages("en", []byte(`{"calendar": "Calendar"}`))))
	for _, want := range []string{
		`halogen: the admin panel: the vi translations name messages that Halogen doesn't have: "resources.creatd"`,
		`halogen: the admin panel: "v i" isn't a language tag, such as "vi" or "pt-BR"`,
		`halogen: the admin panel: the panel's locale "fr" has no messages: add them with Translations("fr", ...)`,
		`halogen: the admin panel: the panel's time zone: "Mars/Olympus" isn't a time zone of the IANA database, such as "Asia/Ho_Chi_Minh"`,
		`halogen: the admin panel: the panel's formatting locale: "vi_VN" isn't a BCP 47 language tag, such as "vi" or "vi-VN"`,
		`halogen: the admin panel: the forge catalog has no pt-BR messages, a locale of the panel: add them with Messages("pt-BR", ...)`,
	} {
		if !strings.Contains(err, want) {
			t.Errorf("the boot doesn't say %s:\n%s", want, err)
		}
	}
}

func TestAPanelRefusesLocalesThatItCantOffer(t *testing.T) {
	err := boot(t, halogen.NewPanel("admin", everyone).
		Locale("vi").
		Translations("vi", []byte(vietnamese)).
		Locales("en", "fr", "vi_VN"))
	for _, want := range []string{
		`halogen: the admin panel: the panel's locales: "vi_VN" isn't a BCP 47 language tag`,
		`halogen: the admin panel: the user menu's locale "fr" has no messages: add them with Translations("fr", ...)`,
		`halogen: the admin panel: the panel's locales ["en" "fr" "vi_VN"] leave out its own locale "vi": add it to Locales`,
	} {
		if !strings.Contains(err, want) {
			t.Errorf("the boot doesn't say %s:\n%s", want, err)
		}
	}
}

// switcherClient returns a client of an application whose panel speaks
// Vietnamese and offers English in its user menu, and the locales that its
// members chose, by their IDs.
func switcherClient(t *testing.T) (*laraveltest.Client, map[int64]string) {
	t.Helper()
	saved := map[int64]string{}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(renderer).
		Locale("vi").
		Locales("vi", "en").
		Translations("vi", []byte(vietnamese)).
		OnLocaleChanged(func(_ context.Context, m *member, locale string) error {
			saved[m.ID] = locale
			return nil
		})

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}), saved
}

func TestTheUserMenuSwitchesToALocaleThatItOffers(t *testing.T) {
	client, saved := switcherClient(t)
	guest := client.NewBrowser()

	page := guest.Get("/admin/login").AssertOK().AssertProp("panel.locale", "vi")
	if got := page.Prop[[]string]("panel.locales"); !slices.Equal(got, []string{"vi", "en"}) {
		t.Errorf("the user menu offers %v", got)
	}
	switched := guest.From("/admin/login").WithoutRedirects().Put("/admin/locale", url.Values{"locale": {"EN"}}).
		AssertRedirect("/admin/login").
		AssertCookie(i18n.LocaleCookie, "en")
	if chosen := switched.Cookie(i18n.LocaleCookie); chosen == nil || chosen.Path != "/admin" {
		t.Errorf("the browser keeps the choice as %+v, not under the panel's path", chosen)
	}
	guest.Get("/admin/login").AssertOK().AssertProp("panel.locale", "en").AssertProp("form.components.1.label", "Password")
	if len(saved) > 0 {
		t.Errorf("a guest's choice is saved: %v", saved)
	}

	guest.From("/admin/login").PutJSON("/admin/locale", map[string]string{"locale": "fr"}).
		AssertUnprocessable().
		AssertInvalidMessage("locale", "Choose one of the panel's languages.")
	guest.From("/admin/login").PutJSON("/admin/locale", map[string]string{}).AssertUnprocessable().AssertInvalid("locale")

	client.ActingAs(&member{ID: 7}).From("/admin").WithoutRedirects().Put("/admin/locale", url.Values{"locale": {"en"}}).
		AssertRedirect("/admin")
	if saved[7] != "en" {
		t.Errorf("the member's choice is saved as %v", saved)
	}
}

func TestChosenLocaleReadsTheSwitchersCookie(t *testing.T) {
	var chosen []string
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(renderer).
		Locales("en", "vi").
		Translations("vi", []byte(vietnamese)).
		LocaleFunc(func(r *web.Request, _ *member) (string, error) {
			chosen = append(chosen, i18n.ChosenLocale(r))
			return i18n.ChosenLocale(r), nil
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})

	client.NewBrowser().Get("/admin/login").AssertOK().AssertProp("panel.locale", "en")
	client.NewBrowser().WithCookie(i18n.LocaleCookie, "vi").Get("/admin/login").AssertOK().AssertProp("panel.locale", "vi")
	if !slices.Equal(chosen, []string{"", "vi"}) {
		t.Errorf("ChosenLocale reads %q", chosen)
	}
}

func TestAPanelInOneLocaleOffersNoSwitcher(t *testing.T) {
	client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] { return panel.Locales("en") })

	client.Get("/admin/login").AssertOK().AssertPropMissing("panel.locales")
	client.From("/admin/login").Put("/admin/locale", url.Values{"locale": {"en"}}).AssertNotFound()
}

var _ auth.Authenticatable = member{}
