package halogen

import (
	"errors"
	"fmt"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	factors "halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/schema"
)

const (
	factorPath    = "/multi-factor-authentication"
	challengePath = factorPath + "/challenge"
	setupPath     = factorPath + "/set-up"
)

// MultiFactorAuthentication challenges every session of a user with a second factor.
func (p *Panel[U]) MultiFactorAuthentication(m *factors.MultiFactorAuthentication[U]) *Panel[U] {
	p.checks.sets("MultiFactorAuthentication")
	p.mfa = m
	return p
}

func (p *Panel[U]) factorProblems() []error {
	if p.mfa == nil {
		return nil
	}
	var problems []error
	if p.profile == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel needs a Profile where users manage multi-factor authentication", p.id))
	}
	if err := p.mfa.Check(); err != nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, err))
	}
	return problems
}

func (p *Panel[U]) factorRoutes(route, member *routing.Router) *routing.Router {
	if p.mfa == nil {
		return member
	}
	route.Get(challengePath, p.challenge).Name("multi-factor-authentication.challenge")
	route.Post(challengePath, p.challenge)
	if p.mfa.HasEmail() {
		route.Post(challengePath+"/codes", p.challenge)
	}
	challenged := member.Middleware(web.MiddlewareFunc(p.requireChallenge))
	challenged.Get(setupPath, p.showSetup).Name("multi-factor-authentication.set-up")
	p.factorManagement(challenged)
	if p.tenancy != nil {
		// The profile posts under its page's path, which is the tenant's.
		p.tenantGroup(challenged, p.factorManagement)
	}
	return challenged.Middleware(web.MiddlewareFunc(p.requireSetup))
}

func (p *Panel[U]) factorManagement(challenged *routing.Router) {
	if p.mfa.HasApp() {
		challenged.Get(factorPath+"/app/create", p.createAuthenticator)
		challenged.Post(factorPath+"/app", p.manageAuthenticator)
		challenged.Delete(factorPath+"/app", p.manageAuthenticator)
		challenged.Post(factorPath+"/app/recovery-codes", p.manageAuthenticator)
	}
	if p.mfa.HasEmail() {
		challenged.Post(factorPath+"/email/codes", p.sendEmailCode)
		challenged.Post(factorPath+"/email", p.manageEmail)
		challenged.Delete(factorPath+"/email", p.manageEmail)
	}
}

func (p *Panel[U]) afterPassword(r *web.Request, user *U, remember bool) *web.Response {
	if p.mfa != nil {
		factors.Forget(r)
		if p.mfa.IsEnabled(user) {
			if err := factors.Begin(r, p.path, *user, remember); err != nil {
				return web.Fail(err)
			}
			return web.Redirect(urls.To(r, p.path+challengePath))
		}
	}
	return p.finishLogin(r, user, remember)
}

func (p *Panel[U]) finishLogin(r *web.Request, user *U, remember bool) *web.Response {
	if err := auth.Login(r, user, remember); err != nil {
		return web.Fail(err)
	}
	if p.mfa != nil && p.mfa.IsEnabled(user) {
		factors.Pass(r, *user)
	}
	dispatch(r, LoggedIn{Panel: p.path, Actor: (*user).AuthIdentifier(), IP: r.IP()})
	return p.redirectIntended(r)
}

func (p *Panel[U]) factorGate(r *web.Request, user *U) string {
	if p.mfa == nil || user == nil {
		return ""
	}
	if p.mfa.IsEnabled(user) {
		if !factors.HasPassed(r, *user) {
			return challengePath
		}
	} else if p.mfa.IsRequired(user) {
		return setupPath
	}
	return ""
}

func (p *Panel[U]) requireChallenge(r *web.Request, next web.Next) *web.Response {
	if p.factorGate(r, auth.User[U](r)) == challengePath {
		return p.requireFactor(r, challengePath, "auth.multi_factor.challenge.required")
	}
	return next(r)
}

func (p *Panel[U]) requireSetup(r *web.Request, next web.Next) *web.Response {
	if p.factorGate(r, auth.User[U](r)) == setupPath {
		return p.requireFactor(r, setupPath, "auth.multi_factor.set_up.required")
	}
	return next(r)
}

func (p *Panel[U]) requireFactor(r *web.Request, path, key string) *web.Response {
	if r.ExpectsJSON() {
		return web.Fail(web.Errorf(http.StatusForbidden, "%s", p.trans(r, key, nil)))
	}
	if r.Method == http.MethodGet && !r.IsPrefetch() {
		r.Session().Put(p.intendedKey(), r.FullURL())
	}
	return web.Redirect(urls.To(r, p.path+path))
}

type factorAnswer struct {
	Provider string `json:"provider"`
	Code     string `json:"code"`
	Recovery string `json:"recovery_code"`
}

func (p *Panel[U]) attemptFactor(r *web.Request, user *U) (factorAnswer, error) {
	var input factorAnswer
	if err := r.ValidateInto(&input); err != nil {
		return input, err
	}
	input.Code = strings.TrimSpace(input.Code)
	input.Recovery = strings.TrimSpace(input.Recovery)
	_, err := rate.Attempt(r, "halogen.mfa:"+p.path+":"+(*user).AuthIdentifier(), rate.PerMinute(5))
	if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		p.throttledToast(r, tooMany)
	}
	return input, err
}

func (p *Panel[U]) invalidFactor(r *web.Request, recovery bool) *web.Response {
	if recovery {
		return web.Invalid("recovery_code", p.trans(r, "auth.multi_factor.challenge.invalid_recovery_code", nil))
	}
	return web.Invalid("code", p.trans(r, "auth.multi_factor.challenge.invalid", nil))
}

func (p *Panel[U]) challenge(r *web.Request) *web.Response {
	user := auth.User[U](r)
	logged := user != nil
	var remember bool
	if logged {
		if err := auth.Authorize(r, p.access); err != nil {
			return web.Fail(err)
		}
		if p.factorGate(r, user) != challengePath {
			return p.redirectIntended(r)
		}
	} else {
		var expired bool
		var err error
		user, remember, expired, err = p.mfa.Pending(r, p.path)
		if err != nil {
			return web.Fail(err)
		}
		if expired {
			factors.Forget(r)
			NewNotification(p.trans(r, "auth.multi_factor.challenge.expired", nil)).Status(StatusWarning).send(r)
		}
		if user == nil {
			return web.Redirect(p.loginURL(r))
		}
		if err := auth.Authorize(auth.WithUser(r, user), p.access); err != nil {
			return web.Fail(err)
		}
	}
	enabled := p.mfa.Enabled(user)
	if r.Method == http.MethodGet {
		return p.showChallenge(r, user, enabled, logged)
	}
	if strings.HasSuffix(r.URL.Path, "/codes") {
		var input factorAnswer
		if err := r.ValidateInto(&input); err != nil {
			return web.Fail(err)
		}
		if input.Provider != "email" || !slices.Contains(enabled, "email") {
			return web.Fail(web.Errorf(404, "Not Found"))
		}
		return p.mailCode(r, user)
	}
	input, err := p.attemptFactor(r, user)
	if err != nil {
		return web.Fail(err)
	}
	if input.Provider == "" {
		input.Provider = enabled[0]
	}
	var accepted bool
	switch {
	case input.Recovery != "" || input.Provider == "app":
		accepted, err = p.mfa.VerifyApp(r, user, input.Code, input.Recovery)
	case input.Provider == "email" && slices.Contains(enabled, "email"):
		accepted, err = p.mfa.VerifyEmailCode(r, p.path, user, input.Code)
	}
	if err != nil {
		return web.Fail(err)
	}
	if !accepted {
		return p.invalidFactor(r, input.Recovery != "")
	}
	if !logged {
		return p.finishLogin(r, user, remember)
	}
	factors.Pass(r, *user)
	return p.redirectIntended(r)
}

func (p *Panel[U]) showChallenge(r *web.Request, user *U, enabled []string, logged bool) *web.Response {
	provider := r.URL.Query().Get("provider")
	if !slices.Contains(enabled, provider) {
		provider = enabled[0]
	}
	state := p.mfa.State(user)
	props := schema.AuthMultiFactorChallengeProps{
		Provider: provider, IsLoggedIn: logged, HasRecovery: state.App != nil && state.App.IsEnabled && state.App.RecoveryCodesRemaining > 0,
		URL: urls.To(r, p.path+challengePath), LoginURL: p.loginURL(r), ResendURL: schema.Null[string](),
	}
	for _, id := range enabled {
		props.Providers = append(props.Providers, schema.MultiFactorChallengeProvider{
			ID: id, Label: p.trans(r, "auth.multi_factor."+id+".label", nil),
			Input: schema.MultiFactorChallengeInput{Type: schema.MultiFactorChallengeInputTypeCode, Length: new(6)},
		})
	}
	if provider == "email" && !r.IsPrefetch() {
		if !factors.IsPrepared(r, *user) {
			err := p.mfa.SendEmailCode(r, p.path, user)
			if _, throttled := errors.AsType[*rate.TooManyAttemptsError](err); err != nil && !throttled {
				return web.Fail(err)
			}
			factors.MarkPrepared(r, *user)
		}
		props.ResendURL = schema.NewNullable(props.URL + "/codes")
	}
	return render(string(schema.PageComponentAuthMultiFactorChallenge), props, nil)
}
