package samples

import (
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	acknowledge "shop/docs/users-and-access/login/customize-auth-pages/acknowledge"
	arrange "shop/docs/users-and-access/login/customize-auth-pages/arrange"
	lowercase "shop/docs/users-and-access/login/customize-auth-pages/lowercase"
	network "shop/docs/users-and-access/login/customize-auth-pages/network"
	notice "shop/docs/users-and-access/login/customize-auth-pages/notice"
	resetcheck "shop/docs/users-and-access/password-reset/check"
	reset "shop/docs/users-and-access/password-reset/pages"
	"shop/models"
	"shop/policies"
)

func adminPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New())
}

type accountComponent struct {
	Name       string             `json:"name"`
	Label      string             `json:"label"`
	Heading    string             `json:"heading"`
	HelperText string             `json:"helperText"`
	Children   []accountComponent `json:"children"`
}

func accountForm(page *webtest.Response) []accountComponent {
	return page.AssertOK().Prop[struct {
		Components []accountComponent `json:"components"`
	}]("form").Components
}

func credentials() map[string]any {
	return map[string]any{"email": "staff@example.com", "password": "password"}
}

func TestTheTeamsLoginPageShowsItsNoticeAboveTheFields(t *testing.T) {
	guest := client(t, notice.Panel()).Client.NewBrowser().WithoutRedirects()

	form := accountForm(guest.Get("/admin/login"))
	if len(form) != 4 || form[0].Heading != "For the shop's team" || form[1].Name != "email" {
		t.Errorf("the login's form is %+v", form)
	}
	guest.PostJSON("/admin/login", credentials()).AssertRedirect("/admin")
}

func TestTheLoginsFieldsStandInASection(t *testing.T) {
	guest := client(t, adminPanel().Login(arrange.TeamLogin())).Client.NewBrowser().WithoutRedirects()

	form := accountForm(guest.Get("/admin/login"))
	if len(form) != 2 || form[0].Heading != "Your account" || len(form[0].Children) != 2 || form[1].Name != "remember" {
		t.Fatalf("the login's form is %+v", form)
	}
	if login := form[0].Children[0]; login.Name != "email" || login.HelperText != "The address your invitation went to." {
		t.Errorf("the login is %+v", login)
	}
	guest.PostJSON("/admin/login", credentials()).AssertRedirect("/admin")
}

func TestALoginFromOutsideTheShopsNetworkIsRefused(t *testing.T) {
	guest := client(t, adminPanel().Login(network.TeamLogin())).Client.NewBrowser().WithoutRedirects()

	guest.WithIP("198.51.100.7").PostJSON("/admin/login", credentials()).AssertInvalid("email")
	guest.WithIP("203.0.113.10").PostJSON("/admin/login", credentials()).AssertRedirect("/admin")
}

func TestALoginTakesTheAddressInAnyCase(t *testing.T) {
	guest := client(t, adminPanel().Login(lowercase.TeamLogin())).Client.NewBrowser().WithoutRedirects()

	guest.PostJSON("/admin/login", map[string]any{"email": "", "password": "password"}).AssertInvalid("email")
	guest.PostJSON("/admin/login", map[string]any{"email": "Staff@Example.com", "password": "password"}).AssertRedirect("/admin")
}

func TestALoginNeedsItsAcknowledgement(t *testing.T) {
	guest := client(t, adminPanel().Login(acknowledge.TeamLogin())).Client.NewBrowser().WithoutRedirects()

	guest.PostJSON("/admin/login", credentials()).AssertInvalid("acknowledges_team_account")
	accepted := credentials()
	accepted["acknowledges_team_account"] = true
	guest.PostJSON("/admin/login", accepted).AssertRedirect("/admin")
}

func TestTheResetPagesShowTheShopsWords(t *testing.T) {
	guest := client(t, reset.Panel()).Client.NewBrowser()

	request := accountForm(guest.Get("/admin/forgot-password"))
	if len(request) != 2 || request[0].Heading != "Use your work address" || request[1].Name != "email" {
		t.Errorf("the request's form is %+v", request)
	}
	password := accountForm(guest.Get("/admin/reset-password/token?email=staff@example.com"))
	if len(password) != 3 || password[1].HelperText != "Choose a strong password." {
		t.Errorf("the reset's form is %+v", password)
	}
}

func TestAResetLinkIsAskedForFromTheOffice(t *testing.T) {
	guest := client(t, adminPanel().PasswordResetPages(resetcheck.ForgotPassword(), reset.NewPassword())).Client.NewBrowser().WithoutRedirects()
	request := map[string]any{"email": "staff@example.com"}

	guest.WithIP("198.51.100.7").PostJSON("/admin/forgot-password", request).AssertInvalid("email")
	guest.WithIP("203.0.113.10").From("/admin/forgot-password").PostJSON("/admin/forgot-password", request).AssertRedirect("/admin/forgot-password")
}
