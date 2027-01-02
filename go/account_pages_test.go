package halogen_test

import (
	"context"
	"maps"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
)

type captcha struct {
	Captcha string `json:"captcha"`
}

// The captcha passes when it is "human", and checks counts each check.
func guard(checks *int) func(*web.Request, captcha) error {
	return func(_ *web.Request, data captcha) error {
		*checks++
		if data.Captcha != "human" {
			var invalid validation.Errors
			invalid.Add("captcha", "The captcha doesn't match.")
			return &web.InputError{Fields: invalid}
		}
		return nil
	}
}

func guardedLogin(checks *int) *accounts.Page[captcha, accounts.LoginFields] {
	return accounts.NewLogin[captcha]().
		Form(func(c *captcha, fields accounts.LoginFields) *form.Form {
			return form.New(
				form.NewCallout("For the staff"),
				fields.Login.Default("ann@example.com").HelperText("Your work address."),
				fields.Password,
				form.NewTextInput(&c.Captcha).Required(),
				fields.Remember,
			)
		}).
		AuthenticateFunc(guard(checks))
}

// A callout is listed by its heading.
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

func TestAHostsLoginPageLaysOutThePanelsFieldsAndChecksTheLoginFirst(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	checks := 0
	panel := halogen.NewPanel("admin", readers).Renderer(renderer).Login(guardedLogin(&checks))
	guest := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).Client.NewBrowser()

	page := guest.Get("/admin/login").AssertOK()
	if names := formNames(page); names != "For the staff,email,password,captcha,remember" {
		t.Errorf("the login's form is %s", names)
	}
	form := page.Prop[struct {
		Columns    map[string]int   `json:"columns"`
		Components []map[string]any `json:"components"`
	}]("form")
	if !maps.Equal(form.Columns, map[string]int{"default": 1}) {
		t.Errorf("the login's columns are %v", form.Columns)
	}
	login := form.Components[1]
	for prop, want := range map[string]any{
		"type": "email", "label": "Email address", "autocomplete": "username", "autofocus": true, "required": true,
		"default": "ann@example.com", "helperText": "Your work address.",
	} {
		if login[prop] != want {
			t.Errorf("the login's %s is %v, want %v", prop, login[prop], want)
		}
	}
	// One answer names every field that is wrong.
	guest.PostJSON("/admin/login", map[string]any{"email": "ann"}).AssertInvalid("email", "password", "captcha")
	sent := map[string]any{"email": "ann@example.com", "password": "secret"}
	guest.PostJSON("/admin/login", sent).AssertInvalid("captcha")
	if checks != 0 {
		t.Errorf("a login without its captcha ran the check %d times", checks)
	}
	sent["captcha"] = "robot"
	for range 5 {
		guest.PostJSON("/admin/login", sent).AssertInvalid("captcha")
	}
	// Each refusal counted as a failed attempt.
	guest.PostJSON("/admin/login", sent).AssertInvalid("email")
	if checks != 5 {
		t.Errorf("the check ran %d times", checks)
	}
}

func TestAHostsResetPagesLayOutThePanelsFieldsAndCheckTheRequestFirst(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	requests, resets := 0, 0
	request := accounts.NewRequestPasswordReset[captcha]().
		Form(func(c *captcha, fields accounts.RequestPasswordResetFields) *form.Form {
			return form.New(fields.Email, form.NewTextInput(&c.Captcha).Required())
		}).
		AuthenticateFunc(guard(&requests))
	reset := accounts.NewResetPassword[captcha]().
		Form(func(c *captcha, fields accounts.ResetPasswordFields) *form.Form {
			return form.New(
				form.NewSection("Your new password").Schema(fields.Password.HelperText("Eight characters or more."), fields.PasswordConfirmation),
				fields.Email,
				form.NewTextInput(&c.Captcha).Required(),
			)
		}).
		AuthenticateFunc(guard(&resets))
	panel := halogen.NewPanel("admin", letIn[colleague]).Renderer(renderer).PasswordResetPages(request, reset)
	guest := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{panel},
		Users:    []laravel.UserProvider{laravel.Users[colleague](&colleagues{})},
	}).Client.NewBrowser()

	if names := formNames(guest.Get("/admin/forgot-password").AssertOK()); names != "email,captcha" {
		t.Errorf("the reset request's form is %s", names)
	}
	guest.WithHeader("Referer", "/admin/forgot-password").
		PostJSON("/admin/forgot-password", map[string]any{"email": "ann@example.com", "captcha": "robot"}).
		AssertInvalid("captcha")
	if requests != 1 {
		t.Errorf("the request's check ran %d times", requests)
	}

	if names := formNames(guest.Get("/admin/reset-password/token?email=ann@example.com").AssertOK()); names != "Your new password,email,captcha" {
		t.Errorf("the reset's form is %s", names)
	}
	guest.PostJSON("/admin/reset-password", map[string]any{
		"email": "ann@example.com", "token": "token", "password": "a new password", "password_confirmation": "a new password", "captcha": "robot",
	}).AssertInvalid("captcha")
	if resets != 1 {
		t.Errorf("the reset's check ran %d times", resets)
	}
}

func TestALoginPageThatCantLogAnyoneInStopsTheBoot(t *testing.T) {
	type taken struct {
		Password string `json:"password"`
		Desk     string `json:"desk"`
	}
	for want, page := range map[string]*accounts.Page[taken, accounts.LoginFields]{
		"halogen: the admin panel's login page: it has a field password of its own, which the panel's field of that name takes: name it otherwise": accounts.NewLogin[taken]().
			Form(func(d *taken, fields accounts.LoginFields) *form.Form {
				return form.New(fields.Login, form.NewTextInput(&d.Password), fields.Remember)
			}),
		"halogen: the admin panel's login page: its form doesn't submit the panel's password field, which the page can't do without: add it to what Form returns": accounts.NewLogin[taken]().
			Form(func(_ *taken, fields accounts.LoginFields) *form.Form {
				return form.New(fields.Login, fields.Password.Disabled(), fields.Remember)
			}),
		"halogen: the admin panel's login page: its form can't have the unique rule of desk, which needs a table": accounts.NewLogin[taken]().
			Form(func(d *taken, fields accounts.LoginFields) *form.Form {
				return form.New(fields.Login, fields.Password, form.NewTextInput(&d.Desk).Unique())
			}),
		"halogen: the admin panel's login page: its form can't run the AfterStateUpdated of desk": accounts.NewLogin[taken]().
			Form(func(d *taken, fields accounts.LoginFields) *form.Form {
				return form.New(fields.Login, fields.Password, form.NewTextInput(&d.Desk).
					AfterStateUpdated(func(context.Context, *form.State) error { return nil }))
			}),
	} {
		if message := boot(t, halogen.NewPanel("admin", everyone).Login(page)); !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestALoginFieldOfTheHostsNamesTheLogin(t *testing.T) {
	panel := halogen.NewPanel("admin", readers).Renderer(halogentest.NewFixtureRenderer()).LoginField("username")
	guest := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).Client.NewBrowser()

	page := guest.Get("/admin/login").AssertOK()
	if names := formNames(page); names != "username,password,remember" {
		t.Errorf("the login's form is %s", names)
	}
	login := page.Prop[struct {
		Components []map[string]any `json:"components"`
	}]("form").Components[0]
	if login["label"] != "Username" || login["type"] != nil {
		t.Errorf("the login is %v", login)
	}
	guest.PostJSON("/admin/login", map[string]any{"password": "secret"}).AssertInvalid("username")
}

func TestTheAccountPagesPasswordsAreRevealable(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", letIn[colleague]).Renderer(renderer).PasswordReset()
	guest := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{panel},
		Users:    []laravel.UserProvider{laravel.Users[colleague](&colleagues{})},
	}).Client.NewBrowser()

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
