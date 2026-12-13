package auth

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

	"halogenhq.dev/halogen/schema"
)

// Provider describes a social login button and its additional scopes.
type Provider struct {
	name   social.Provider
	label  string
	icon   schema.Icon
	scopes []string
}

// NewProvider offers a Laravel social provider by name.
func NewProvider(name social.Provider) *Provider { return &Provider{name: name} }

// Label sets the name on the provider's button.
func (p *Provider) Label(label string) *Provider { p.label = label; return p }

// Icon sets the icon on the provider's button.
func (p *Provider) Icon(icon schema.Icon) *Provider { p.icon = icon; return p }

// Scopes requests additional permissions beyond the provider's defaults.
func (p *Provider) Scopes(scopes ...string) *Provider {
	p.scopes = append(p.scopes, scopes...)
	return p
}

// SocialLogin looks up the local account for a provider profile before checking panel access and MFA.
func (a *Accounts[U, P]) SocialLogin(link func(context.Context, *social.Profile) (*U, error), providers ...*Provider) P {
	a.set("SocialLogin")
	a.link = link
	a.providers = append([]*Provider{}, providers...)
	return a.panel
}

// HasSocialLogin reports whether the panel offers a social login, whose
// buttons show on its login page.
func (a *Accounts[U, P]) HasSocialLogin() bool {
	return a.providers != nil
}

var providerName = regexp.MustCompile(`^[a-z0-9]+(-[a-z0-9]+)*$`)

func (a *Accounts[U, P]) socialProblems() []error {
	var problems []error
	if a.providers != nil && len(a.providers) == 0 {
		problems = append(problems, errors.New("halogen: SocialLogin needs at least one provider"))
	}
	seen := map[social.Provider]bool{}
	if len(a.providers) > 0 && a.link == nil {
		problems = append(problems, errors.New("halogen: SocialLogin needs an account lookup"))
	}
	for _, provider := range a.providers {
		if provider == nil || !providerName.MatchString(string(provider.name)) {
			problems = append(problems, errors.New("halogen: give each social login provider a kebab-case name"))
			continue
		}
		if seen[provider.name] {
			problems = append(problems, fmt.Errorf("halogen: social login provider %q is listed twice: offer it once", provider.name))
		}
		seen[provider.name] = true
	}
	return problems
}

func (p *Provider) configured(ctx context.Context) bool {
	clients := config.From(ctx).Social
	switch p.name {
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

// SocialProviders returns login buttons in declaration order, omitting unconfigured built-in clients.
func (a *Accounts[U, P]) SocialProviders(ctx context.Context) []schema.SocialLoginProvider {
	buttons := []schema.SocialLoginProvider{}
	for _, p := range a.providers {
		if !p.configured(ctx) {
			continue
		}
		name, label := string(p.name), p.label
		switch p.name {
		case social.GitHub, social.Google, social.Microsoft:
			if label == "" {
				label = a.Trans(ctx, "auth.social.providers."+name, nil)
			}
		default:
			if label == "" {
				label = name
			}
		}
		buttons = append(buttons, schema.SocialLoginProvider{Name: name, Label: label, Icon: p.icon, URL: urls.To(ctx, a.Path+"/auth/"+name+"/redirect")})
	}
	return buttons
}

func (a *Accounts[U, P]) socialRedirect(r *web.Request, p *Provider) *web.Response {
	if !p.configured(r) {
		return web.Abort(404)
	}
	return social.RedirectWith(r, p.name, social.Options{Scopes: p.scopes})
}

func (a *Accounts[U, P]) socialCallback(r *web.Request, p *Provider) *web.Response {
	if !p.configured(r) {
		return web.Abort(404)
	}
	refuse := func(key string) *web.Response {
		a.notify(r, a.Trans(r, "auth.social."+key, nil), schema.StatusDanger, false)
		return web.Redirect(urls.To(r, a.Login))
	}
	profile, err := social.User(r, p.name)
	if errors.Is(err, social.ErrDenied) {
		return refuse("cancelled")
	}
	if err != nil {
		return web.Fail(err)
	}
	account := string(p.name) + ":" + profile.ID
	limits := []bucket{{"halogen.login:" + account + "|" + r.IP(), rate.PerMinute(5)}, {"halogen.login.ip:" + r.IP(), a.LoginLimit}}
	for _, b := range limits {
		if _, err := rate.Check(r, b.key, b.limit); err != nil {
			if _, locked := errors.AsType[*rate.TooManyAttemptsError](err); !locked {
				return web.Fail(err)
			}
			a.Lockout(r, account)
			return refuse("throttled")
		}
	}
	user, err := a.link(r, profile)
	if err != nil {
		return web.Fail(err)
	}
	if user != nil {
		allowed, err := auth.Can(auth.WithUser(r, user), a.Access)
		if err != nil {
			return web.Fail(err)
		}
		if allowed {
			if err := rate.Clear(r, limits[0].key); err != nil {
				return web.Fail(err)
			}
			return a.AfterPassword(r, user, false)
		}
	}
	for _, b := range limits {
		if err := rate.Hit(r, b.key, b.limit); err != nil {
			return web.Fail(err)
		}
	}
	a.LoginFailed(r, account)
	return refuse("failed")
}
