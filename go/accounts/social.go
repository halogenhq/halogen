package accounts

import (
	"context"
	"maps"
	"net/url"
	"slices"

	"go.laravel.com/auth/social"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/schema"
)

// HasSocialLogin is a user whom a social login finds by the profile that
// the provider returns, which halogen.Panel.SocialLogin requires of the
// panel's users:
//
//	func (User) FindForSocialLogin(ctx context.Context, profile *social.Profile) (*User, error) {
//		email := profile.VerifiedEmail()
//		if email == "" {
//			return nil, nil
//		}
//		return auth.ModelUsers[User]{}.FindByEmail(ctx, email)
//	}
//
// The panel calls it on a new user, so it reads nothing of its receiver.
// It returns nil and no error when no user matches, as Laravel Go's
// FindByEmail does, which the login refuses. The panel then checks the
// user's access and second factor as after a password.
type HasSocialLogin[U any] interface {
	FindForSocialLogin(ctx context.Context, profile *social.Profile) (*U, error)
}

// Provider is a social login's button, and what it asks the provider for.
type Provider struct {
	providerBinding

	settings accountsession.SocialProvider
}

// Its own name keeps the binding's type out of the documentation.
type providerBinding = accountsession.SocialProviderBinding

// NewProvider offers the Laravel Go social provider name, such as
// social.GitHub, whose client the application's configuration sets.
//
// One that the application registers with app.SocialProvider, such as
// "okta", keeps the client that it was registered with. The panel names its
// own callback, {panel}/auth/okta/callback.
func NewProvider(name social.Provider) *Provider {
	p := &Provider{settings: accountsession.SocialProvider{Name: name}}
	p.providerBinding = p.bindProvider

	return p
}

// Label sets the name on the provider's button.
func (p *Provider) Label[T i18n.Words](label T) *Provider {
	p.settings.Label = i18n.LabelOf(label)

	return p
}

// Icon sets the icon on the provider's button.
func (p *Provider) Icon(icon schema.Icon) *Provider {
	p.settings.Icon = icon

	return p
}

// Scopes requests permissions beyond the provider's defaults.
func (p *Provider) Scopes(scopes ...string) *Provider {
	p.settings.Scopes = append(p.settings.Scopes, scopes...)

	return p
}

// Params sends these parameters with the user to the provider, such as a
// prompt of select_account, which shows the account chooser of GitHub,
// Google and Microsoft:
//
//	accounts.NewProvider(social.Google).Params(url.Values{"prompt": {"select_account"}})
//
// The panel refuses to boot with one that Laravel sets itself, such as
// state or scope, which Scopes adds to.
func (p *Provider) Params(params url.Values) *Provider {
	if p.settings.Params == nil {
		p.settings.Params = url.Values{}
	}
	maps.Copy(p.settings.Params, params)

	return p
}

func (p *Provider) bindProvider() accountsession.SocialProvider {
	settings := p.settings
	settings.Scopes = slices.Clone(settings.Scopes)
	settings.Params = maps.Clone(settings.Params)

	return settings
}
