package auth

import (
	"cmp"
	"context"
	"errors"
	"net/http"
	"net/url"
	"path"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// PasswordConfirmed records a successful password or second-factor check.
type PasswordConfirmed struct{ Panel, Actor, IP string }

// PasswordConfirmationFailed records a refused confirmation.
type PasswordConfirmationFailed struct{ Panel, Actor, IP string }

type requestKey struct{}
type accountRequest struct {
	request       *web.Request
	guest, recent bool
	destination   string
	change        func(*web.Request, HasEmailChangeVerification, string) error
	require       func(*web.Request, string) error
	accounts      any
}

// Request returns the panel request of an action, or nil outside an HTTP request.
func Request(ctx context.Context) *web.Request {
	current, _ := ctx.Value(requestKey{}).(*accountRequest)
	if current == nil {
		return nil
	}
	return current.request.WithContext(ctx)
}

// IsPasswordConfirmed reports whether the current user recently confirmed their identity.
func IsPasswordConfirmed(ctx context.Context) bool {
	current, _ := ctx.Value(requestKey{}).(*accountRequest)
	return current != nil && current.recent
}

// PasswordConfirmation sets how long a user's confirmation remains valid.
func (a *Accounts[U, P]) PasswordConfirmation(timeout time.Duration) P {
	a.set("PasswordConfirmation")
	a.timeout = timeout
	return a.panel
}

// AccountRequest makes the session available to actions and redirects locked visits to confirmation.
func (a *Accounts[U, P]) AccountRequest(r *web.Request, next web.Next) *web.Response {
	current := &accountRequest{guest: a.IsGuestRead(r), request: r, accounts: &a.AccountRoutes, require: a.ConfirmationRequired}
	if a.changeEmail {
		current.change = a.requestChange
	}
	if r.HasSession() && auth.Check(r) {
		if last, ok := r.Session().Value[accountsession.Confirmed](accountsession.ConfirmedKey); ok && last.User == auth.ID(r) {
			age := date.Now(r).Sub(last.At)
			current.recent = age >= 0 && age < a.timeout
		}
	}
	response := next(r.WithContext(context.WithValue(r.Context(), requestKey{}, current)))
	if current.destination == "" || response.Status != http.StatusLocked || (r.ExpectsJSON() && r.Header.Get("X-Inertia") == "") {
		return response
	}
	r.Session().Put(a.Intended, current.destination)
	return web.Redirect(urls.To(r, a.Path+"/confirm-password")).WithStatus(http.StatusSeeOther)
}

// RequirePasswordConfirmation protects a page or action until the user confirms.
func RequirePasswordConfirmation(ctx context.Context) error {
	current, _ := ctx.Value(requestKey{}).(*accountRequest)
	if current == nil {
		return web.Errorf(http.StatusLocked, "Password confirmation required")
	}
	if current.recent {
		return nil
	}
	return current.require(Request(ctx), "")
}

// CheckAction applies confirmation after authorization, leaving validation visits alone.
func (a *Accounts[U, P]) CheckAction(r *web.Request, action schema.Action, allowed error, precognitive bool) error {
	if allowed != nil || precognitive || action.RequiresPasswordConfirmation == nil || !*action.RequiresPasswordConfirmation || IsPasswordConfirmed(r) {
		return allowed
	}
	return a.ConfirmationRequired(r, action.Name)
}

// ConfirmationRequired remembers the requesting page without retaining a submitted body.
func (a *Accounts[U, P]) ConfirmationRequired(r *web.Request, action string) error {
	current, _ := r.Value(requestKey{}).(*accountRequest)
	if current != nil {
		target := r.Referer()
		if action == "" && r.Method == http.MethodGet {
			target = r.URL.RequestURI()
		}
		current.destination = urls.To(r, returnTo(a.Path, target, r.URL.Path, action, r.PathValue("record")))
	}
	return web.Errorf(http.StatusLocked, "%s", a.Trans(r, "auth.password_confirmation.required", nil))
}

func returnTo(panel, referer, run, action, record string) string {
	page, err := url.Parse(referer)
	if err != nil || (page.Path != panel && !strings.HasPrefix(page.Path, panel+"/")) || path.Clean(page.Path) != page.Path || strings.Contains(page.Path, "\\") {
		return panel
	}
	if record != "" && action != "" && run == page.Path+"/"+record+"/actions/"+action {
		query := page.Query()
		query.Del("action")
		query.Del("record")
		page.RawQuery = query.Encode()
		if page.RawQuery != "" {
			page.RawQuery += "&"
		}
		page.RawQuery += "action=" + url.QueryEscape(action) + "&record=" + url.QueryEscape(record)
	}
	return page.RequestURI()
}

func (a *Accounts[U, P]) enabled(user *U) []string {
	if a.MFA == nil {
		return nil
	}
	return a.MFA.Enabled(user)
}

func (a *Accounts[U, P]) showConfirmation(r *web.Request) *web.Response {
	user := auth.User[U](r)
	intended, _ := r.Session().Value[string](a.Intended)
	props := pages.AuthConfirmPassword{URL: urls.To(r, a.Path+"/confirm-password"), CancelURL: cmp.Or(intended, urls.To(r, a.Path)), Providers: []schema.MultiFactorChallengeProvider{}, Provider: schema.Null[string](), ResendURL: schema.Null[string]()}
	enabled := a.enabled(user)
	if len(enabled) > 0 {
		selected := r.URL.Query().Get("provider")
		if !slices.Contains(enabled, selected) {
			selected = enabled[0]
		}
		props.Provider = schema.NewNullable(selected)
		for _, id := range enabled {
			props.Providers = append(props.Providers, schema.MultiFactorChallengeProvider{ID: id, Label: a.Trans(r, "auth.multi_factor."+id+".label", nil), Input: schema.MultiFactorChallengeInput{Type: schema.MultiFactorChallengeInputTypeCode, Length: new(6)}})
		}
		if selected == "email" && !r.IsPrefetch() {
			if !IsPrepared(r, *user) {
				err := a.MFA.SendEmailCode(r, a.Path, user)
				if _, limited := errors.AsType[*rate.TooManyAttemptsError](err); err != nil && !limited {
					return web.Fail(err)
				}
				MarkPrepared(r, *user)
			}
			props.ResendURL = schema.NewNullable(props.URL + "/codes")
		}
	}
	return inertia.RenderPage(props)
}

func (a *Accounts[U, P]) resend(r *web.Request) *web.Response {
	var answer struct {
		Provider string `json:"provider"`
	}
	if err := r.ValidateInto(&answer); err != nil {
		return web.Fail(err)
	}
	user := auth.User[U](r)
	if answer.Provider != "email" || !slices.Contains(a.enabled(user), "email") {
		return web.Abort(404)
	}
	if err := a.MFA.SendEmailCode(r, a.Path, user); err != nil {
		return web.Fail(err)
	}
	MarkPrepared(r, *user)
	a.notify(r, a.Trans(r, "auth.multi_factor.challenge.code_sent", nil), schema.StatusSuccess, false)
	return web.Back()
}

type bucket struct {
	key   string
	limit rate.Limit
}

func (a *Accounts[U, P]) confirm(r *web.Request) *web.Response {
	var answer struct {
		Password string `json:"password"`
		Provider string `json:"provider"`
		Code     string `json:"code"`
	}
	if err := r.ValidateInto(&answer); err != nil {
		return web.Fail(err)
	}
	user := auth.User[U](r)
	enabled := a.enabled(user)
	field, key := "password", "auth.password_confirmation.invalid"
	if len(enabled) > 0 {
		field, key = "code", "auth.multi_factor.challenge.invalid"
	}
	limits := []bucket{{"halogen.password_confirmation:" + a.Path + "|" + auth.ID(r) + "|" + r.IP(), rate.PerMinute(5)}, {"halogen.password_confirmation.ip:" + r.IP(), a.LoginLimit}}
	for _, b := range limits {
		if _, err := rate.Check(r, b.key, b.limit); err != nil {
			return a.rateError(r, field, err)
		}
	}
	var valid bool
	var err error
	if len(enabled) == 0 {
		valid = answer.Password != "" && auth.CheckPassword(r, answer.Password)
	} else if id := cmp.Or(answer.Provider, enabled[0]); answer.Code != "" && slices.Contains(enabled, id) {
		switch id {
		case "app":
			valid, err = a.MFA.VerifyApp(r, user, answer.Code, "")
		case "email":
			valid, err = a.MFA.VerifyEmailCode(r, a.Path, user, answer.Code)
		}
	}
	if err != nil {
		return web.Fail(err)
	}
	if !valid {
		for _, b := range limits {
			if err := rate.Hit(r, b.key, b.limit); err != nil {
				return web.Fail(err)
			}
		}
		dispatch(r, PasswordConfirmationFailed{a.Path, auth.ID(r), r.IP()})
		return web.Invalid(field, a.Trans(r, key, nil))
	}
	if err := rate.Clear(r, limits[0].key); err != nil {
		return web.Fail(err)
	}
	r.Session().Put(accountsession.ConfirmedKey, accountsession.Confirmed{User: auth.ID(r), At: date.Now(r)})
	r.Session().Forget(preparedKey)
	dispatch(r, PasswordConfirmed{a.Path, auth.ID(r), r.IP()})
	return a.RedirectIntended(r)
}
