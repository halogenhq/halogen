package halogen

import (
	"cmp"
	"context"
	"errors"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/event"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// The panel's login page, at {path}/login unless LoginRouteSlug sets
// another segment, logs a user in with their login, such as their email
// address, and their password, when the panel's access ability lets them
// in: a user whom it refuses fails as a wrong password does. Each failure
// counts against two limits, the login's at five a minute from one address,
// and the address's whatever the login, at the panel's LoginRateLimit, and
// an attempt over either is refused on the login field with the seconds to
// wait, whatever its password, so that the form stays.

// A minute, as Laravel's login throttle allows, for a login from an address and for an address whatever the login.
var loginLimit = rate.PerMinute(5)

// The next login from the address waits as long for its turn.
const loginTurn = 10 * time.Second

// LoginRateLimit throttles the failed logins from one IP address, whatever
// login they try, to limit rather than five a minute, such as
// rate.PerMinute(10). Above it, every attempt from the address, a right
// password's too, is refused until the limit lets one through. A success
// doesn't count, so staff who share an office's address don't lock each
// other out. The address is the request's IP: behind a load balancer, the
// application trusts it as a proxy, or every user shares its address.
func (p *Panel[U]) LoginRateLimit(limit rate.Limit) *Panel[U] {
	p.checks.sets("LoginRateLimit")
	p.loginRateLimit = &limit

	return p
}

func (p *Panel[U]) showLogin(r *web.Request) *web.Response {
	page := pages.AuthLogin{
		Form:                    accountForm(p.account.login, p.loginForm(r)),
		URL:                     p.loginURL(r),
		RequestPasswordResetURL: p.requestPasswordResetURL(r),
		RegistrationURL:         p.accounts.RegistrationURL(r),
		SocialProviders:         p.accounts.SocialButtons(r),
	}
	page.IconNodes = icons.Prop(page.Form, page.SocialProviders)

	return pages.RenderInBrowser(r, page)
}

func (p *Panel[U]) requestPasswordResetURL(ctx context.Context) schema.Nullable[string] {
	if !p.passwordReset {
		return schema.Null[string]()
	}

	return schema.NewNullable(urls.To(ctx, p.path+"/"+p.requestPasswordResetSlug()))
}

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
		Revealable:   p.revealable(),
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

func (p *Panel[U]) loginLabel(ctx context.Context) string {
	if p.loginField == "email" {
		return p.trans(ctx, "auth.login.fields.email", nil)
	}

	return str.UpperFirst(strings.ReplaceAll(p.loginField, "_", " "))
}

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

// An attempt answers once the timebox has passed, whether or not the account exists, so that its time tells nothing.
func (p *Panel[U]) login(r *web.Request) *web.Response {
	started := time.Now()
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
	authenticate, err := accountCheck(r, p.account.login)
	if err != nil {
		return web.Fail(err)
	}

	// One bucket for the login from the address, and one for the address
	// whatever the login, so that an address can't try one password on many
	// accounts. The address's logins take turns through the check, the
	// password and the count, so that several at once can't all pass the
	// check before the first failure counts.
	buckets := []struct {
		key   string
		limit rate.Limit
	}{
		{"halogen.login:" + accountflows.LoginKey(*login) + "|" + r.IP(), loginLimit},
		{"halogen.login.ip:" + r.IP(), *cmp.Or(p.loginRateLimit, &loginLimit)},
	}
	var user *U
	var lockedOut, refused *web.Response
	err = cache.Lock("halogen.login.turn:"+r.IP(), loginTurn).BlockRun(r, loginTurn, func(context.Context) error {
		for _, bucket := range buckets {
			if _, err := rate.Check(r, bucket.key, bucket.limit); err != nil {
				if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
					p.lockedOut(r, *login, tooMany.RetryAfter)
					lockedOut = web.Invalid(p.loginField, p.throttled(r, tooMany.RetryAfter))
					return nil
				}
				return err
			}
		}
		dispatch(r, auth.AttemptingLogin{Login: *login, Remember: *remember})
		// The page's own check runs before the password, and its refusal
		// counts as a failed attempt.
		if err := authenticate(r); err != nil {
			for _, bucket := range buckets {
				if err := rate.Hit(r, bucket.key, bucket.limit); err != nil {
					return err
				}
			}
			p.loginFailed(r, *login, nil)
			refused = web.Fail(err)
			return nil
		}
		found, err := auth.Validate[U](r, *login, *password)
		if err != nil {
			return err
		}
		// A user whom the panel's access ability refuses fails as a wrong
		// password does, so the login page tells no one who has an account.
		if found != nil {
			allowed, err := isAllowed(auth.Authorize(auth.WithUser(r, found), p.access()))
			if err != nil || allowed {
				user = found
				return err
			}
		}
		for _, bucket := range buckets {
			if err := rate.Hit(r, bucket.key, bucket.limit); err != nil {
				return err
			}
		}
		p.loginFailed(r, *login, found)
		refused = web.Invalid(p.loginField, p.trans(r, "auth.login.failed", nil))

		return nil
	})
	if err != nil {
		return web.Fail(err)
	}
	if lockedOut != nil {
		return lockedOut
	}
	p.waitOut(r, started)
	if refused != nil {
		return refused
	}
	if err := rate.Clear(r, buckets[0].key); err != nil {
		return web.Fail(err)
	}
	return p.afterPassword(r, user, *remember)
}

// Laravel's guard dispatches its events for a login of its own, and the panel checks the credentials apart from it.
func (p *Panel[U]) lockedOut(r *web.Request, login string, retryAfter time.Duration) {
	dispatch(r, Lockout{Panel: p.path, Login: login, IP: r.IP()})
	dispatch(r, auth.LoginThrottled{Login: login, IP: r.IP(), RetryAfter: retryAfter})
}

// The user is known only when the panel denied them, since Laravel tells no package whose password was wrong.
func (p *Panel[U]) loginFailed(r *web.Request, login string, user *U) {
	dispatch(r, LoginFailed{Panel: p.path, Login: login, IP: r.IP()})
	dispatch(r, auth.LoginFailed[U]{User: user, Login: login})
}

func (p *Panel[U]) throttled(ctx context.Context, wait time.Duration) string {
	seconds := max((wait+time.Second-1)/time.Second, 1)

	return p.transChoice(ctx, "auth.throttled", int(seconds))
}

func (p *Panel[U]) logout(r *web.Request) *web.Response {
	actor := auth.ID(r)
	if err := auth.Logout(r); err != nil {
		return web.Fail(err)
	}
	dispatch(r, LoggedOut{Panel: p.path, Actor: actor})
	inertia.ClearHistory(r)

	return p.redirectAcross(p.ownURL(r, p.loginPath()))
}

// A listener's failure, such as an audit log's, is reported rather than failing the request.
func dispatch(r *web.Request, e any) {
	if logged, ok := e.(securityEvent); ok {
		logged.log(r)
	}
	if err := event.Dispatch(r, e); err != nil {
		r.Report(err)
	}
}

// The router takes /{tenant}/database-notifications and /database-notifications/{id} as equally specific.
func (p *Panel[U]) accountRoutes(_ *routing.Router, member *routing.Router) {
	p.userMenuRoute(member).Name("user-menu.actions")
	if p.tenancy == nil {
		p.ownRoutes(member)
		return
	}
	p.passwordRoutes(member)
	p.broadcastingRoutes(member)
	p.tenantGroup(member, func(route *routing.Router) {
		p.userMenuRoute(route)
		p.ownRoutes(route)
	})
}

func (p *Panel[U]) ownRoutes(route *routing.Router) {
	p.passwordRoutes(route)
	p.notificationRoutes(route)
	p.queuedRunRoutes(route)
	p.broadcastingRoutes(route)
}

func (p *Panel[U]) passwordRoutes(route *routing.Router) {
	if p.profile != nil {
		route.Put("/password", p.updatePassword)
	}
}

// A minute, through the password update and the fields that take the current password alike.
var currentPasswordLimit = rate.PerMinute(5)

type passwordUpdate struct {
	CurrentPassword string `json:"current_password"`
	Password        string `json:"password"`
}

func (p *Panel[U]) updatePassword(r *web.Request) *web.Response {
	if _, err := rate.Attempt(r, currentPasswordKey(r), currentPasswordLimit); err != nil {
		if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
			p.throttledToast(r, tooMany)
		}
		return web.Fail(err)
	}
	var form passwordUpdate
	if err := r.ValidateInto(&form,
		rule.Field(&form.CurrentPassword, rule.Required),
		rule.Field(&form.Password, rule.Required, rule.Password, rule.Confirmed),
	); err != nil {
		return web.Fail(err)
	}
	if !auth.CheckPassword(r, form.CurrentPassword) {
		// Laravel for Go's wording of its own current password rule.
		return web.Invalid("current_password", "The password is incorrect.")
	}
	if err := auth.UpdatePassword(r, form.Password); err != nil {
		return web.Fail(err)
	}
	NewNotification(p.trans(r, "auth.profile.password.updated", nil)).Status(schema.StatusSuccess).send(r)

	return web.Back()
}

func currentPasswordKey(ctx context.Context) string {
	return "halogen.password:" + panelOf(ctx) + "|" + auth.ID(ctx)
}
