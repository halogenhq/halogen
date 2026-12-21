package pages

import (
	"encoding/json/jsontext"

	"go.laravel.com/inertia"

	"halogenhq.dev/halogen/schema"
)

// AuthConfirmPassword is the props of the confirm page,
// Halogen/Auth/ConfirmPassword.
type AuthConfirmPassword struct {
	CancelURL      string                                `json:"cancelUrl"`
	HasPassword    bool                                  `json:"hasPassword"`
	HasRecovery    bool                                  `json:"hasRecovery"`
	PasskeyOptions jsontext.Value                        `json:"passkeyOptions,omitzero"`
	Provider       schema.Nullable[string]               `json:"provider,omitzero"`
	Providers      []schema.MultiFactorChallengeProvider `json:"providers"`
	ResendURL      schema.Nullable[string]               `json:"resendUrl,omitzero"`
	URL            string                                `json:"url"`
}

// Component returns the page's Inertia component.
func (AuthConfirmPassword) Component() string {
	return string(schema.PageComponentAuthConfirmPassword)
}

// AuthEmailVerificationPrompt is the props of the prompt to verify the
// user's email address, Halogen/Auth/EmailVerificationPrompt.
type AuthEmailVerificationPrompt struct {
	Email string `json:"email"`
}

// Component returns the page's Inertia component.
func (AuthEmailVerificationPrompt) Component() string {
	return string(schema.PageComponentAuthEmailVerificationPrompt)
}

// AuthLogin is the props of the login page, Halogen/Auth/Login.
type AuthLogin struct {
	Form                    schema.Form                  `json:"form"`
	IconNodes               *inertia.Prop                `json:"iconNodes,omitzero"`
	PasskeyLoginURL         schema.Nullable[string]      `json:"passkeyLoginUrl,omitzero"`
	RegistrationURL         schema.Nullable[string]      `json:"registrationUrl,omitzero"`
	RequestPasswordResetURL schema.Nullable[string]      `json:"requestPasswordResetUrl,omitzero"`
	SocialProviders         []schema.SocialLoginProvider `json:"socialProviders,omitzero"`
	URL                     string                       `json:"url"`
}

// Component returns the page's Inertia component.
func (AuthLogin) Component() string { return string(schema.PageComponentAuthLogin) }

// AuthMultiFactorChallenge is the props of the second step of a login,
// Halogen/Auth/MultiFactorChallenge.
type AuthMultiFactorChallenge struct {
	HasRecovery    bool                                  `json:"hasRecovery"`
	IsLoggedIn     bool                                  `json:"isLoggedIn"`
	LoginURL       string                                `json:"loginUrl"`
	PasskeyOptions jsontext.Value                        `json:"passkeyOptions,omitzero"`
	Provider       string                                `json:"provider"`
	Providers      []schema.MultiFactorChallengeProvider `json:"providers"`
	ResendURL      schema.Nullable[string]               `json:"resendUrl,omitzero"`
	URL            string                                `json:"url"`
}

// Component returns the page's Inertia component.
func (AuthMultiFactorChallenge) Component() string {
	return string(schema.PageComponentAuthMultiFactorChallenge)
}

// AuthRegister is the props of the sign-up page, Halogen/Auth/Register.
type AuthRegister struct {
	Form      schema.Form   `json:"form"`
	IconNodes *inertia.Prop `json:"iconNodes,omitzero"`
	LoginURL  string        `json:"loginUrl"`
	URL       string        `json:"url"`
}

// Component returns the page's Inertia component.
func (AuthRegister) Component() string { return string(schema.PageComponentAuthRegister) }

// AuthRequestPasswordReset is the props of the page that asks for the
// login of the account whose password to reset,
// Halogen/Auth/RequestPasswordReset.
type AuthRequestPasswordReset struct {
	Form      schema.Form   `json:"form"`
	IconNodes *inertia.Prop `json:"iconNodes,omitzero"`
	LoginURL  string        `json:"loginUrl"`
	URL       string        `json:"url"`
}

// Component returns the page's Inertia component.
func (AuthRequestPasswordReset) Component() string {
	return string(schema.PageComponentAuthRequestPasswordReset)
}

// AuthResetPassword is the props of the page that sets a new password,
// Halogen/Auth/ResetPassword.
type AuthResetPassword struct {
	Email                   string        `json:"email"`
	Form                    schema.Form   `json:"form"`
	IconNodes               *inertia.Prop `json:"iconNodes,omitzero"`
	IsExpired               bool          `json:"isExpired"`
	RequestPasswordResetURL string        `json:"requestPasswordResetUrl"`
	Token                   string        `json:"token"`
	URL                     string        `json:"url"`
}

// Component returns the page's Inertia component.
func (AuthResetPassword) Component() string { return string(schema.PageComponentAuthResetPassword) }

// AuthSetUpRequiredMultiFactorAuthentication is the props of the page that
// a user whom the panel requires multi-factor authentication of sees until
// they turn a provider on, Halogen/Auth/SetUpRequiredMultiFactorAuthentication.
type AuthSetUpRequiredMultiFactorAuthentication struct {
	ContinueURL               schema.Nullable[string]               `json:"continueUrl,omitzero"`
	IconNodes                 *inertia.Prop                         `json:"iconNodes,omitzero"`
	MultiFactorAuthentication schema.MultiFactorAuthenticationState `json:"multiFactorAuthentication"`
}

// Component returns the page's Inertia component.
func (AuthSetUpRequiredMultiFactorAuthentication) Component() string {
	return string(schema.PageComponentAuthSetUpRequiredMultiFactorAuthentication)
}
