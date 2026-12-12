package halogen_test

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
)

// captcha is what a guarded account page collects besides the panel's
// fields.
type captcha struct {
	Captcha string `json:"captcha"`
}

// guarded returns an account page that shows a notice and refuses a request
// whose captcha isn't "human", counting each check in checks.
func guarded(notice string, checks *int) *halogen.AccountPage[captcha] {
	return halogen.NewAccountPage[captcha]().
		Form(func(c *captcha) *form.Form {
			return form.New(form.NewCallout(notice), form.NewTextInput(&c.Captcha).Required())
		}).
		AuthenticateFunc(func(_ context.Context, data captcha) error {
			*checks++
			if data.Captcha != "human" {
				var invalid validation.Errors
				invalid.Add("captcha", "The captcha doesn't match.")
				return &web.InputError{Fields: invalid}
			}
			return nil
		})
}

// formNames returns the name of each component of the page's form, in
// order, or a callout's heading.
func formNames(page *webtest.Response) string {
	form := page.Prop[struct {
		Components []struct {
			Name    string `json:"name"`
			Heading string `json:"heading"`
		} `json:"components"`
	}]("form")
	var names []string
	for _, component := range form.Components {
		names = append(names, component.Name+component.Heading)
	}

	return strings.Join(names, ",")
}

func TestAHostsLoginPageShowsItsFormAboveThePanelsAndChecksTheLoginFirst(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	checks := 0
	panel := halogen.NewPanel("admin", readers()).Renderer(renderer).Login(guarded("For the staff", &checks))
	guest := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}).Client.NewBrowser()

	if names := formNames(guest.Get("/admin/login").AssertOK()); names != "For the staff,captcha,email,password,remember" {
		t.Errorf("the login's form is %s", names)
	}
	login := map[string]any{"email": "ann@example.com", "password": "secret"}
	guest.PostJSON("/admin/login", login).AssertInvalid("captcha")
	if checks != 0 {
		t.Errorf("a login without its captcha ran the check %d times", checks)
	}
	login["captcha"] = "robot"
	for range 5 {
		guest.PostJSON("/admin/login", login).AssertInvalid("captcha")
	}
	// Each refusal counted as a failed attempt.
	guest.PostJSON("/admin/login", login).AssertInvalid("email")
	if checks != 5 {
		t.Errorf("the check ran %d times", checks)
	}
}

func TestAHostsResetPagesShowTheirFormsAndCheckTheRequestFirst(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	requests, resets := 0, 0
	panel := halogen.NewPanel("admin", readers()).Renderer(renderer).
		PasswordResetPages(guarded("Lost your password?", &requests), guarded("Choose a new password", &resets))
	guest := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}).Client.NewBrowser()

	if names := formNames(guest.Get("/admin/forgot-password").AssertOK()); names != "Lost your password?,captcha,email" {
		t.Errorf("the reset request's form is %s", names)
	}
	guest.WithHeader("Referer", "/admin/forgot-password").
		PostJSON("/admin/forgot-password", map[string]any{"email": "ann@example.com", "captcha": "robot"}).
		AssertInvalid("captcha")
	if requests != 1 {
		t.Errorf("the request's check ran %d times", requests)
	}

	reset := guest.Get("/admin/reset-password/token?email=ann@example.com").AssertOK()
	if names := formNames(reset); names != "Choose a new password,captcha,email,password,password_confirmation" {
		t.Errorf("the reset's form is %s", names)
	}
	guest.PostJSON("/admin/reset-password", map[string]any{
		"email": "ann@example.com", "token": "token", "password": "a new password", "password_confirmation": "a new password", "captcha": "robot",
	}).AssertInvalid("captcha")
	if resets != 1 {
		t.Errorf("the reset's check ran %d times", resets)
	}
}

func TestAnAccountPageThatTakesAFieldOfThePanelsStopsTheBoot(t *testing.T) {
	type taken struct {
		Password string `json:"password"`
	}
	page := halogen.NewAccountPage[taken]().Form(func(d *taken) *form.Form { return form.New(form.NewTextInput(&d.Password)) })
	message := boot(t, halogen.NewPanel("admin", everyone()).Login(page))
	if want := "halogen: the admin panel's login page has a field password of its own, which the panel's field of that name takes: name it otherwise"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

func TestTheAccountPagesPasswordsAreRevealable(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", readers()).Renderer(renderer).PasswordReset()
	guest := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}).Client.NewBrowser()

	for path, passwords := range map[string]int{"/admin/login": 1, "/admin/reset-password/token?email=ann@example.com": 2} {
		form := guest.Get(path).AssertOK().Prop[struct {
			Components []struct {
				Name       string `json:"name"`
				Type       string `json:"type"`
				Revealable bool   `json:"revealable"`
			} `json:"components"`
		}]("form")
		revealable := 0
		for _, field := range form.Components {
			if field.Type == "password" && field.Revealable {
				revealable++
			}
		}
		if revealable != passwords {
			t.Errorf("%s has %d revealable passwords", path, revealable)
		}
	}
}
