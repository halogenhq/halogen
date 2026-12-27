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
	"go.laravel.com/date"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/schema"
)

// The session key of the page that a confirmation returns to. The panel's
// intended URL stays for the gates, so a user who sets up a required factor
// still reaches the page that they wanted.
const confirmationReturnKey = "halogen.password_confirmation.return"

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
		scope.Recent = a.isRecent(r)
		if user := a.users.Current(r); user != nil && !a.HasPassword(user) {
			scope.Confirm = accounts.RequirePasswordConfirmation
		}
	}
	response := next(r.WithContext(accountsession.With(r.Context(), scope)))
	if scope.Destination == "" || response.Status != http.StatusLocked {
		return response
	}
	if page := panelsession.WholePage(r); page != nil {
		return page
	}
	if panelsession.IsReadOnly(r) {
		return response
	}
	r.Session().Put(confirmationReturnKey, scope.Destination)
	if isFetch(r) {
		return response
	}

	return web.Redirect(urls.To(r, a.services.url("/confirm-password"))).WithStatus(http.StatusSeeOther)
}

// A script's request, which reads the refusal and visits the confirm page
// itself.
func isFetch(r *web.Request) bool {
	return r.ExpectsJSON() && r.Header.Get("X-Inertia") == ""
}

// Confirmed returns ctx for a queued run of user, whose request confirmed
// what its form asks.
func (a *Accounts) Confirmed(ctx context.Context, user auth.Authenticatable) context.Context {
	if a.HasPassword(user) {
		return ctx
	}

	return bind.WithoutPassword(ctx, func(context.Context) error { return nil })
}

// A user with neither a password nor a second factor has only their login to
// show.
func (a *Accounts) isRecent(r *web.Request) bool {
	if a.isWithinTimeout(r, accountsession.ConfirmedKey) {
		return true
	}
	user := a.users.Current(r)

	return user != nil && !a.HasPassword(user) && len(a.enabled(user)) == 0 && a.isWithinTimeout(r, accountsession.LoggedInKey)
}

// HasPassword reports whether user can confirm it's them with a password,
// which nobody can on a panel without a password login.
func (a *Accounts) HasPassword(user auth.Authenticatable) bool {
	return !a.WithoutPasswordLogin && user.AuthPassword() != ""
}

// The session's entry names its user, so that an impersonation inherits
// neither the impersonator's confirmation nor their login.
func (a *Accounts) isWithinTimeout(r *web.Request, key string) bool {
	user := a.users.Current(r)
	if user == nil {
		return false
	}
	last, ok := accountsession.ConfirmedOf(r.Session(), key, user)
	if !ok || !last.IsOf(r, user) {
		return false
	}
	age := date.Now(r).Sub(last.At)

	return age >= 0 && age < a.ConfirmationTimeout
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
		if action == "" && r.Method == http.MethodGet && !isFetch(r) {
			target = r.URL.RequestURI()
		}
		scope.Destination = urls.To(r, returnTo(a.services.Path, target, r.URL.Path, action, r.PathValue("record")))
	}

	return web.Errorf(http.StatusLocked, "%s", a.services.Trans(r, "auth.password_confirmation.required", nil))
}

// AllowRequiredSetUp lets a recent login stand for the confirmation when the
// panel forces the user to set up their first second factor. Anywhere else,
// a stolen session could turn a factor of its own on and confirm with that.
func (a *Accounts) AllowRequiredSetUp(r *web.Request, next web.Next) *web.Response {
	user := a.users.Current(r)
	required, err := a.services.Factors.IsRequired(r, user)
	if err != nil {
		return web.Fail(err)
	}
	if required && len(a.enabled(user)) == 0 && a.isWithinTimeout(r, accountsession.LoggedInKey) {
		accountsession.From(r).Recent = true
	}

	return next(r)
}

// CheckConfirmed refuses r unless the user confirmed their password
// recently. The confirm page leads back to the page that sent r.
func (a *Accounts) CheckConfirmed(r *web.Request) error {
	if isPasswordConfirmed(r) {
		return nil
	}

	return a.ConfirmationRequired(r, "")
}

// RequireConfirmation is Laravel's password.confirm.
func (a *Accounts) RequireConfirmation(r *web.Request, next web.Next) *web.Response {
	if err := a.CheckConfirmed(r); err != nil {
		return web.Fail(err)
	}

	return next(r)
}

// ConfirmBefore refuses r, whose answer is JSON and so follows no redirect,
// unless the user confirmed their password recently. The renderer opens the
// confirm page, which leads back to the page that sent r, with query added.
func (a *Accounts) ConfirmBefore(r *web.Request, query string) error {
	if isPasswordConfirmed(r) {
		return nil
	}
	if scope := accountsession.From(r); scope != nil {
		page := returnTo(a.services.Path, r.Referer(), r.URL.Path, "", "")
		separator := "?"
		if strings.Contains(page, "?") {
			separator = "&"
		}
		scope.Destination = urls.To(r, page+separator+query)
	}

	return web.Errorf(http.StatusLocked, "%s", a.services.Trans(r, "auth.password_confirmation.required", nil))
}

func returnTo(panel, referer, run, action, record string) string {
	page, err := url.Parse(referer)
	if err != nil || (page.Path != panel && !strings.HasPrefix(page.Path, strings.TrimSuffix(panel, "/")+"/")) || path.Clean(page.Path) != page.Path || strings.Contains(page.Path, "\\") {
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
	returns, _ := r.Session().Value[string](confirmationReturnKey)
	user := a.users.Current(r)
	props := schema.PasswordConfirmation{
		HasPassword: a.HasPassword(user),
		URL:         urls.To(r, a.services.url("/confirm-password")), CancelURL: cmp.Or(returns, urls.To(r, a.services.Path)),
		Providers: []schema.MultiFactorChallengeProvider{}, Provider: schema.Null[string](), ResendURL: schema.Null[string](),
	}
	if a.services.Factors == nil {
		return answerConfirmation(r, props)
	}
	asked, err := a.services.Factors.Ask(r, a.services.Path, user, a.services.Trans)
	if err != nil {
		return web.Fail(err)
	}
	props.Providers, props.PasskeyOptions, props.HasRecovery = asked.Providers, asked.PasskeyOptions, a.services.Factors.HasRecovery(user)
	if asked.Provider != "" {
		props.Provider = schema.NewNullable(asked.Provider)
	}
	if asked.CodeSent {
		props.ResendURL = schema.NewNullable(props.URL + "/codes")
	}

	return answerConfirmation(r, props)
}

// The dialog over an action asks for the page's props alone.
func answerConfirmation(r *web.Request, props schema.PasswordConfirmation) *web.Response {
	if isFetch(r) {
		return web.JSON(props).WithHeader("Cache-Control", "no-store")
	}

	return pages.RenderInBrowser(r, pages.AuthConfirmPassword{PasswordConfirmation: props})
}

func (a *Accounts) confirmationStatus(r *web.Request) *web.Response {
	return web.JSON(schema.PasswordConfirmationStatus{Confirmed: isPasswordConfirmed(r)}).WithHeader("Cache-Control", "no-store")
}

func (a *Accounts) resend(r *web.Request) *web.Response {
	var answer struct {
		Provider string `json:"provider"`
	}
	if err := r.ValidateInto(&answer); err != nil {
		return web.Fail(err)
	}
	user := a.users.Current(r)
	if !slices.Contains(a.enabled(user), answer.Provider) {
		return web.Abort(404)
	}
	sent, err := a.services.Factors.SendCode(r, a.services.Path, user, answer.Provider)
	if err != nil {
		if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
			a.services.NotifyThrottled(r, tooMany)
		}
		return web.Fail(err)
	}
	if !sent {
		return web.Abort(404)
	}
	if isFetch(r) {
		return web.NoContent().WithStatus(http.StatusAccepted)
	}
	a.notify(r, a.services.Trans(r, "auth.multi_factor.challenge.code_sent", nil), schema.StatusSuccess, false)

	return web.Back()
}

// The next answer from the network waits as long for its turn.
const confirmationTurn = 10 * time.Second

// What a user answers from every network together.
var confirmationsByUser = rate.Per(20, 10*time.Minute)

func (a *Accounts) confirm(r *web.Request) *web.Response {
	var answer struct {
		Password string                        `json:"password"`
		Provider string                        `json:"provider"`
		Code     string                        `json:"code"`
		Recovery validation.Sometimes[*string] `json:"recovery_code"`
	}
	if err := r.ValidateInto(&answer); err != nil {
		return web.Fail(err)
	}
	panel := a.services.Path
	user := a.users.Current(r)
	enabled := a.enabled(user)
	field, key := "password", "auth.password_confirmation.invalid"
	sent, isRecovery := answer.Recovery.Get()
	recovery := optional.Value(sent)
	switch {
	// The framework reads an empty recovery code as null: a wrong one, whose error shows where the user types it.
	case len(enabled) > 0 && isRecovery:
		field, key = "recovery_code", "auth.multi_factor.challenge.invalid_recovery_code"
	case len(enabled) > 0:
		field, key = "code", "auth.multi_factor.challenge.invalid"
	}
	// An answer counts against the user's limit before it's verified, and a network's answers take turns, since only
	// a wrong one counts against its limit, so that answers sent at once outrun neither.
	network := r.IPNetwork()
	own := "halogen.password_confirmation:" + panel + "|" + auth.ID(r) + "|" + network
	if _, err := rate.Attempt(r, own, rate.PerMinute(5)); err != nil {
		return a.rateError(r, field, err)
	}
	anywhere := "halogen.password_confirmation.user:" + panel + "|" + auth.ID(r)
	if _, err := rate.Attempt(r, anywhere, confirmationsByUser); err != nil {
		return a.rateError(r, field, err)
	}
	byNetwork := "halogen.password_confirmation.ip:" + network
	var valid bool
	err := turn.Run(r, "halogen.password_confirmation.turn:"+network, confirmationTurn, confirmationTurn, func(context.Context) error {
		if _, err := rate.Check(r, byNetwork, a.services.LoginLimit); err != nil {
			return err
		}
		var err error
		switch {
		case field == "password":
			valid = answer.Password != "" && a.HasPassword(user) && auth.CheckPassword(r, answer.Password)
		case recovery != "":
			valid, err = a.services.Factors.SpendRecoveryCode(r, user, recovery)
		default:
			valid, err = a.services.Factors.Verify(r, panel, user, answer.Provider, answer.Code)
		}
		if err != nil || valid {
			return err
		}

		return rate.Hit(r, byNetwork, a.services.LoginLimit)
	})
	if err != nil {
		return a.rateError(r, field, err)
	}
	if !valid {
		dispatch(r, accounts.PasswordConfirmationFailed{Panel: panel, Actor: auth.ID(r), IP: r.IP()})
		return web.Invalid(field, a.services.Trans(r, key, nil))
	}
	if err := errors.Join(rate.Clear(r, own), rate.Clear(r, anywhere)); err != nil {
		return web.Fail(err)
	}
	accountsession.PutConfirmed(r.Session(), accountsession.ConfirmedKey, a.users.Current(r), date.Now(r))
	r.Session().Forget(preparedKey)
	dispatch(r, accounts.PasswordConfirmed{Panel: panel, Actor: auth.ID(r), IP: r.IP()})

	// The page to return to stays for a visit that waits on the confirm page, in another tab.
	if isFetch(r) {
		return web.NoContent().WithStatus(http.StatusCreated)
	}
	returns, _ := r.Session().Pull[string](confirmationReturnKey)

	return web.Redirect(cmp.Or(returns, urls.To(r, panel)))
}
