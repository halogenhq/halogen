package halogen_test

import (
	"context"
	"errors"
	"net/http"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
)

// preferencesFailing returns a browser of an editor of a panel, which
// configure changes, whose Preferences page's submit fails with failure,
// under APP_DEBUG when debug holds.
func preferencesFailing(t *testing.T, failure error, debug bool, configure func(*halogen.Panel[staffer]) *halogen.Panel[staffer]) *webtest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	page := halogen.NewPage[preferences, staffer]("Preferences", allowed).
		Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) }).
		SubmitFunc(func(context.Context, *staffer, preferences) (*halogen.Notification, error) { return nil, failure })
	panel := configure(halogen.NewPanel("admin", allowed).Renderer(renderer).Pages(page))
	env := map[string]string{"APP_DEBUG": "false"}
	if debug {
		env["APP_DEBUG"] = "true"
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}, laraveltest.Env(env))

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
		"a missing record":                 {web.Errorf(http.StatusNotFound, "Not Found"), false, asIs, "The record no longer exists, so nothing was saved.", nil},
		"a missing record, worded":         {web.Errorf(http.StatusNotFound, "Not Found"), false, worded, "Gone", "Someone deleted it."},
		"a server's error":                 {locked, false, asIs, "Something went wrong, so nothing was saved. Try again.", nil},
		"a server's error, worded":         {locked, false, worded, "Broken", "We're on it."},
		"a server's error under APP_DEBUG": {locked, true, worded, "Broken", "the preferences table is locked"},
		"a conflict, in its own words":     {web.Errorf(http.StatusConflict, "Someone else saved first."), false, worded, "Someone else saved first.", nil},
	} {
		page := preferencesFailing(t, test.failure, test.debug, test.configure).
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
		if t.Failed() {
			t.Fatalf("%s: the toast is wrong", name)
		}
	}
}

func TestAPanelWithoutErrorNotificationsAnswersAFailureAsTheFrameworkDoes(t *testing.T) {
	without := func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] { return panel.WithoutErrorNotifications() }

	preferencesFailing(t, errors.New("the preferences table is locked"), false, without).
		From("/admin/preferences").
		PatchJSON("/admin/preferences", map[string]any{"theme": "dark"}).
		AssertStatus(http.StatusInternalServerError)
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
	catalog := i18n.NewCatalog("app", "broken", "soon").
		Messages("en", []byte(`{"broken": "Broken", "soon": "We're on it."}`)).
		Messages("vi", []byte(`{"broken": "Có lỗi", "soon": "Chúng tôi đang xử lý."}`))
	client := preferencesFailing(t, errors.New("the preferences table is locked"), false, func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] {
		return panel.Locales("en", "vi").Translations("vi", []byte(vietnamese)).
			ErrorNotification(http.StatusInternalServerError, catalog.Label("broken"), catalog.Label("soon"))
	})
	for locale, want := range map[string][2]string{"en": {"Broken", "We're on it."}, "vi": {"Có lỗi", "Chúng tôi đang xử lý."}} {
		browser := client.WithCookie(i18n.LocaleCookie, locale)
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
