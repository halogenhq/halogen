package halogen_test

import (
	"context"
	"encoding/json/v2"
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
	"halogenhq.dev/halogen/internal/localize"
)

type member struct {
	ID           int64  `json:"id"`
	Email        string `json:"email"`
	Timezone     string `json:"timezone"`
	NumberLocale string `json:"numberLocale"`
}

func (m member) AuthIdentifier() string    { return strconv.FormatInt(m.ID, 10) }
func (m member) AuthPassword() string      { return "" }
func (m member) AuthRememberToken() string { return "" }

// The panel reads dates in Hanoi's time unless the member sets their own zone.
func languagesClient(t *testing.T, configure func(panel *halogen.Panel[member]) *halogen.Panel[member]) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(renderer).
		LocaleFunc(func(r *web.Request, _ *member) (string, error) { return r.Header.Get("Accept-Language"), nil }).
		Timezone("Asia/Ho_Chi_Minh").
		TimezoneFunc(func(m *member) string { return m.Timezone })

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{configure(panel)}})
}

// loadCatalog returns the messages of the module at url, whose default export
// they are.
func loadCatalog(t *testing.T, client *laraveltest.Client, url string) map[string]string {
	t.Helper()
	body := client.Get(url).AssertOK().Body
	encoded, isModule := strings.CutPrefix(body, "export default ")
	encoded, ends := strings.CutSuffix(encoded, ";\n")
	if !isModule || !ends {
		t.Fatalf("%s isn't a module with a default export:\n%s", url, body)
	}
	var messages map[string]string
	if err := json.Unmarshal([]byte(encoded), &messages); err != nil {
		t.Fatal(err)
	}

	return messages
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
	messages := loadCatalog(t, client, page.Prop[string]("panel.catalogUrl"))
	if messages["resources.created"] != "Đã tạo" || messages["resources.saved"] != "Đã lưu" {
		t.Errorf("the catalog holds %q and %q", messages["resources.created"], messages["resources.saved"])
	}

	english := client.WithHeader("Accept-Language", "fr").Get("/admin/login").AssertOK()
	english.AssertProp("panel.locale", "en").AssertProp("form.components.1.label", "Password")
	if got := loadCatalog(t, client, english.Prop[string]("panel.catalogUrl"))["resources.created"]; got != "Created" {
		t.Errorf("a French browser reads %q", got)
	}
}

func TestTheBrowserKeepsTheMessagesUntilOneChanges(t *testing.T) {
	url := func(translations string) (*laraveltest.Client, string) {
		client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] {
			return panel.Translations("vi", []byte(translations))
		})

		return client, client.WithHeader("Accept-Language", "vi").Get("/admin/login").AssertOK().Prop[string]("panel.catalogUrl")
	}
	client, shipped := url(`{}`)
	_, reworded := url(`{"resources.saved": "Đã lưu thay đổi."}`)
	if !strings.HasPrefix(shipped, "/admin/lang/vi.js?id=") || shipped == reworded {
		t.Errorf("the module is at %s, and at %s once a message of vi changes", shipped, reworded)
	}

	client.Get(shipped).AssertOK().
		AssertHeader("Cache-Control", "public, max-age=31536000, immutable").
		AssertHeaderMissing("Set-Cookie")
	// A tab of another deploy's asks for a hash that this one lacks.
	client.Get(reworded).AssertOK().AssertHeader("Cache-Control", "no-cache")
	client.Get("/admin/lang/fr.js").AssertNotFound()
}

func TestAPanelWritesNumbersInItsFormattingLocale(t *testing.T) {
	client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] {
		return panel.FormattingLocale("en-GB")
	})

	client.WithHeader("Accept-Language", "vi").Get("/admin/login").AssertOK().
		AssertProp("panel.locale", "vi").
		AssertProp("panel.formattingLocale", "en-GB")
}

func TestAPanelTakesALocaleAsALangFileSpellsIt(t *testing.T) {
	client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] {
		return panel.Locale("pt_BR").Locales("pt_BR", "en").FormattingLocale("de_DE").Translations("pt_BR", []byte(`{"resources.saved": "Salvo"}`))
	})

	page := client.Get("/admin/login").AssertOK().AssertProp("panel.locale", "pt-BR").AssertProp("panel.formattingLocale", "de-DE")
	if got := page.Prop[[]string]("panel.locales"); !slices.Equal(got, []string{"pt-BR", "en"}) {
		t.Errorf("the user menu offers %v", got)
	}
}

func TestAMembersNumberFormatOverridesThePanelsOnlyForAValidTag(t *testing.T) {
	client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] {
		return panel.FormattingLocale("en-GB").FormattingLocaleFunc(func(_ *web.Request, user *member) (string, error) {
			if user == nil {
				return "", nil
			}
			return user.NumberLocale, nil
		})
	})
	client.ActingAs(&member{ID: 1, NumberLocale: "de_DE"}).WithHeader("Accept-Language", "vi").Get("/admin").AssertOK().
		AssertProp("panel.locale", "vi").AssertProp("panel.formattingLocale", "de-DE")
	client.ActingAs(&member{ID: 2, NumberLocale: "German"}).WithHeader("Accept-Language", "vi").Get("/admin").AssertOK().
		AssertProp("panel.locale", "vi").AssertProp("panel.formattingLocale", "en-GB")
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
		Locale("v i").
		Translations("vi", []byte(`{"resources.creatd": "Đã tạo"}`)).
		Translations("v i", []byte(`{}`)).
		Translations("pt-BR", []byte(`{}`)).
		Timezone("Mars/Olympus").
		FormattingLocale("en_US_US"))
	for _, want := range []string{
		`halogen: the admin panel: the vi translations name messages that Halogen doesn't have, so correct or remove them: "resources.creatd"`,
		`halogen: the admin panel: "v i" isn't a language tag, such as "vi" or "pt-BR"`,
		`halogen: the admin panel: the panel's locale: "v i" isn't a BCP 47 language tag, such as "vi" or "vi-VN"`,
		`halogen: the admin panel: the panel's time zone: "Mars/Olympus" isn't a time zone of the IANA database, such as "Asia/Ho_Chi_Minh"`,
		`halogen: the admin panel: the panel's formatting locale: "en_US_US" isn't a BCP 47 language tag, such as "vi" or "vi-VN"`,
	} {
		if !strings.Contains(err, want) {
			t.Errorf("the boot doesn't say %s:\n%s", want, err)
		}
	}
}

func TestAPanelRefusesLocalesThatItCantOffer(t *testing.T) {
	err := boot(t, halogen.NewPanel("admin", everyone).
		Locale("vi").
		Locales("en", "fr", "en_US_US"))
	for _, want := range []string{
		`halogen: the admin panel: the panel's locales: "en_US_US" isn't a BCP 47 language tag`,
		`halogen: the admin panel: the panel's locales ["en" "fr" "en_US_US"] leave out its own locale "vi": add it to Locales`,
	} {
		if !strings.Contains(err, want) {
			t.Errorf("the boot doesn't say %s:\n%s", want, err)
		}
	}
}

func switcherClient(t *testing.T) (*laraveltest.Client, map[int64]string) {
	t.Helper()
	saved := map[int64]string{}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[member] { return func(context.Context, *member) error { return nil } }).
		Renderer(renderer).
		Locale("vi").
		Locales("vi", "en").
		OnLocaleChanged(func(_ context.Context, m *member, locale string) error {
			saved[m.ID] = locale
			return nil
		})

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}), saved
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
		AssertCookie(localize.Cookie, "en")
	if chosen := switched.Cookie(localize.Cookie); chosen == nil || chosen.Path != "/admin" {
		t.Errorf("the browser keeps the choice as %+v, not under the panel's path", chosen)
	}
	guest.Get("/admin/login").AssertOK().AssertProp("panel.locale", "en").AssertProp("form.components.1.label", "Password")
	if len(saved) > 0 {
		t.Errorf("a guest's choice is saved: %v", saved)
	}

	guest.From("/admin/login").PutJSON("/admin/locale", map[string]string{"locale": "fr"}).
		AssertUnprocessable().
		AssertInvalidMessage("locale", "Choose a language from the list")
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
		LocaleFunc(func(r *web.Request, _ *member) (string, error) {
			chosen = append(chosen, i18n.ChosenLocale(r))
			return i18n.ChosenLocale(r), nil
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	client.NewBrowser().Get("/admin/login").AssertOK().AssertProp("panel.locale", "en")
	client.NewBrowser().WithCookie(localize.Cookie, "vi").Get("/admin/login").AssertOK().AssertProp("panel.locale", "vi")
	if !slices.Equal(chosen, []string{"", "vi"}) {
		t.Errorf("ChosenLocale reads %q", chosen)
	}
}

func TestAGuestIsNoUserToThePagesThatAskForOne(t *testing.T) {
	var asked []*member
	client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] {
		return panel.
			LocaleFunc(func(_ *web.Request, user *member) (string, error) {
				asked = append(asked, user)
				return "en", nil
			}).
			UserNameFunc(func(_ context.Context, user *member) string { return user.Email })
	})

	client.NewBrowser().Get("/admin/login").AssertOK().AssertProp("auth.user", nil)
	if !slices.Equal(asked, []*member{nil}) {
		t.Errorf("LocaleFunc gets %v for a guest", asked)
	}
}

func TestAPanelInOneLocaleOffersNoSwitcher(t *testing.T) {
	client := languagesClient(t, func(panel *halogen.Panel[member]) *halogen.Panel[member] { return panel.Locales("en") })

	client.Get("/admin/login").AssertOK().AssertPropMissing("panel.locales")
	client.From("/admin/login").Put("/admin/locale", url.Values{"locale": {"en"}}).AssertNotFound()
}

var _ auth.Authenticatable = member{}
