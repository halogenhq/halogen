package accounts

import (
	"context"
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
//		return auth.ModelUsers[User]{}.FindForLogin(ctx, email)
//	}
//
// The panel calls it on a new user, so it reads nothing of its receiver.
// It returns nil and no error when no user matches, as Laravel for Go's
// FindForLogin does, which the login refuses. The panel then checks the
// user's access and second factor as after a password.
type HasSocialLogin[U any] interface {
	FindForSocialLogin(ctx context.Context, profile *social.Profile) (*U, error)
}

// Provider is a social login's button and the scopes it asks for.
type Provider struct {
	settings accountsession.SocialProvider
}

// NewProvider offers the Laravel for Go social provider name, such as
// social.GitHub, whose client the application's configuration sets.
func NewProvider(name social.Provider) *Provider {
	return &Provider{settings: accountsession.SocialProvider{Name: name}}
}

// Label sets the name on the provider's button: words, or a catalog's
// label, which reads in the request's locale.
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

// BindProvider hands the panel the button's settings.
func (p *Provider) BindProvider() accountsession.SocialProvider {
	settings := p.settings
	settings.Scopes = slices.Clone(settings.Scopes)

	return settings
}
