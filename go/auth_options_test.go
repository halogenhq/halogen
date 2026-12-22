package halogen_test

import (
	"context"
	"encoding/json"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mail"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
)

type reader struct {
	ID       int64  `json:"id"`
	Email    string `json:"email"`
	Verified bool   `json:"-"`
}

func (r reader) AuthIdentifier() string       { return strconv.FormatInt(r.ID, 10) }
func (reader) AuthPassword() string           { return "" }
func (reader) AuthRememberToken() string      { return "" }
func (r reader) HasVerifiedEmail() bool       { return r.Verified }
func (r reader) EmailForVerification() string { return r.Email }
func (r *reader) MailAddress() mail.Address   { return mail.Address{Email: r.Email} }

func readers() auth.Ability[reader] {
	return func(context.Context, *reader) error { return nil }
}

func TestTheLoginPageHidesTheRevealButton(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", readers).Renderer(renderer).PasswordReset().WithoutRevealablePasswords()
	guest := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).Client.NewBrowser()

	login := guest.Get("/admin/login").AssertOK()
	if !login.Prop[bool]("panel.withoutRevealablePasswords") {
		t.Error("the panel reveals passwords")
	}
	form, err := json.Marshal(login.Prop[any]("form"))
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(form), "revealable") {
		t.Errorf("the login's password is revealable: %s", form)
	}
}

func TestARequestForAResetLinkAnswersOnceTheTimeboxHasPassed(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", readers).Renderer(renderer).PasswordReset().Timebox(300 * time.Millisecond)
	guest := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).Client.NewBrowser()

	started := time.Now()
	guest.WithHeader("Referer", "/admin/forgot-password").PostJSON("/admin/forgot-password", map[string]any{"email": "nobody@example.com"})
	if elapsed := time.Since(started); elapsed < 300*time.Millisecond {
		t.Errorf("the request answered after %s", elapsed)
	}
}

func TestATimeboxThatCantWorkStopsTheBoot(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Timebox(0))
	const problem = "halogen: the admin panel: the timebox 0s isn't positive: give Timebox a millisecond or more"
	if !strings.Contains(message, problem) {
		t.Errorf("the boot error doesn't say %q:\n%s", problem, message)
	}
}

// It leaves out the panel's login field.
type nameOnly struct {
	Name string `json:"name"`
}

func TestASignUpFormWithoutTheLoginFieldStopsTheBoot(t *testing.T) {
	page := accounts.NewRegistration(func(p *nameOnly) *form.Form { return form.New(form.NewTextInput(&p.Name)) },
		func(context.Context, nameOnly, string) (*reader, error) { return nil, nil })
	err := halogen.NewPanel("admin", readers).Renderer(halogentest.NewFixtureRenderer()).Registration(page).Check()
	if want := "halogen: registration: add the login field email to the registration form"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error %v doesn't say %q", err, want)
	}
}
