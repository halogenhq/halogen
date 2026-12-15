package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

const (
	factorPath    = "/multi-factor-authentication"
	challengePath = factorPath + "/challenge"
	setupPath     = factorPath + "/set-up"
)

// MultiFactorAuthentication challenges every session of a user with a second
// factor. It replaces the providers that MultiFactorAuthenticationProvider
// added before it.
func (p *Panel[U]) MultiFactorAuthentication(m *accounts.MultiFactorAuthentication[U]) *Panel[U] {
	p.checks.sets("MultiFactorAuthentication")
	p.mfa = m
	return p
}

// MultiFactorAuthenticationProvider adds provider to the panel's
// MultiFactorAuthentication, after the host's providers, or turns it on
// with provider alone: a plugin's second factor, such as codes by text
// message, beside the host's own. A later MultiFactorAuthentication
// replaces it.
func (p *Panel[U]) MultiFactorAuthenticationProvider(provider accounts.MultiFactorAuthenticationProvider[U]) *Panel[U] {
	if p.mfa == nil {
		p.mfa = accounts.NewMultiFactorAuthentication[U]()
	}
	p.mfa.Provider(provider)

	return p
}

// factorProblems binds the panel's second factors to the user model, and
// returns what keeps them from working.
func (p *Panel[U]) factorProblems() []error {
	if p.mfa == nil {
		p.factors = nil
		return nil
	}
	p.factors = accountflows.NewMultiFactor(p.mfa)
	var problems []error
	if p.profile == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel needs a Profile where users manage multi-factor authentication", p.id))
	}
	if err := p.factors.Check(); err != nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, err))
	}
	return append(problems, p.bindFactorActions()...)
}

// bindFactorActions checks the IDs of the host's and the plugins' own
// providers and binds the actions that manage each.
func (p *Panel[U]) bindFactorActions() []error {
	var problems []error
	p.factorActions = map[string][]*bind.Action{}
	for _, provider := range p.factors.Providers() {
		id := provider.ID()
		if !names.IsKebab(id) || id == "app" || id == "email" {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's multi-factor authentication provider ID %q isn't one of its own in kebab case, such as sms: app and email are the built-in providers'", p.id, id))
			continue
		}
		managed, ok := provider.(accounts.MultiFactorAuthenticationProviderActions)
		if !ok {
			continue
		}
		names := map[string]bool{}
		for _, item := range managed.Actions() {
			action, err := item.BindMenuAction(bind.ActionTarget{User: reflect.TypeFor[U]()})
			if err != nil {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's multi-factor authentication provider %s: %w", p.id, id, err))
				continue
			}
			if names[action.Schema.Name] {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's multi-factor authentication provider %s has the action %s twice: add it once", p.id, id, action.Schema.Name))
				continue
			}
			names[action.Schema.Name] = true
			p.factorActions[id] = append(p.factorActions[id], action)
		}
	}

	return problems
}

func (p *Panel[U]) factorRoutes(route, member *routing.Router) *routing.Router {
	if p.factors == nil {
		return member
	}
	route.Get(challengePath, p.challenge).Name("multi-factor-authentication.challenge")
	route.Post(challengePath, p.challenge)
	if p.factors.HasEmail() {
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
	if p.factors.HasApp() {
		challenged.Get(factorPath+"/app/create", p.createAuthenticator)
		challenged.Post(factorPath+"/app", p.manageAuthenticator)
		challenged.Delete(factorPath+"/app", p.manageAuthenticator)
		challenged.Post(factorPath+"/app/recovery-codes", p.manageAuthenticator)
	}
	if p.factors.HasEmail() {
		challenged.Post(factorPath+"/email/codes", p.sendEmailCode)
		challenged.Post(factorPath+"/email", p.manageEmail)
		challenged.Delete(factorPath+"/email", p.manageEmail)
	}
	// One route per provider: a {provider} segment would meet the tenant's.
	for _, provider := range p.factors.Providers() {
		challenged.Post(factorPath+"/"+provider.ID()+"/actions/{action}", p.runFactorAction(provider.ID())).Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
	}
}

func (p *Panel[U]) afterPassword(r *web.Request, user *U, remember bool) *web.Response {
	if p.factors != nil {
		accountflows.Forget(r)
		if p.factors.IsEnabled(user) {
			if err := accountflows.Begin(r, p.path, *user, remember); err != nil {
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
	if p.factors != nil && p.factors.IsEnabled(user) {
		accountflows.Pass(r, *user)
	}
	dispatch(r, LoggedIn{Panel: p.path, Actor: (*user).AuthIdentifier(), IP: r.IP()})
	return p.redirectIntended(r)
}

func (p *Panel[U]) factorGate(r *web.Request, user *U) string {
	if p.factors == nil || user == nil {
		return ""
	}
	if p.factors.IsEnabled(user) {
		if !accountflows.HasPassed(r, *user) {
			return challengePath
		}
	} else if p.factors.IsRequired(user) {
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
		if err := auth.Authorize(r, p.access()); err != nil {
			return web.Fail(err)
		}
		if p.factorGate(r, user) != challengePath {
			return p.redirectIntended(r)
		}
	} else {
		var expired bool
		var err error
		user, remember, expired, err = p.factors.Pending(r, p.path)
		if err != nil {
			return web.Fail(err)
		}
		if expired {
			accountflows.Forget(r)
			NewNotification(p.trans(r, "auth.multi_factor.challenge.expired", nil)).Status(schema.StatusWarning).send(r)
		}
		if user == nil {
			return web.Redirect(p.loginURL(r))
		}
		if err := auth.Authorize(auth.WithUser(r, user), p.access()); err != nil {
			return web.Fail(err)
		}
	}
	enabled := p.factors.Enabled(user)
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
	provider, custom := p.factors.ProviderOf(input.Provider)
	switch {
	case custom && slices.Contains(enabled, input.Provider) && input.Recovery == "":
		accepted, err = provider.Verify(r, p.factorChallenge(r, user), input.Code)
	case input.Recovery != "" || input.Provider == "app":
		accepted, err = p.factors.VerifyApp(r, user, input.Code, input.Recovery)
	case input.Provider == "email" && slices.Contains(enabled, "email"):
		accepted, err = p.factors.VerifyEmailCode(r, p.path, user, input.Code)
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
	accountflows.Pass(r, *user)
	return p.redirectIntended(r)
}

func (p *Panel[U]) showChallenge(r *web.Request, user *U, enabled []string, logged bool) *web.Response {
	provider := r.URL.Query().Get("provider")
	if !slices.Contains(enabled, provider) {
		provider = enabled[0]
	}
	state := p.factors.State(user)
	props := pages.AuthMultiFactorChallenge{
		Provider: provider, IsLoggedIn: logged, HasRecovery: state.App != nil && state.App.IsEnabled && state.App.RecoveryCodesRemaining > 0,
		URL: urls.To(r, p.path+challengePath), LoginURL: p.loginURL(r), ResendURL: schema.Null[string](),
	}
	for _, id := range enabled {
		offered := schema.MultiFactorChallengeProvider{
			ID: id, Label: p.trans(r, "auth.multi_factor."+id+".label", nil),
			Input: schema.MultiFactorChallengeInput{Type: schema.MultiFactorChallengeInputTypeCode, Length: new(6)},
		}
		if custom, ok := p.factors.ProviderOf(id); ok {
			offered.Label, offered.Input = custom.Label(r), custom.Input()
		}
		props.Providers = append(props.Providers, offered)
	}
	if custom, ok := p.factors.ProviderOf(provider); ok && !r.IsPrefetch() {
		if err := custom.Prepare(r, p.factorChallenge(r, user)); err != nil {
			return web.Fail(err)
		}
	}
	if provider == "email" && !r.IsPrefetch() {
		if !accountflows.IsPrepared(r, *user) {
			err := p.factors.SendEmailCode(r, p.path, user)
			if _, throttled := errors.AsType[*rate.TooManyAttemptsError](err); err != nil && !throttled {
				return web.Fail(err)
			}
			accountflows.MarkPrepared(r, *user)
		}
		props.ResendURL = schema.NewNullable(props.URL + "/codes")
	}
	return inertia.RenderPage(props)
}

// factorChallenge returns the challenge of user on the panel, in the
// session of r.
func (p *Panel[U]) factorChallenge(r *web.Request, user *U) accounts.Challenge[U] {
	return accounts.Challenge[U]{User: user, Panel: p.path, Session: r.Session().ID()}
}

// runFactorAction returns the handler that runs an action that manages the
// provider id of the host's or a plugin's own for the logged-in user, POST
// {panel}/multi-factor-authentication/{id}/actions/{action}, as the user
// menu's actions run. An action that the provider doesn't have is a 404.
func (p *Panel[U]) runFactorAction(id string) func(r *web.Request) *web.Response {
	return func(r *web.Request) *web.Response {
		name := r.PathValue("action")
		at := slices.IndexFunc(p.factorActions[id], func(action *bind.Action) bool { return action.Schema.Name == name })
		if at < 0 {
			return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
		}

		return p.runMenuAction(r, p.factorActions[id][at], "multi-factor-authentication|"+id+"|"+name)
	}
}

// factorStates returns the state of the host's and the plugins' own
// providers for the user on ctx, each with the actions that they may run on
// it.
func (p *Panel[U]) factorStates(ctx context.Context, user *U) ([]schema.MultiFactorAuthenticationProviderState, error) {
	var states []schema.MultiFactorAuthenticationProviderState
	for _, provider := range p.factors.Providers() {
		state := schema.MultiFactorAuthenticationProviderState{ID: provider.ID(), Label: provider.Label(ctx), IsEnabled: provider.IsEnabled(user)}
		for _, action := range p.factorActions[provider.ID()] {
			if action.Visible != nil && !action.Visible(ctx, nil) {
				continue
			}
			if allowed, err := isAllowed(action.Authorize(ctx, nil)); err != nil || !allowed {
				if err != nil {
					return nil, err
				}
				continue
			}
			shown, err := shownAction(ctx, action)
			if err != nil {
				return nil, err
			}
			state.Actions = append(state.Actions, shown)
		}
		states = append(states, state)
	}

	return states, nil
}
