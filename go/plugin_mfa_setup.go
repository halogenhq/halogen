package halogen

import (
	"context"
	"errors"
	"net/http"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/mail"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	factors "halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/schema"
)

func (p *Panel[U]) profileFactors(r *web.Request, props *schema.PagesShowProps) error {
	if !props.IsProfile || p.mfa == nil {
		return nil
	}
	state, err := p.factorState(r, auth.User[U](r))
	props.MultiFactorAuthentication = schema.NewNullable(state)

	return err
}

// factorState returns what the user's profile and the set-up page show of
// their second factors, the host's and the plugins' own providers among
// them.
func (p *Panel[U]) factorState(ctx context.Context, user *U) (schema.MultiFactorAuthenticationState, error) {
	state := p.mfa.State(user)
	providers, err := p.factorStates(ctx, user)
	state.Providers = providers

	return state, err
}

func (p *Panel[U]) showSetup(r *web.Request) *web.Response {
	user := auth.User[U](r)
	state, err := p.factorState(r, user)
	if err != nil {
		return web.Fail(err)
	}
	props := schema.AuthSetUpRequiredMultiFactorAuthenticationProps{
		MultiFactorAuthentication: state,
		ContinueURL:               schema.Null[string](),
	}
	if p.mfa.IsEnabled(user) {
		target, ok := r.Session().Pull[string](p.intendedKey())
		if !ok {
			target = urls.To(r, p.path)
		}
		props.ContinueURL = schema.NewNullable(target)
	}
	return render(string(schema.PageComponentAuthSetUpRequiredMultiFactorAuthentication), props, nil)
}

func (p *Panel[U]) createAuthenticator(r *web.Request) *web.Response {
	user := auth.User[U](r)
	if p.mfa.State(user).App.IsEnabled {
		return web.Fail(web.Errorf(http.StatusConflict, "Conflict"))
	}
	account := auth.ID(r)
	if recipient, ok := any(user).(mail.Recipient); ok {
		account = recipient.MailAddress().Email
	}
	secret, link, err := p.mfa.AppSecret(p.brandName, account)
	if err != nil {
		return web.Fail(err)
	}
	if err := factors.PrepareApp(r, p.path, secret); err != nil {
		return web.Fail(err)
	}
	return web.JSON(map[string]string{"secret": secret, "url": link}).WithHeader("Cache-Control", "no-store")
}

func (p *Panel[U]) manageAuthenticator(r *web.Request) *web.Response {
	user := auth.User[U](r)
	state := p.mfa.State(user).App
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
		ok, err := p.mfa.VerifyApp(r, user, input.Code, input.Recovery)
		if err != nil {
			return web.Fail(err)
		}
		if !ok {
			return p.invalidFactor(r, input.Recovery != "")
		}
		if disable {
			if err := p.mfa.DisableApp(r, user); err != nil {
				return web.Fail(err)
			}
			key = "auth.multi_factor.app.disabled"
		} else {
			codes, err = p.mfa.RegenerateRecoveryCodes(r, user)
			if err != nil {
				return web.Fail(err)
			}
			key = "auth.multi_factor.recovery_codes.regenerated"
		}
	} else {
		secret := factors.SetupSecret(r, p.path)
		if secret == "" {
			return web.Invalid("code", p.trans(r, "auth.multi_factor.app.expired", nil))
		}
		var ok bool
		codes, ok, err = p.mfa.EnableApp(r, user, secret, input.Code)
		if err != nil {
			return web.Fail(err)
		}
		if !ok {
			return p.invalidFactor(r, false)
		}
		factors.Pass(r, *user)
	}
	if len(codes) > 0 {
		inertia.Flash(r, "recoveryCodes", codes)
	}
	NewNotification(p.trans(r, key, nil)).Status(schema.StatusSuccess).send(r)
	return web.Back()
}

func (p *Panel[U]) sendEmailCode(r *web.Request) *web.Response {
	return p.mailCode(r, auth.User[U](r))
}

func (p *Panel[U]) mailCode(r *web.Request, user *U) *web.Response {
	if err := p.mfa.SendEmailCode(r, p.path, user); err != nil {
		if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
			p.throttledToast(r, tooMany)
		}
		return web.Fail(err)
	}
	factors.MarkPrepared(r, *user)
	NewNotification(p.trans(r, "auth.multi_factor.challenge.code_sent", nil)).Status(schema.StatusSuccess).send(r)
	return web.Back()
}

func (p *Panel[U]) manageEmail(r *web.Request) *web.Response {
	user := auth.User[U](r)
	enable := r.Method != http.MethodDelete
	if p.mfa.State(user).Email.IsEnabled == enable {
		return web.Back()
	}
	input, err := p.attemptFactor(r, user)
	if err != nil {
		return web.Fail(err)
	}
	accepted, err := p.mfa.VerifyEmailCode(r, p.path, user, input.Code)
	if err != nil {
		return web.Fail(err)
	}
	if !accepted {
		return p.invalidFactor(r, false)
	}
	if err := p.mfa.SaveEmailAuthentication(r, user, enable); err != nil {
		return web.Fail(err)
	}
	key := "auth.multi_factor.email.disabled"
	if enable {
		factors.Pass(r, *user)
		key = "auth.multi_factor.email.enabled"
	}
	NewNotification(p.trans(r, key, nil)).Status(schema.StatusSuccess).send(r)
	return web.Back()
}
