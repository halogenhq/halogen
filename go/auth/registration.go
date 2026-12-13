package auth

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"log/slog"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/event"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// Accounts supplies the panel's account settings and routes.
type Accounts[U auth.Authenticatable, P any] struct {
	panel                              P
	registration                       *Registration[U]
	timeout                            time.Duration
	reads                              map[string]bool
	guests, impersonation, changeEmail bool
	providers                          []*Provider
	link                               func(context.Context, *social.Profile) (*U, error)
	sets                               func(setting string)
	AccountRoutes[U]
}

// NewAccounts gives panel the default three-hour confirmation window. sets,
// if not nil, notes each setting of one value that a setter sets, such as
// Registration, which the panel's boot holds its plugins to.
func NewAccounts[U auth.Authenticatable, P any](panel P, sets func(setting string)) Accounts[U, P] {
	return Accounts[U, P]{panel: panel, timeout: 3 * time.Hour, sets: sets}
}

// set notes that a setter sets setting.
func (a *Accounts[U, P]) set(setting string) {
	if a.sets != nil {
		a.sets(setting)
	}
}

// AccountRoutes connects account handlers to the panel's login and page services.
// RegistrationSlug is the sign-up page's path segment.
type AccountRoutes[U auth.Authenticatable] struct {
	Path, Login, RegistrationSlug, LoginField, Intended string
	Access                                              auth.Ability[U]
	MFA                                                 *MultiFactorAuthentication[U]
	LoginLimit                                          rate.Limit
	Trans                                               func(context.Context, string, map[string]string) string
	Throttled                                           func(context.Context, time.Duration) string
	Notify                                              func(context.Context, schema.Notification)
	Render                                              func(string, any, inertia.Props) *web.Response
	PasswordField                                       func(context.Context, string, string) *schema.TextInput
	AfterPassword                                       func(*web.Request, *U, bool) *web.Response
	LoginFailed, Lockout                                func(*web.Request, string)
	Verification                                        bool
	Verify                                              func(*web.Request)
	RedirectIntended                                    func(*web.Request) *web.Response
}

func (a *AccountRoutes[U]) notify(ctx context.Context, title string, status schema.Status, persistent bool) {
	toast := schema.Notification{Title: title, Status: status}
	if persistent {
		toast.Duration = &schema.NotificationDurationPersistent
	}
	a.Notify(ctx, toast)
}

// MountAccounts registers account routes on the same stack as password login.
func (a *Accounts[U, P]) MountAccounts(route, guest, signedIn, member *routing.Router, services AccountRoutes[U]) {
	a.AccountRoutes = services
	if a.registration != nil {
		guest.Get("/"+a.RegistrationSlug, a.showRegistration).Name("register")
		guest.Post("/"+a.RegistrationSlug, a.register)
	}
	for _, provider := range a.providers {
		name := string(provider.name)
		guest.Get("/auth/"+name+"/redirect", func(r *web.Request) *web.Response { return a.socialRedirect(r, provider) }).Name("social." + name + ".redirect")
		guest.Get("/auth/"+name+"/callback", func(r *web.Request) *web.Response { return a.socialCallback(r, provider) }).Name("social." + name + ".callback")
	}
	if a.changeEmail {
		member.Get("/email-change/verify", a.verifyChange).Name("email-change.verify")
		route.Get("/email-change/revert", a.revertChange).Name("email-change.revert")
	}
	if a.impersonation {
		member.Get("/{impersonation}/{user}", a.start).Where("impersonation", routing.In("impersonation")).Name("impersonation.start")
		signedIn.Delete("/impersonation", a.stop).Name("impersonation.stop")
	}
	member.Get("/confirm-password", a.showConfirmation).Name("confirm-password")
	member.Post("/confirm-password", a.confirm)
	member.Post("/confirm-password/codes", a.resend).Name("confirm-password.codes")
}

// AccountProblems checks the configured account flows before registering routes.
func (a *Accounts[U, P]) AccountProblems(tenants bool, login string) []error {
	problems := a.socialProblems()
	if a.guests && tenants {
		problems = append(problems, errors.New("halogen: a guest belongs to no tenant: drop GuestAccess from the panel with tenants"))
	}
	if a.timeout < 0 {
		problems = append(problems, errors.New("halogen: PasswordConfirmation needs a non-negative timeout"))
	}
	if a.changeEmail {
		if _, ok := any(new(U)).(HasEmailChangeVerification); !ok {
			problems = append(problems, errors.New("halogen: EmailChangeVerification needs a user implementing auth.HasEmailChangeVerification"))
		}
	}
	if a.impersonation {
		if _, ok := any(new(U)).(HasImpersonation); !ok {
			problems = append(problems, errors.New("halogen: Impersonation needs a user implementing auth.HasImpersonation"))
		}
	}
	if a.registration != nil {
		if err := a.registration.check(login); err != nil {
			problems = append(problems, fmt.Errorf("halogen: registration: %w", err))
		}
	}
	return problems
}

// Registration binds the host's sign-up form and creates the user after validation.
type Registration[U auth.Authenticatable] struct {
	form     bind.Form
	err      error
	register func(*web.Request, string, error) (*U, error)
}

// NewRegistration collects the login and the host's other fields in D. The panel adds and checks both password fields.
func NewRegistration[D any, U auth.Authenticatable, F interface {
	BindForm(*bind.Probe) (bind.Form, error)
}](build func(*D) F, register func(context.Context, D, string) (*U, error)) *Registration[U] {
	probe, d := bind.NewProbe[D]()
	form, err := build(d).BindForm(probe)
	return &Registration[U]{form: form, err: err, register: func(r *web.Request, password string, passwordErr error) (*U, error) {
		var input D
		fieldsErr := validate.Fill(r, "", form.Inputs, schema.OperationCreate, &input)
		if fieldsErr != nil || passwordErr != nil {
			var invalid web.InputError
			for _, err := range []error{fieldsErr, passwordErr} {
				if err == nil {
					continue
				}
				inputErr, ok := errors.AsType[*web.InputError](err)
				if !ok {
					return nil, err
				}
				invalid.Fields = append(invalid.Fields, inputErr.Fields...)
			}
			return nil, &invalid
		}
		return register(r, input, password)
	}}
}

func (page *Registration[U]) check(login string) error {
	if page.err != nil {
		return page.err
	}
	found := false
	for _, input := range page.form.Inputs {
		switch input.Field.Column {
		case "password", "password_confirmation":
			return fmt.Errorf("the panel supplies %s: remove it from the registration form", input.Field.Column)
		case login:
			found = true
		}
	}
	if !found {
		return fmt.Errorf("add the login field %s to the registration form", login)
	}
	return nil
}

// Registration offers sign-up on the panel's login page.
func (a *Accounts[U, P]) Registration(page *Registration[U]) P {
	a.set("Registration")
	a.registration = page
	return a.panel
}

// RegistrationURL returns the sign-up link for the login page.
func (a *Accounts[U, P]) RegistrationURL(ctx context.Context) schema.Nullable[string] {
	if a.registration == nil {
		return schema.Null[string]()
	}
	return schema.NewNullable(urls.To(ctx, a.registrationPath()))
}

// registrationPath returns the sign-up page's path.
func (a *Accounts[U, P]) registrationPath() string {
	return strings.TrimSuffix(a.Path, "/") + "/" + a.RegistrationSlug
}

type registrationProps struct {
	Form     schema.Form `json:"form"`
	URL      string      `json:"url"`
	LoginURL string      `json:"loginUrl"`
}

func (a *Accounts[U, P]) showRegistration(r *web.Request) *web.Response {
	page := a.registration
	form, err := bind.Adjust(r, page.form.Adjustments, page.form.Schema)
	if err != nil {
		return web.Fail(err)
	}
	form.Components = append([]schema.Component{}, form.Components...)
	for _, name := range []string{"password", "password_confirmation"} {
		field := a.PasswordField(r, name, "auth.registration.fields."+name)
		component, err := schema.ComponentOf(schema.BuiltinComponent{TextInput: field})
		if err != nil {
			return web.Fail(err)
		}
		form.Components = append(form.Components, component)
	}
	return a.Render(string(schema.PageComponentAuthRegister), registrationProps{form, urls.To(r, a.registrationPath()), urls.To(r, a.Login)}, nil)
}

// Registered records a successful sign-up.
type Registered struct{ Panel, Actor, IP string }

func (a *Accounts[U, P]) register(r *web.Request) *web.Response {
	body, err := r.Bind[map[string]any]()
	if err != nil {
		return web.Fail(err)
	}
	login, _ := body[a.LoginField].(string)
	for _, key := range []string{"halogen.registration.ip:" + a.Path + "|" + r.IP(), "halogen.registration:" + a.Path + "|" + strings.ToLower(strings.TrimSpace(login))} {
		if _, err := rate.Attempt(r, key, rate.PerMinute(2)); err != nil {
			return a.rateError(r, a.LoginField, err)
		}
	}
	var input struct {
		Password string `json:"password"`
	}
	passwordErr := r.ValidateInto(&input, rule.Field(&input.Password, rule.Required, rule.Password, rule.Confirmed))
	user, err := a.registration.register(r, input.Password, passwordErr)
	if err != nil {
		return web.Fail(err)
	}
	if user == nil {
		return web.Fail(errors.New("halogen: registration returned no user"))
	}
	if err := auth.Login(r, user, false); err != nil {
		return web.Fail(err)
	}
	dispatch(r, Registered{a.Path, (*user).AuthIdentifier(), r.IP()})
	home := urls.To(r, a.Path)
	if a.Verification {
		a.Verify(r)
		r.Session().Put("halogen.verification.prompt", a.Path+"/verify-email")
		r.Session().Put(a.Intended, home)
		return web.Redirect(urls.To(r, a.Path+"/verify-email"))
	}
	return web.Redirect(home)
}

// VerificationPrompt returns the sign-up panel's prompt after the application verifies the link.
func VerificationPrompt(r *web.Request, fallback string) string {
	prompt, _ := r.Session().Pull[string]("halogen.verification.prompt")
	return urls.To(r, cmp.Or(prompt, fallback))
}

func (a *Accounts[U, P]) rateError(r *web.Request, field string, err error) *web.Response {
	if limit, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		return web.Invalid(field, a.Throttled(r, limit.RetryAfter))
	}
	return web.Fail(err)
}

func dispatch(r *web.Request, e any) {
	slog.InfoContext(r, "Panel account event", "event", fmt.Sprintf("%T", e), "details", e)
	if err := event.Dispatch(r, e); err != nil {
		r.Report(err)
	}
}
