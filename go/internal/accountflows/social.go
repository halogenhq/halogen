package accountflows

import (
	"context"
	"errors"
	"fmt"
	"regexp"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/config"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/schema"
)

// HasSocialProviders reports whether the panel offers a social login,
// whose buttons show on its login page.
func (a *Accounts) HasSocialProviders() bool {
	return a.SocialProviders != nil
}

// setByLaravel are the parameters that social.RedirectWith panics on.
var setByLaravel = []string{"client_id", "redirect_uri", "response_type", "scope", "state", "code_challenge", "code_challenge_method"}

var providerName = regexp.MustCompile(`^[a-z0-9]+(-[a-z0-9]+)*$`)

func (a *Accounts) socialProblems() []error {
	var problems []error
	if a.SocialProviders != nil && len(a.SocialProviders) == 0 {
		problems = append(problems, errors.New("halogen: SocialLogin needs at least one provider"))
	}
	seen := map[social.Provider]bool{}
	for _, provider := range a.SocialProviders {
		var bound accountsession.SocialProvider
		if provider != nil {
			bound = provider.BindProvider()
		}
		name := bound.Name
		if !providerName.MatchString(string(name)) {
			problems = append(problems, errors.New("halogen: give each social login provider a kebab-case name"))
			continue
		}
		if seen[name] {
			problems = append(problems, fmt.Errorf("halogen: social login provider %q is listed twice: offer it once", name))
		}
		seen[name] = true
		for _, param := range setByLaravel {
			if bound.Params.Has(param) {
				problems = append(problems, fmt.Errorf("halogen: social login provider %q sends the parameter %q, and Laravel sets it itself: drop it from Params, and ask for scopes with Scopes", name, param))
			}
		}
	}

	return problems
}

// Another provider's client is the application's to check.
func configured(ctx context.Context, name social.Provider) bool {
	clients := config.From(ctx).Social
	switch name {
	case social.GitHub:
		return clients.GitHub != nil
	case social.Google:
		return clients.Google != nil
	case social.Microsoft:
		return clients.Microsoft != nil
	default:
		return true
	}
}

// SocialButtons returns the login page's buttons in declaration order,
// leaving out the built-in providers whose client isn't configured.
func (a *Accounts) SocialButtons(ctx context.Context) []schema.SocialLoginProvider {
	buttons := []schema.SocialLoginProvider{}
	for _, provider := range a.SocialProviders {
		p := provider.BindProvider()
		if !configured(ctx, p.Name) {
			continue
		}
		name, label := string(p.Name), p.Label.Message(ctx)
		switch p.Name {
		case social.GitHub, social.Google, social.Microsoft:
			if label == "" {
				label = a.services.Trans(ctx, "auth.social.providers."+name, nil)
			}
		default:
			if label == "" {
				label = name
			}
		}
		buttons = append(buttons, schema.SocialLoginProvider{Name: name, Label: label, Icon: p.Icon, URL: urls.To(ctx, a.services.url("/auth/"+name+"/redirect"))})
	}

	return buttons
}

func (a *Accounts) socialRedirect(r *web.Request, p accountsession.SocialProvider) *web.Response {
	if !configured(r, p.Name) {
		return web.Abort(404)
	}

	// The panel names its own callback, so that each panel may offer the same provider.
	callback := a.services.url("/auth/" + string(p.Name) + "/callback")

	return social.RedirectWith(r, p.Name, social.Options{RedirectURI: callback, Scopes: p.Scopes, Params: p.Params})
}

func (a *Accounts) socialCallback(r *web.Request, p accountsession.SocialProvider) *web.Response {
	if !configured(r, p.Name) {
		return web.Abort(404)
	}
	refuse := func(key string) *web.Response {
		a.notify(r, a.services.Trans(r, "auth.social."+key, nil), schema.StatusDanger, false)
		return web.Redirect(urls.To(r, a.services.Login))
	}
	profile, err := social.User(r, p.Name)
	if errors.Is(err, social.ErrDenied) {
		return refuse("cancelled")
	}
	if err != nil {
		return web.Fail(err)
	}
	account := string(p.Name) + ":" + profile.ID
	network := r.IPNetwork()
	limits := []bucket{{"halogen.login:" + account + "|" + network, rate.PerMinute(5)}, {"halogen.login.ip:" + network, a.services.LoginLimit}}
	for _, b := range limits {
		if _, err := rate.Check(r, b.key, b.limit); err != nil {
			tooMany, locked := errors.AsType[*rate.TooManyAttemptsError](err)
			if !locked {
				return web.Fail(err)
			}
			a.services.LockedOut(r, account, tooMany.RetryAfter)
			return refuse("throttled")
		}
	}
	dispatchUnlogged(r, auth.AttemptingLogin{Login: account})
	user, err := a.FindForSocialLogin(r, profile)
	if err != nil {
		return web.Fail(err)
	}
	if user != nil {
		allowed, err := a.services.Access.Allows(a.users.With(r, user))
		if err != nil {
			return web.Fail(err)
		}
		if allowed {
			if err := rate.Clear(r, limits[0].key); err != nil {
				return web.Fail(err)
			}
			return a.services.AfterPassword(r, user, false)
		}
	}
	for _, b := range limits {
		if err := rate.Hit(r, b.key, b.limit); err != nil {
			return web.Fail(err)
		}
	}
	a.services.LoginFailed(r, account, user)

	return refuse("failed")
}
