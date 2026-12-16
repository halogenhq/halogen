package halogen

import (
	"context"
	"errors"
	"net/http"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

func (p *panel) profileFactors(r *web.Request, props *pages.PagesShow) error {
	if !props.IsProfile || p.factors == nil {
		return nil
	}
	state, err := p.factorState(r, p.users.Current(r))
	props.MultiFactorAuthentication = schema.NewNullable(state)

	return err
}

func (p *panel) factorState(ctx context.Context, user auth.Authenticatable) (schema.MultiFactorAuthenticationState, error) {
	state := p.factors.State(user)
	providers, err := p.factorStates(ctx, user)
	state.Providers = providers

	return state, err
}

func (p *panel) showSetup(r *web.Request) *web.Response {
	user := p.users.Current(r)
	state, err := p.factorState(r, user)
	if err != nil {
		return web.Fail(err)
	}
	props := pages.AuthSetUpRequiredMultiFactorAuthentication{
		MultiFactorAuthentication: state,
		IconNodes:                 icons.Prop(state),
		ContinueURL:               schema.Null[string](),
	}
	if p.factors.IsEnabled(user) {
		target, ok := r.Session().Pull[string](p.intendedKey())
		if !ok {
			target = urls.To(r, p.path)
		}
		props.ContinueURL = schema.NewNullable(target)
	}
	return pages.RenderInBrowser(r, props)
}

func (p *panel) createAuthenticator(r *web.Request) *web.Response {
	user := p.users.Current(r)
	if p.factors.State(user).App.IsEnabled {
		return web.Fail(web.Errorf(http.StatusConflict, "Conflict"))
	}
	secret, link, err := p.factors.AppSecret(p.brandName, accountflows.AccountName(user))
	if err != nil {
		return web.Fail(err)
	}
	if err := accountflows.PrepareApp(r, p.path, secret); err != nil {
		return web.Fail(err)
	}
	return web.JSON(map[string]string{"secret": secret, "url": link}).WithHeader("Cache-Control", "no-store")
}

func (p *panel) manageAuthenticator(r *web.Request) *web.Response {
	user := p.users.Current(r)
	state := p.factors.State(user).App
	replace := strings.HasSuffix(r.URL.Path, "/recovery-codes")
	disable := r.Method == http.MethodDelete
	switch {
	case replace && (!state.CanRegenerateRecoveryCodes || !state.IsEnabled):
		return web.Fail(web.Errorf(http.StatusForbidden, "Forbidden"))
	case disable && !state.IsEnabled:
		return web.Back()
	case !replace && !disable && state.IsEnabled:
		return web.Fail(web.Errorf(http.StatusConflict, "Conflict"))
	}
	input, err := p.attemptFactor(r, user)
	if err != nil {
		return web.Fail(err)
	}
	var codes []string
	key := "auth.multi_factor.app.enabled"
	if state.IsEnabled {
		if input.Code != "" {
			input.Recovery = ""
		}
		ok, err := p.factors.VerifyApp(r, user, input.Code, input.Recovery)
		if err != nil {
			return web.Fail(err)
		}
		if !ok {
			return p.invalidFactor(r, input.Recovery != "")
		}
		if disable {
			if err := p.factors.DisableApp(r, user); err != nil {
				return web.Fail(err)
			}
			key = "auth.multi_factor.app.disabled"
		} else {
			codes, err = p.factors.RegenerateRecoveryCodes(r, user)
			if err != nil {
				return web.Fail(err)
			}
			key = "auth.multi_factor.recovery_codes.regenerated"
		}
	} else {
		secret := accountflows.SetupSecret(r, p.path)
		if secret == "" {
			return web.Invalid("code", p.trans(r, "auth.multi_factor.app.expired", nil))
		}
		var ok bool
		codes, ok, err = p.factors.EnableApp(r, user, secret, input.Code)
		if err != nil {
			return web.Fail(err)
		}
		if !ok {
			return p.invalidFactor(r, false)
		}
		accountflows.Pass(r, user)
	}
	if len(codes) > 0 {
		inertia.Flash(r, "recoveryCodes", codes)
	}
	NewNotification(p.trans(r, key, nil)).Status(schema.StatusSuccess).send(r)
	return web.Back()
}

func (p *panel) sendEmailCode(r *web.Request) *web.Response {
	return p.sendCode(r, p.users.Current(r), "email")
}

func (p *panel) sendCode(r *web.Request, user auth.Authenticatable, provider string) *web.Response {
	sent, err := p.factors.SendCode(r, p.path, user, provider)
	if err != nil {
		if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
			p.throttledToast(r, tooMany)
		}
		return web.Fail(err)
	}
	if !sent {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	NewNotification(p.trans(r, "auth.multi_factor.challenge.code_sent", nil)).Status(schema.StatusSuccess).send(r)
	return web.Back()
}

func (p *panel) manageEmail(r *web.Request) *web.Response {
	user := p.users.Current(r)
	enable := r.Method != http.MethodDelete
	if p.factors.State(user).Email.IsEnabled == enable {
		return web.Back()
	}
	input, err := p.attemptFactor(r, user)
	if err != nil {
		return web.Fail(err)
	}
	accepted, err := p.factors.VerifyEmailCode(r, accountflows.ChallengeOf(r, p.path, user), input.Code)
	if err != nil {
		return web.Fail(err)
	}
	if !accepted {
		return p.invalidFactor(r, false)
	}
	if err := p.factors.SaveEmailAuthentication(r, user, enable); err != nil {
		return web.Fail(err)
	}
	key := "auth.multi_factor.email.disabled"
	if enable {
		accountflows.Pass(r, user)
		key = "auth.multi_factor.email.enabled"
	}
	NewNotification(p.trans(r, key, nil)).Status(schema.StatusSuccess).send(r)
	return web.Back()
}

func (p *panel) createPasskey(r *web.Request) *web.Response {
	options, err := p.factors.StartPasskey(r, accountflows.ChallengeOf(r, p.path, p.users.Current(r)))
	if err != nil {
		return web.Fail(err)
	}
	return web.JSON(options).WithHeader("Cache-Control", "no-store")
}

func (p *panel) storePasskey(r *web.Request) *web.Response {
	var input struct {
		Name       string `json:"name"`
		Credential string `json:"credential"`
	}
	if err := r.ValidateInto(&input,
		rule.Field(&input.Name, rule.Required, rule.Max(255)).Label(p.trans(r, "auth.multi_factor.passkey.name", nil)),
		rule.Field(&input.Credential, rule.Required),
	); err != nil {
		return web.Fail(err)
	}
	user := p.users.Current(r)
	if err := p.countFactorAttempt(r, user); err != nil {
		return web.Fail(err)
	}
	saved, err := p.factors.FinishPasskey(r, accountflows.ChallengeOf(r, p.path, user), strings.TrimSpace(input.Name), input.Credential)
	if err != nil {
		return web.Fail(err)
	}
	if !saved {
		return web.Invalid("credential", p.trans(r, "auth.multi_factor.passkey.invalid", nil))
	}
	accountflows.Pass(r, user)
	NewNotification(p.trans(r, "auth.multi_factor.passkey.registered", nil)).Status(schema.StatusSuccess).send(r)
	return web.Back()
}

func (p *panel) destroyPasskey(r *web.Request) *web.Response {
	user := p.users.Current(r)
	if err := p.countFactorAttempt(r, user); err != nil {
		return web.Fail(err)
	}
	removed, err := p.factors.RemovePasskey(r, user, r.PathValue("passkey"))
	if err != nil {
		return web.Fail(err)
	}
	if !removed {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	NewNotification(p.trans(r, "auth.multi_factor.passkey.removed", nil)).Status(schema.StatusSuccess).send(r)
	return web.Back()
}
