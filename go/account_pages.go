package halogen

import (
	"fmt"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/callsite"
)

// The login and password reset pages as the panel boots them.
type accountPages struct {
	login                *accountflows.Page[accountflows.LoginInput]
	requestPasswordReset *accountflows.Page[accountflows.RequestPasswordResetInput]
	resetPassword        *accountflows.Page[accountflows.ResetPasswordInput]
}

// Login puts page in place of the panel's login page, {panel}/login, whose
// form lays out the login, the password and "Remember me" with the host's
// own components, and whose AuthenticateFunc checks a login before its
// password:
//
//	panel.Login(accounts.NewLogin[struct{}]().Form(staffLogin))
func (p *Panel[U]) Login[D any](page *accounts.Page[D, accounts.LoginFields]) *Panel[U] {
	p.engine.checks.sets("Login")
	p.engine.account.login = page.BindPage[accounts.LoginFields]()

	return p
}

// PasswordResetPages resets passwords as PasswordReset does, with request
// in place of the page that asks for a reset link and reset in place of the
// page that sets a new password.
func (p *Panel[U]) PasswordResetPages[D, E any](request *accounts.Page[D, accounts.RequestPasswordResetFields], reset *accounts.Page[E, accounts.ResetPasswordFields]) *Panel[U] {
	p.engine.checks.sets("PasswordResetPages")
	p.engine.passwordReset = true
	p.engine.account.requestPasswordReset = request.BindPage[accounts.RequestPasswordResetFields]()
	p.engine.account.resetPassword = reset.BindPage[accounts.ResetPasswordFields]()

	return p
}

func (p *panel) accountPageProblems() []error {
	settings := accountflows.PageSettings{
		LoginField: p.loginField,
		Revealable: !p.account.withoutRevealablePasswords,
		Label:      func(key string) i18n.Label { return p.languages.translator.Label(key) },
	}
	var problems []error
	problem := func(page string, err error) {
		if err != nil {
			problems = append(problems, callsite.Within(fmt.Sprintf("halogen: the %s panel's %s page", p.id, page), err))
		}
	}
	var err error
	p.account.pages.login, err = settings.BindLogin(p.account.login)
	problem("login", err)
	p.account.pages.requestPasswordReset, err = settings.BindRequestPasswordReset(p.account.requestPasswordReset)
	problem("request-password-reset", err)
	p.account.pages.resetPassword, err = settings.BindResetPassword(p.account.resetPassword)
	problem("reset-password", err)

	return problems
}
