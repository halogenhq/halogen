package accountflows

import (
	"context"
	"errors"
	"fmt"
	"regexp"
	"strings"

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

var providerName = regexp.MustCompile(`^[a-z0-9]+(-[a-z0-9]+)*$`)

func (a *Accounts) socialProblems() []error {
	var problems []error
	if a.SocialProviders != nil && len(a.SocialProviders) == 0 {
		problems = append(problems, errors.New("halogen: SocialLogin needs at least one provider: give it one, such as Google"))
	}
	seen := map[social.Provider]bool{}
	for _, provider := range a.SocialProviders {
		var name social.Provider
		if provider != nil {
			name = provider.BindProvider().Name
		}
		if !providerName.MatchString(string(name)) {
			problems = append(problems, errors.New("halogen: give each social login provider a kebab-case name"))
			continue
		}
		if seen[name] {
			problems = append(problems, fmt.Errorf("halogen: social login provider %q is listed twice: offer it once", name))
		}
		seen[name] = true
	}

	return problems
}

// Another provider's client is the application's to check.
func configured(ctx context.Context, name social.Provider) bool {
	client, builtin := builtinClient(ctx, name)

	return !builtin || client != nil
}

func builtinClient(ctx context.Context, name social.Provider) (client *config.OAuthClient, builtin bool) {
	clients := config.From(ctx).Social
	switch name {
	case social.GitHub:
		return clients.GitHub, true
	case social.Google:
		return clients.Google, true
	case social.Microsoft:
		return clients.Microsoft, true
	default:
		return nil, false
	}
}

// ReadSocialClients reads the keys of the providers that the application registers by their names, as Laravel does those
// of its own.
func (a *Accounts) ReadSocialClients(env *config.Env) {
	a.socialClients = map[social.Provider]*config.OAuthClient{}
	for _, provider := range a.SocialProviders {
		name := provider.BindProvider().Name
		prefix := strings.ToUpper(strings.ReplaceAll(string(name), "-", "_"))
		id, hasID := env.Lookup(prefix + "_CLIENT_ID")
		secret, hasSecret := env.Lookup(prefix + "_CLIENT_SECRET")
		if hasID && hasSecret {
			a.socialClients[name] = &config.OAuthClient{ClientID: id, ClientSecret: secret}
		}
	}
}

// The panel names its own callback, so that each panel may offer the same provider. A provider that the application
// registered with keys of another name keeps its client, whose RedirectURI names one.
func (a *Accounts) socialClient(ctx context.Context, name social.Provider) *config.OAuthClient {
	configured, builtin := builtinClient(ctx, name)
	if !builtin {
		configured = a.socialClients[name]
	}
	if configured == nil {
		return nil
	}
	client := *configured
	client.RedirectURI = a.services.url("/auth/" + string(name) + "/callback")

	return &client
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

	return social.RedirectWith(r, p.Name, social.Options{Client: a.socialClient(r, p.Name), Scopes: p.Scopes})
}

func (a *Accounts) socialCallback(r *web.Request, p accountsession.SocialProvider) *web.Response {
	if !configured(r, p.Name) {
		return web.Abort(404)
	}
	refuse := func(key string) *web.Response {
		a.notify(r, a.services.Trans(r, "auth.social."+key, nil), schema.StatusDanger, false)
		return web.Redirect(urls.To(r, a.services.Login))
	}
	profile, err := social.UserWith(r, p.Name, social.Options{Client: a.socialClient(r, p.Name)})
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
