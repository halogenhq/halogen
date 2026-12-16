package schema

// AuthEmailVerificationPromptProps is the props of the prompt to verify the user's email address,
// `Halogen/Auth/EmailVerificationPrompt`.
type AuthEmailVerificationPromptProps struct {
	SharedProps

	// Email is the address that the verification link goes to.
	Email string `json:"email"`
}

// AuthRegisterProps is the props of the sign-up page, `Halogen/Auth/Register`.
type AuthRegisterProps struct {
	SharedProps

	// Form is the sign-up form: the name, the login, the password and its confirmation, unless the
	// page sets others.
	Form Form `json:"form"`
	// LoginURL is where those who have an account log in, which the page links to: the panel's login
	// page, or the panel's own path, where the application's login page takes a guest.
	LoginURL string `json:"loginUrl"`
	// URL is where the form posts.
	URL string `json:"url"`
}

// AuthRequestPasswordResetProps is the props of the page that asks for the login of the account
// whose password to reset, `Halogen/Auth/RequestPasswordReset`.
type AuthRequestPasswordResetProps struct {
	SharedProps

	// Form is the form, which asks for the email address unless the page sets other fields.
	Form Form `json:"form"`
	// LoginURL is the login page, which the page links back to.
	LoginURL string `json:"loginUrl"`
	// URL is where the form posts.
	URL string `json:"url"`
}

// AuthResetPasswordProps is the props of the page that sets a new password,
// `Halogen/Auth/ResetPassword`.
type AuthResetPasswordProps struct {
	SharedProps

	// Email is the email address that the link was sent to, from the link.
	Email string `json:"email"`
	// Form is the form: the email address, read-only, the new password and its confirmation, unless
	// the page sets other fields.
	Form Form `json:"form"`
	// IsExpired is whether the link no longer works: it was used, replaced or is over an hour old.
	IsExpired bool `json:"isExpired"`
	// RequestPasswordResetURL is the page that asks for a new link, which an expired link's page
	// offers.
	RequestPasswordResetURL string `json:"requestPasswordResetUrl"`
	// Token is the token of the link that opened the page.
	Token string `json:"token"`
	// URL is where the form posts, with the token.
	URL string `json:"url"`
}
