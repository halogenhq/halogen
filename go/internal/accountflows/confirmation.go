package accountflows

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
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/schema"
)

// Scope puts the request's account scope on its context, for the public
// accounts package and the guests' reads, and sends a visit that a page or
// an action locked for a password confirmation to confirm it.
func (a *Accounts) Scope(r *web.Request, next web.Next) *web.Response {
	scope := &accountsession.Scope{
		Request: r,
		Guest:   a.IsGuestRead(r),
		Path:    a.services.Path,
		Require: a.ConfirmationRequired,
		Switch: func(ctx context.Context, target any) error {
			return a.authorizeSwitch(ctx, target.(auth.Authenticatable))
		},
	}
	if a.EmailChangeVerification {
		scope.Change = func(r *web.Request, user any, email string) error {
			return a.requestChange(r, user.(accounts.HasEmailChangeVerification), email)
		}
	}
	if r.HasSession() && auth.Check(r) {
		if last, ok := r.Session().Value[accountsession.Confirmed](accountsession.ConfirmedKey); ok && last.User == auth.ID(r) {
			age := date.Now(r).Sub(last.At)
			scope.Recent = age >= 0 && age < a.ConfirmationTimeout
		}
	}
	response := next(r.WithContext(accountsession.With(r.Context(), scope)))
	if scope.Destination == "" || response.Status != http.StatusLocked || (r.ExpectsJSON() && r.Header.Get("X-Inertia") == "") {
		return response
	}
	if page := panelsession.WholePage(r); page != nil {
		return page
	}
	if panelsession.IsReadOnly(r) {
		return response
	}
	r.Session().Put(a.services.Intended, scope.Destination)

	return web.Redirect(urls.To(r, a.services.Path+"/confirm-password")).WithStatus(http.StatusSeeOther)
}

func isPasswordConfirmed(ctx context.Context) bool {
	scope := accountsession.From(ctx)

	return scope != nil && scope.Recent
}

// CheckAction refuses action until the user confirms their password, when
// the action requires a confirmation and allowed, its authorization, lets
// it run. A precognitive request only validates, so it passes.
func (a *Accounts) CheckAction(r *web.Request, action schema.Action, allowed error, precognitive bool) error {
	if allowed != nil || precognitive || action.RequiresPasswordConfirmation == nil || !*action.RequiresPasswordConfirmation || isPasswordConfirmed(r) {
		return allowed
	}

	return a.ConfirmationRequired(r, action.Name)
}

// ConfirmationRequired refuses r until the user confirms their password,
// and remembers the page to return to, which reopens the action named
// action, without keeping a submitted body.
func (a *Accounts) ConfirmationRequired(r *web.Request, action string) error {
	if scope := accountsession.From(r); scope != nil {
		target := r.Referer()
		if action == "" && r.Method == http.MethodGet {
			target = r.URL.RequestURI()
		}
		scope.Destination = urls.To(r, returnTo(a.services.Path, target, r.URL.Path, action, r.PathValue("record")))
	}

	return web.Errorf(http.StatusLocked, "%s", a.services.Trans(r, "auth.password_confirmation.required", nil))
}

// ConfirmBefore refuses r, whose answer is JSON and so follows no redirect,
// unless the user confirmed their password recently. The renderer opens the
// confirm page, which leads back to the page that sent r, with query added.
func (a *Accounts) ConfirmBefore(r *web.Request, query string) error {
	if isPasswordConfirmed(r) {
		return nil
	}
	page := returnTo(a.services.Path, r.Referer(), r.URL.Path, "", "")
	separator := "?"
	if strings.Contains(page, "?") {
		separator = "&"
	}
	r.Session().Put(a.services.Intended, urls.To(r, page+separator+query))

	return web.Errorf(http.StatusLocked, "%s", a.services.Trans(r, "auth.password_confirmation.required", nil))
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

func (a *Accounts) enabled(user auth.Authenticatable) []string {
	if a.services.Factors == nil {
		return nil
	}

	return a.services.Factors.Enabled(user)
}

func (a *Accounts) showConfirmation(r *web.Request) *web.Response {
	user := a.users.Current(r)
	intended, _ := r.Session().Value[string](a.services.Intended)
	props := pages.AuthConfirmPassword{URL: urls.To(r, a.services.Path+"/confirm-password"), CancelURL: cmp.Or(intended, urls.To(r, a.services.Path)), Providers: []schema.MultiFactorChallengeProvider{}, Provider: schema.Null[string](), ResendURL: schema.Null[string]()}
	enabled := a.enabled(user)
	if len(enabled) > 0 {
		selected := r.URL.Query().Get("provider")
		if !slices.Contains(enabled, selected) {
			selected = enabled[0]
		}
		props.Provider = schema.NewNullable(selected)
		for _, id := range enabled {
			props.Providers = append(props.Providers, schema.MultiFactorChallengeProvider{ID: id, Label: a.services.Trans(r, "auth.multi_factor."+id+".label", nil), Input: schema.MultiFactorChallengeInput{Type: schema.MultiFactorChallengeInputTypeCode, Length: new(6)}})
		}
		if selected == "email" && !r.IsPrefetch() {
			if !IsPrepared(r, user) {
				err := a.services.Factors.SendEmailCode(r, a.services.Path, user)
				if _, limited := errors.AsType[*rate.TooManyAttemptsError](err); err != nil && !limited {
					return web.Fail(err)
				}
				MarkPrepared(r, user)
			}
			props.ResendURL = schema.NewNullable(props.URL + "/codes")
		}
	}

	return pages.RenderInBrowser(r, props)
}

func (a *Accounts) resend(r *web.Request) *web.Response {
	var answer struct {
		Provider string `json:"provider"`
	}
	if err := r.ValidateInto(&answer); err != nil {
		return web.Fail(err)
	}
	user := a.users.Current(r)
	if answer.Provider != "email" || !slices.Contains(a.enabled(user), "email") {
		return web.Abort(404)
	}
	if err := a.services.Factors.SendEmailCode(r, a.services.Path, user); err != nil {
		return web.Fail(err)
	}
	MarkPrepared(r, user)
	a.notify(r, a.services.Trans(r, "auth.multi_factor.challenge.code_sent", nil), schema.StatusSuccess, false)

	return web.Back()
}

// The next answer from the address waits as long for its turn.
const confirmationTurn = 10 * time.Second

func (a *Accounts) confirm(r *web.Request) *web.Response {
	var answer struct {
		Password string `json:"password"`
		Provider string `json:"provider"`
		Code     string `json:"code"`
	}
	if err := r.ValidateInto(&answer); err != nil {
		return web.Fail(err)
	}
	panel := a.services.Path
	user := a.users.Current(r)
	enabled := a.enabled(user)
	field, key := "password", "auth.password_confirmation.invalid"
	if len(enabled) > 0 {
		field, key = "code", "auth.multi_factor.challenge.invalid"
	}
	// An answer counts against the user's limit before it's verified, and an address's answers take turns, since only
	// a wrong one counts against its limit, so that answers sent at once outrun neither.
	own := "halogen.password_confirmation:" + panel + "|" + auth.ID(r) + "|" + r.IP()
	if _, err := rate.Attempt(r, own, rate.PerMinute(5)); err != nil {
		return a.rateError(r, field, err)
	}
	address := "halogen.password_confirmation.ip:" + r.IP()
	var valid bool
	err := cache.Lock("halogen.password_confirmation.turn:"+r.IP(), confirmationTurn).BlockRun(r, confirmationTurn, func(context.Context) error {
		if _, err := rate.Check(r, address, a.services.LoginLimit); err != nil {
			return err
		}
		var err error
		if len(enabled) == 0 {
			valid = answer.Password != "" && auth.CheckPassword(r, answer.Password)
		} else if id := cmp.Or(answer.Provider, enabled[0]); answer.Code != "" && slices.Contains(enabled, id) {
			switch id {
			case "app":
				valid, err = a.services.Factors.VerifyApp(r, user, answer.Code, "")
			case "email":
				valid, err = a.services.Factors.VerifyEmailCode(r, panel, user, answer.Code)
			}
		}
		if err != nil || valid {
			return err
		}

		return rate.Hit(r, address, a.services.LoginLimit)
	})
	if err != nil {
		return a.rateError(r, field, err)
	}
	if !valid {
		dispatch(r, accounts.PasswordConfirmationFailed{Panel: panel, Actor: auth.ID(r), IP: r.IP()})
		return web.Invalid(field, a.services.Trans(r, key, nil))
	}
	if err := rate.Clear(r, own); err != nil {
		return web.Fail(err)
	}
	r.Session().Put(accountsession.ConfirmedKey, accountsession.Confirmed{User: auth.ID(r), At: date.Now(r)})
	r.Session().Forget(preparedKey)
	dispatch(r, accounts.PasswordConfirmed{Panel: panel, Actor: auth.ID(r), IP: r.IP()})

	return a.services.RedirectIntended(r)
}
