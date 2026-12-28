package halogen_test

import (
	"context"
	"errors"
	"net/http"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/laraveltest"
	"go.laravel.com/routing"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/internal/localize"
)

// debug sets APP_DEBUG.
func preferencesFailing(t *testing.T, failure error, debug bool, configure func(*halogen.Panel[staffer]) *halogen.Panel[staffer], words ...langtest.Words) *webtest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	page := halogen.NewPage[preferences]("Preferences", allowed).
		Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) }).
		SubmitFunc(func(context.Context, *staffer, preferences) (*halogen.Notification, error) { return nil, failure })
	panel := configure(halogen.NewPanel("admin", allowed).Renderer(renderer).Pages(page))
	env := map[string]string{"APP_DEBUG": "false"}
	if debug {
		env["APP_DEBUG"] = "true"
	}
	translations := langtest.Words{}
	for _, given := range words {
		translations = given
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}, Translations: translations.Files(t)}, laraveltest.Env(env))

	return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) })
}

func asIs(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] { return panel }

func TestAFailedSubmitGoesBackWithAToastInThePanelsWordingOfItsStatus(t *testing.T) {
	worded := func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] {
		return panel.
			ErrorNotification(http.StatusNotFound, "Gone", "Someone deleted it.").
			ErrorNotification(http.StatusInternalServerError, "Broken", "We're on it.")
	}
	locked := errors.New("the preferences table is locked")
	for name, test := range map[string]struct {
		failure   error
		debug     bool
		configure func(*halogen.Panel[staffer]) *halogen.Panel[staffer]
		title     string
		body      any
	}{
		"a missing record":                 {web.Errorf(http.StatusNotFound, "Not Found"), false, asIs, "The record no longer exists, so nothing was saved", nil},
		"a missing record, worded":         {web.Errorf(http.StatusNotFound, "Not Found"), false, worded, "Gone", "Someone deleted it."},
		"a server's error":                 {locked, false, asIs, "Something went wrong, so nothing was saved. Try again.", nil},
		"a server's error, worded":         {locked, false, worded, "Broken", "We're on it."},
		"a server's error under APP_DEBUG": {locked, true, worded, "Broken", "the preferences table is locked"},
		"a conflict, in its own words":     {web.Errorf(http.StatusConflict, "Someone else saved first."), false, worded, "Someone else saved first.", nil},
	} {
		page := preferencesFailing(t, test.failure, test.debug, test.configure).
			WithHeader("X-Request-Id", "edge-1").
			From("/admin/preferences").
			PatchJSON("/admin/preferences", map[string]any{"theme": "dark"}).
			AssertOK().
			AssertFlash("toasts.0.title", test.title).
			AssertFlash("toasts.0.status", "danger")
		if test.body == nil {
			page.AssertFlashMissing("toasts.0.body")
		} else {
			page.AssertFlash("toasts.0.body", test.body)
		}
		if test.failure == locked {
			page.AssertFlash("toasts.0.requestId", "edge-1")
		} else {
			page.AssertFlashMissing("toasts.0.requestId")
		}
		if t.Failed() {
			t.Fatalf("%s: the toast is wrong", name)
		}
	}
}

func TestAPanelWithoutErrorNotificationsAnswersAFailureAsTheFrameworkDoes(t *testing.T) {
	without := func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] { return panel.WithoutErrorNotifications() }

	preferencesFailing(t, errors.New("the preferences table is locked"), false, without).
		WithHeader("X-Request-Id", "edge-1").
		From("/admin/preferences").
		PatchJSON("/admin/preferences", map[string]any{"theme": "dark"}).
		AssertStatus(http.StatusInternalServerError).
		AssertProp("requestId", "edge-1")
}

func TestAnErrorPageShowsTheIDOfARequestThatTheServerFailed(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(renderer).
		Routes(func(route *routing.Router) {
			route.Get("/broken", func(*web.Request) *web.Response { return web.Fail(errors.New("the disk is full")) })
			route.Get("/panics", func(*web.Request) *web.Response { panic("the disk is full") })
			route.Get("/gone", func(*web.Request) *web.Response { return web.Abort(http.StatusGone) })
			route.Get("/late", func(*web.Request) *web.Response {
				return inertia.Render("Late", inertia.Props{"figures": func(context.Context) (int, error) { return 0, errors.New("the disk is full") }})
			})
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.Env(map[string]string{"APP_DEBUG": "false"})).
		WithHeader("X-Request-Id", "edge-1")
	for _, path := range []string{"/admin/broken", "/admin/panics", "/admin/late"} {
		client.Get(path).AssertStatus(http.StatusInternalServerError).AssertProp("requestId", "edge-1")
	}
	client.Get("/admin/gone").AssertStatus(http.StatusGone).AssertPropMissing("requestId")
}

func TestThePanelSharesItsErrorNotifications(t *testing.T) {
	large := func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] {
		return panel.ErrorNotification(http.StatusRequestEntityTooLarge, "Too large to save", "Attach files under 16 MB.")
	}
	preferencesFailing(t, nil, false, large).Get("/admin/preferences").AssertOK().
		AssertProp("panel.errorNotifications", map[string]any{"413": map[string]any{"title": "Too large to save", "body": "Attach files under 16 MB."}}).
		AssertPropMissing("panel.withoutErrorNotifications")

	without := func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] { return panel.WithoutErrorNotifications() }
	preferencesFailing(t, nil, false, without).Get("/admin/preferences").AssertOK().
		AssertPropMissing("panel.errorNotifications").
		AssertProp("panel.withoutErrorNotifications", true)
}

func TestAnErrorNotificationReadsInTheLocaleOfTheRequestThatFails(t *testing.T) {
	words := langtest.Words{"Broken": "Có lỗi", "We're on it.": "Chúng tôi đang xử lý."}
	client := preferencesFailing(t, errors.New("the preferences table is locked"), false, func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] {
		return panel.Locales("en", "vi").
			ErrorNotification(http.StatusInternalServerError, "Broken", "We're on it.")
	}, words)
	for locale, want := range map[string][2]string{"en": {"Broken", "We're on it."}, "vi": {"Có lỗi", "Chúng tôi đang xử lý."}} {
		browser := client.WithCookie(localize.Cookie, locale)
		browser.Get("/admin/preferences").AssertOK().
			AssertProp("panel.errorNotifications", map[string]any{"500": map[string]any{"title": want[0], "body": want[1]}})
		browser.From("/admin/preferences").PatchJSON("/admin/preferences", map[string]any{"theme": "dark"}).AssertOK().
			AssertFlash("toasts.0.title", want[0]).
			AssertFlash("toasts.0.body", want[1])
	}
}

func TestAnErrorNotificationWordsAFailedRequestsToast(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		ErrorNotification(http.StatusOK, "Done", "").
		ErrorNotification(http.StatusUnprocessableEntity, "Invalid", "Check the fields."))
	for _, status := range []string{"200", "422"} {
		if want := "ErrorNotification(" + status + ", …) words no toast"; !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}
