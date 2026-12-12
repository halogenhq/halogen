package halogen

import (
	"context"
	"errors"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/event"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// The panel's login page, at {path}/login, logs a user in with their login,
// such as their email address, and their password, when the panel's access
// ability lets them in: a user whom it refuses fails as a wrong password
// does. Each failure counts
// against two limits, the login's at five a minute from one address, and
// the address's at five a minute whatever the login, and an attempt over
// either is refused on the login field with the seconds to wait, whatever
// its password, so that the form stays.

const (
	pageLogin     = "Halogen/Auth/Login"
	pageDashboard = "Halogen/Dashboard"
)

// loginLimit is how many failed logins a login and an address may each
// make, as Laravel's login throttle allows.
var loginLimit = rate.PerMinute(5)

// showLogin answers the login page.
func (p *Panel[U]) showLogin(r *web.Request) *web.Response {
	return render(pageLogin, schema.AuthLoginProps{
		Form:                    p.loginForm(r),
		URL:                     urls.To(r, p.path+"/login"),
		RequestPasswordResetURL: schema.Null[string](),
		RegistrationURL:         schema.Null[string](),
		SocialProviders:         []schema.SocialLoginProvider{},
	}, nil)
}

// loginForm returns the login form: the login, as an email address when the
// panel's users log in with one, the password, revealable, and "Remember
// me".
func (p *Panel[U]) loginForm(ctx context.Context) schema.Form {
	login := &schema.TextInput{
		FieldBase:    schema.FieldBase{Name: p.loginField, Label: p.loginLabel(ctx), Required: true, Autofocus: new(true)},
		Autocomplete: schema.AutocompleteUsername,
	}
	if p.loginField == "email" {
		login.Type = schema.TextInputTypeEmail
	}
	password := &schema.TextInput{
		FieldBase:    schema.FieldBase{Name: "password", Label: p.trans(ctx, "auth.login.fields.password", nil), Required: true},
		Autocomplete: schema.AutocompleteCurrentPassword,
		Revealable:   new(true),
		Type:         schema.TextInputTypePassword,
	}
	remember := &schema.Checkbox{FieldBase: schema.FieldBase{Name: "remember", Label: p.trans(ctx, "auth.login.fields.remember", nil)}}
	var components []schema.Component
	for _, builtin := range []schema.BuiltinComponent{{TextInput: login}, {TextInput: password}, {Checkbox: remember}} {
		component, err := schema.ComponentOf(builtin)
		if err != nil {
			// A built-in's typed props always write.
			panic(err)
		}
		components = append(components, component)
	}

	return schema.Form{Columns: grid.Columns(1), Components: components}
}

// loginLabel returns the login field's label: "Email address", or the
// field's name in words.
func (p *Panel[U]) loginLabel(ctx context.Context) string {
	if p.loginField == "email" {
		return p.trans(ctx, "auth.login.fields.email", nil)
	}

	return upperFirst(strings.ReplaceAll(p.loginField, "_", " "))
}

// loginInput returns a login's input, a struct whose fields bind the
// panel's login field, the password and "Remember me", and pointers to the
// three.
func (p *Panel[U]) loginInput() (input any, login, password *string, remember *bool) {
	t := reflect.StructOf([]reflect.StructField{
		{Name: "Login", Type: reflect.TypeFor[string](), Tag: reflect.StructTag(`json:"` + p.loginField + `"`)},
		{Name: "Password", Type: reflect.TypeFor[string](), Tag: `json:"password"`},
		{Name: "Remember", Type: reflect.TypeFor[bool](), Tag: `json:"remember"`},
	})
	value := reflect.New(t)
	fields := value.Elem()

	return value.Interface(), fields.Field(0).Addr().Interface().(*string), fields.Field(1).Addr().Interface().(*string), fields.Field(2).Addr().Interface().(*bool)
}

// login logs the user in from the login page's form, throttled, and sends
// them to the page they asked for before they logged in, or else to the
// panel.
func (p *Panel[U]) login(r *web.Request) *web.Response {
	input, login, password, remember := p.loginInput()
	loginRules := []validation.Rule{rule.Required}
	if p.loginField == "email" {
		loginRules = append(loginRules, rule.Email)
	}
	if err := r.ValidateInto(input,
		rule.Field(login, loginRules...).Label(strings.ToLower(p.loginLabel(r))),
		rule.Field(password, rule.Required).Label(strings.ToLower(p.trans(r, "auth.login.fields.password", nil))),
	); err != nil {
		return web.Fail(err)
	}

	keys := []string{
		"halogen.login:" + strings.ToLower(*login) + "|" + r.IP(),
		"halogen.login.ip:" + r.IP(),
	}
	for _, key := range keys {
		if _, err := rate.Check(r, key, loginLimit); err != nil {
			if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
				dispatch(r, Lockout{Panel: p.path, Login: *login, IP: r.IP()})
				return web.Invalid(p.loginField, p.throttled(r, tooMany.RetryAfter))
			}
			return web.Fail(err)
		}
	}

	user, err := auth.Validate[U](r, *login, *password)
	if err != nil {
		return web.Fail(err)
	}
	// A user whom the panel's access ability refuses fails as a wrong
	// password does, so the login page tells no one who has an account.
	if user != nil {
		allowed, err := isAllowed(auth.Authorize(auth.WithUser(r, user), p.access))
		if err != nil {
			return web.Fail(err)
		}
		if !allowed {
			user = nil
		}
	}
	if user == nil {
		for _, key := range keys {
			if err := rate.Hit(r, key, loginLimit); err != nil {
				return web.Fail(err)
			}
		}
		dispatch(r, LoginFailed{Panel: p.path, Login: *login, IP: r.IP()})
		return web.Invalid(p.loginField, p.trans(r, "auth.login.failed", nil))
	}
	if err := rate.Clear(r, keys[0]); err != nil {
		return web.Fail(err)
	}
	if err := auth.Login(r, user, *remember); err != nil {
		return web.Fail(err)
	}
	dispatch(r, LoggedIn{Panel: p.path, Actor: (*user).AuthIdentifier(), IP: r.IP()})

	target := urls.To(r, p.path)
	if intended, ok := r.Session().Pull[string](p.intendedKey()); ok && intended != "" {
		target = intended
	}

	return web.Redirect(target)
}

// throttled returns the message of a login over its limit, which names the
// seconds to wait, rounded up.
func (p *Panel[U]) throttled(ctx context.Context, wait time.Duration) string {
	seconds := max((wait+time.Second-1)/time.Second, 1)

	return p.transChoice(ctx, "auth.throttled", int(seconds))
}

// logout logs the user out, clears the pages that the browser's history
// keeps of the panel, and goes to the login page.
func (p *Panel[U]) logout(r *web.Request) *web.Response {
	actor := auth.ID(r)
	if err := auth.Logout(r); err != nil {
		return web.Fail(err)
	}
	dispatch(r, LoggedOut{Panel: p.path, Actor: actor})
	inertia.ClearHistory(r)

	return web.Redirect(urls.To(r, p.path+"/login"))
}

// dispatch dispatches a security event, whose listeners' failure, such as
// an audit log's, reports itself rather than fail the request.
func dispatch(r *web.Request, e any) {
	if err := event.Dispatch(r, e); err != nil {
		r.Report(err)
	}
}

// accountRoutes registers the routes of the user's own account under the
// panel's route: a member's notifications, under the panel, or in a panel
// with tenants under each tenant, the path that its pages reach them by.
// The router takes /{tenant}/database-notifications and
// /database-notifications/{id} as equally specific, so a panel with tenants
// keeps them under its tenants alone.
func (p *Panel[U]) accountRoutes(_ *routing.Router, member *routing.Router) {
	if p.tenancy == nil {
		p.notificationRoutes(member)
		return
	}
	p.broadcastingRoutes(member)
	member.Prefix("/{tenant}").Middleware(web.MiddlewareFunc(p.identifyTenant)).Group(p.notificationRoutes)
}
