package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/panelsession"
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
func (p *Panel[U]) MultiFactorAuthentication(m *accounts.MultiFactorAuthentication) *Panel[U] {
	p.engine.checks.sets("MultiFactorAuthentication")
	p.engine.mfa = m

	return p
}

// MultiFactorAuthenticationProvider adds provider to the panel's
// MultiFactorAuthentication, after the host's providers, or turns it on
// with provider alone: a plugin's second factor, such as codes by text
// message, beside the host's own. A later MultiFactorAuthentication
// replaces it.
func (p *Panel[U]) MultiFactorAuthenticationProvider(provider accounts.MultiFactorAuthenticationProvider[U]) *Panel[U] {
	if p.engine.mfa == nil {
		p.engine.mfa = accounts.NewMultiFactorAuthentication()
	}
	p.engine.mfa.Provider(provider)

	return p
}

func (p *panel) factorProblems() []error {
	p.factors = nil
	if p.mfa == nil {
		return nil
	}
	settings := p.mfa.BindMultiFactorAuthentication()
	if err := settings.Users.Check(p.users.Type()); err != nil {
		return []error{fmt.Errorf("halogen: the %s panel's multi-factor authentication %w", p.id, err)}
	}
	if err := settings.Required.Problem("multi-factor authentication's RequiredFor"); err != nil {
		return []error{fmt.Errorf("halogen: the %s panel: %w", p.id, err)}
	}
	p.factors = accountflows.NewMultiFactor(p.users, settings)
	p.factors.ReaderLocale = readerLocale
	var problems []error
	if p.profile == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel needs a Profile where users manage multi-factor authentication: add Profile", p.id))
	}
	if err := p.factors.Check(); err != nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, err))
	}
	return append(problems, p.bindFactorActions()...)
}

func (p *panel) bindFactorActions() []error {
	var problems []error
	p.factorActions = map[string][]*bind.Action{}
	for _, provider := range p.factors.Providers() {
		id := provider.ID()
		if !names.IsKebab(id) || slices.Contains([]string{"app", "email", "passkey"}, id) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's multi-factor authentication provider ID %q isn't one of its own in kebab case, such as sms: app, email and passkey are the built-in providers'", p.id, id))
			continue
		}
		if problem := provider.Problem(); problem != "" {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's multi-factor authentication provider %s has %s", p.id, id, problem))
		}
		names := map[string]bool{}
		for _, item := range provider.Actions() {
			action, err := item.BindPanelAction(bind.ActionTarget{User: p.users.Type()})
			if err != nil {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's multi-factor authentication provider %s: %w", p.id, id, err))
				continue
			}
			if names[action.Schema.Name] {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's multi-factor authentication provider %s has the action %s twice: add it once", p.id, id, action.Schema.Name))
				continue
			}
			names[action.Schema.Name] = true
			action.Schema.RequiresPasswordConfirmation = new(true)
			p.factorActions[id] = append(p.factorActions[id], action)
		}
	}

	return problems
}

// factorRoutes returns the routes of a user who passed the challenge, and
// within them those of one who also has the factor that the panel requires.
func (p *panel) factorRoutes(route, member *routing.Router) (challenged, equipped *routing.Router) {
	if p.factors == nil {
		return member, member
	}
	route.Get(challengePath, p.challenge).Name("multi-factor-authentication.challenge")
	route.Post(challengePath, p.challenge)
	route.Post(challengePath+"/codes", p.challenge)
	challenged = member.Middleware(web.MiddlewareFunc(p.requireChallenge))
	challenged.Get(setupPath, p.showSetup).Name("multi-factor-authentication.set-up")
	p.factorManagement(challenged)
	if p.tenancy != nil {
		// The profile posts under its page's path, which is the tenant's.
		p.tenantGroup(challenged, p.factorManagement)
	}
	return challenged, challenged.Middleware(web.MiddlewareFunc(p.requireSetup))
}

// factorManagement puts every change of a user's second factors behind a
// recent confirmation. A provider's own actions require it themselves, once
// Authorize lets the user run them.
func (p *panel) factorManagement(challenged *routing.Router) {
	changes := challenged.Middleware(web.MiddlewareFunc(p.accounts.AllowRequiredSetUp))
	confirmed := changes.Middleware(web.MiddlewareFunc(p.accounts.RequireConfirmation))
	if p.factors.HasApp() {
		confirmed.Get(factorPath+"/app/create", p.createAuthenticator)
		confirmed.Post(factorPath+"/app", p.storeAuthenticator)
		confirmed.Delete(factorPath+"/app", p.destroyAuthenticator)
		confirmed.Post(factorPath+"/app/recovery-codes", p.storeRecoveryCodes)
	}
	if p.factors.HasEmail() {
		confirmed.Post(factorPath+"/email/codes", p.sendEmailCode)
		confirmed.Post(factorPath+"/email", p.storeEmail)
		confirmed.Delete(factorPath+"/email", p.destroyEmail)
	}
	if p.factors.HasPasskeys() {
		confirmed.Get(factorPath+"/passkeys/create", p.createPasskey)
		confirmed.Post(factorPath+"/passkeys", p.storePasskey)
		confirmed.Delete(factorPath+"/passkeys/{passkey}", p.destroyPasskey)
	}
	// One route per provider: a {provider} segment would meet the tenant's.
	for _, provider := range p.factors.Providers() {
		path := factorPath + "/" + provider.ID() + "/actions/{action}"
		precognitive(changes).Post(path, p.runFactorAction(provider.ID()))
		reading(challenged).Post(path+"/form-state", modalState(p.runFactorAction(provider.ID())))
		reading(challenged).Get(path+"/fields/{field}/options", modalOptions(p.runFactorAction(provider.ID())))
	}
}

func (p *panel) afterPassword(r *web.Request, user auth.Authenticatable, remember bool) *web.Response {
	if p.factors != nil {
		accountflows.ForgetPassed(r, user)
		if p.factors.IsEnabled(user) {
			if err := accountflows.Begin(r, p.path, user, remember); err != nil {
				return web.Fail(err)
			}
			return web.Redirect(urls.To(r, p.basePath()+challengePath))
		}
	}
	if elsewhere := p.accounts.LogIn(r, user, remember); elsewhere != nil {
		return elsewhere
	}
	return p.loggedIn(r, user)
}

// A passkey and the panel's own challenge ask for all that a user has to prove.
func (p *panel) finishLogin(r *web.Request, user auth.Authenticatable, remember bool) *web.Response {
	if err := p.users.Login(r, user, remember); err != nil {
		return web.Fail(err)
	}
	return p.loggedIn(r, user)
}

func (p *panel) loggedIn(r *web.Request, user auth.Authenticatable) *web.Response {
	accounts.RecordLogin(r, user)
	accountsession.PutTold(r.Session(), user, user.AuthIdentifier())
	if p.factors != nil && p.factors.IsEnabled(user) {
		accountflows.Pass(r, user)
	}
	dispatch(r, LoggedIn{Panel: p.path, Actor: user.AuthIdentifier(), IP: r.IP()})
	return p.redirectIntended(r)
}

func (p *panel) factorGate(r *web.Request, user auth.Authenticatable) (string, error) {
	if p.factors == nil || user == nil {
		return "", nil
	}
	if p.factors.IsEnabled(user) {
		if !accountflows.HasPassed(r, p.path, user) {
			return challengePath, nil
		}
		return "", nil
	}
	if required, err := p.factors.IsRequired(r, user); err != nil || !required {
		return "", err
	}
	return setupPath, nil
}

func (p *panel) requireChallenge(r *web.Request, next web.Next) *web.Response {
	gate, err := p.factorGate(r, p.users.Current(r))
	if err != nil {
		return web.Fail(err)
	}
	if gate == challengePath {
		return p.requireFactor(r, challengePath, "auth.multi_factor.challenge.required")
	}
	return next(r)
}

func (p *panel) requireSetup(r *web.Request, next web.Next) *web.Response {
	gate, err := p.factorGate(r, p.users.Current(r))
	if err != nil {
		return web.Fail(err)
	}
	if gate == setupPath {
		return p.requireFactor(r, setupPath, "auth.multi_factor.set_up.required")
	}
	return next(r)
}

func (p *panel) requireFactor(r *web.Request, path, key string) *web.Response {
	if r.ExpectsJSON() {
		return web.Fail(web.Errorf(http.StatusForbidden, "%s", p.trans(r, key, nil)))
	}
	return panelsession.Detour(r, p.intendedKey(), web.Redirect(urls.To(r, p.basePath()+path)))
}

type factorAnswer struct {
	Provider string                        `json:"provider"`
	Code     string                        `json:"code"`
	Recovery validation.Sometimes[*string] `json:"recovery_code"`
}

func (p *panel) attemptFactor(r *web.Request, user auth.Authenticatable) (factorAnswer, error) {
	var input factorAnswer
	if err := r.ValidateInto(&input); err != nil {
		return input, err
	}
	input.Code = strings.TrimSpace(input.Code)

	return input, p.countFactorAttempt(r, user)
}

func (p *panel) countFactorAttempt(r *web.Request, user auth.Authenticatable) error {
	_, err := rate.Attempt(r, "halogen.mfa:"+p.path+":"+user.AuthIdentifier(), rate.PerMinute(5))
	if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		p.throttledToast(r, tooMany)
	}

	return err
}

func (p *panel) invalidFactor(r *web.Request, recovery bool) *web.Response {
	if recovery {
		return web.Invalid("recovery_code", p.trans(r, "auth.multi_factor.challenge.invalid_recovery_code", nil))
	}
	return web.Invalid("code", p.trans(r, "auth.multi_factor.challenge.invalid", nil))
}

func (p *panel) challenge(r *web.Request) *web.Response {
	user := p.users.Current(r)
	logged := user != nil
	var remember bool
	if logged {
		if err := p.authorizeAccess(r); err != nil {
			return web.Fail(err)
		}
		gate, err := p.factorGate(r, user)
		if err != nil {
			return web.Fail(err)
		}
		if gate != challengePath {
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
		if err := p.access.Check(p.users.With(r, user)); err != nil {
			return web.Fail(err)
		}
	}
	enabled := p.factors.Enabled(user)
	if r.Method == http.MethodGet {
		return p.showChallenge(r, user, logged)
	}
	if strings.HasSuffix(r.URL.Path, "/codes") {
		var input factorAnswer
		if err := r.ValidateInto(&input); err != nil {
			return web.Fail(err)
		}
		if !slices.Contains(enabled, input.Provider) {
			return web.Fail(web.Errorf(404, "Not Found"))
		}
		return p.sendCode(r, user, input.Provider)
	}
	input, err := p.attemptFactor(r, user)
	if err != nil {
		return web.Fail(err)
	}
	var accepted bool
	sent, isRecovery := input.Recovery.Get()
	recovery := optional.Value(sent)
	if recovery != "" {
		accepted, err = p.factors.SpendRecoveryCode(r, user, recovery)
	} else {
		accepted, err = p.factors.Verify(r, p.path, user, input.Provider, input.Code)
	}
	if err != nil {
		return web.Fail(err)
	}
	if !accepted {
		factor := ""
		switch {
		case recovery != "":
			factor = "recovery_code"
		case slices.Contains(enabled, input.Provider):
			factor = input.Provider
		}
		dispatch(r, SecondFactorFailed{Panel: p.path, Actor: user.AuthIdentifier(), Factor: factor, IP: r.IP(), Repeated: accountflows.NoteFailed(r, user)})
		// The framework reads an empty recovery code as null: a wrong one, whose error shows where the user types it.
		return p.invalidFactor(r, isRecovery)
	}
	if !logged {
		return p.finishLogin(r, user, remember)
	}
	accountflows.Pass(r, user)
	return p.redirectIntended(r)
}

func (p *panel) showChallenge(r *web.Request, user auth.Authenticatable, logged bool) *web.Response {
	asked, err := p.factors.Ask(r, p.path, user, p.trans)
	if err != nil {
		return web.Fail(err)
	}
	props := pages.AuthMultiFactorChallenge{
		Provider: asked.Provider, Providers: asked.Providers, PasskeyOptions: asked.PasskeyOptions, IsLoggedIn: logged,
		HasRecovery: p.factors.HasRecovery(user),
		URL:         urls.To(r, p.basePath()+challengePath), LoginURL: p.loginURL(r), ResendURL: schema.Null[string](),
	}
	if asked.CodeSent {
		props.ResendURL = schema.NewNullable(props.URL + "/codes")
	}

	return pages.RenderInBrowser(r, props)
}

func (p *panel) runFactorAction(id string) func(r *web.Request) *web.Response {
	return func(r *web.Request) *web.Response {
		name := r.PathValue("action")
		at := slices.IndexFunc(p.factorActions[id], func(action *bind.Action) bool { return action.Schema.Name == name })
		if at < 0 {
			return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
		}

		return p.runMenuAction(r, p.factorActions[id][at], "multi-factor-authentication|"+id+"|"+name)
	}
}

func (p *panel) factorStates(ctx context.Context, user auth.Authenticatable) ([]schema.MultiFactorAuthenticationProviderState, error) {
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
