package scenes

import (
	"path/filepath"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	aiaccess "shop/docs/integrations/access/admin"
	useraccess "shop/docs/users-and-access/index/admin"
	panelaccess "shop/docs/users-and-access/index/panel-access/admin"
	acknowledgedlogin "shop/docs/users-and-access/login/customize-auth-pages/acknowledge"
	arrangedlogin "shop/docs/users-and-access/login/customize-auth-pages/arrange"
	networklogin "shop/docs/users-and-access/login/customize-auth-pages/network"
	noticelogin "shop/docs/users-and-access/login/customize-auth-pages/notice"
	usernamelogin "shop/docs/users-and-access/login/field"
	revealablelogin "shop/docs/users-and-access/login/revealable"
	passwordreset "shop/docs/users-and-access/password-reset/admin"
	resetpages "shop/docs/users-and-access/password-reset/pages"
	emailchange "shop/docs/users-and-access/profile/email-change/admin"
	profilepage "shop/docs/users-and-access/profile/page"
	confirmed "shop/docs/users-and-access/profile/password-confirmation/admin"
	signup "shop/docs/users-and-access/registration/admin"
	signuprules "shop/docs/users-and-access/registration/rules"
	tenantpages "shop/docs/users-and-access/tenant-pages/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

type accountScene struct {
	panel func() *halogen.Panel[models.User]
	// The profile is the signed-in user's, and the other pages are a guest's.
	url, prop string
}

// accountScenes are the forms of the panel's account pages, which each
// sample's panel serves.
var accountScenes = map[string]accountScene{
	"integrations/access/4":                               {aiaccess.ProfilePanel, "/admin/profile", "page.form"},
	"users-and-access/index/1":                            {useraccess.Panel, "/admin/login", "form"},
	"users-and-access/index/panel-access-2":               {panelaccess.Panel, "/admin/login", "form"},
	"users-and-access/login/login-field":                  {usernamelogin.Panel, "/admin/login", "form"},
	"users-and-access/login/without-revealable-passwords": {revealablelogin.Panel, "/admin/login", "form"},
	"users-and-access/login/customize-auth-pages-1":       {noticelogin.Panel, "/admin/login", "form"},
	"users-and-access/login/customize-auth-pages-3":       {loginPanel(arrangedlogin.TeamLogin), "/admin/login", "form"},
	"users-and-access/login/customize-auth-pages-4":       {loginPanel(networklogin.TeamLogin), "/admin/login", "form"},
	"users-and-access/login/customize-auth-pages-5":       {loginPanel(acknowledgedlogin.TeamLogin), "/admin/login", "form"},
	"users-and-access/registration/2":                     {registrationPanel(signup.RegisterPage), "/admin/register", "form"},
	"users-and-access/registration/4":                     {registrationPanel(signuprules.RegisterPage), "/admin/register", "form"},
	"users-and-access/password-reset/password-reset":      {passwordreset.Panel, "/admin/forgot-password", "form"},
	"users-and-access/password-reset/request-page":        {resetpages.Panel, "/admin/forgot-password", "form"},
	"users-and-access/password-reset/reset-page":          {resetpages.Panel, "/admin/reset-password/token?email=admin@example.com", "form"},
	"users-and-access/profile/profile-page":               {profilepage.Panel, "/admin/profile", "page.form"},
	"users-and-access/profile/2":                          {emailchange.Panel, "/admin/profile", "page.form"},
	"users-and-access/tenant-pages/3":                     {tenantpages.Panel, "/shops/new", "page.form"},
}

// accountActionScenes are the samples of a record action.
var accountActionScenes = map[string]func() resource{
	"users-and-access/profile/password-confirmation-1": orderActions(action.NewRecordAction(confirmed.CancelOrder{})),
}

func loginPanel[D any](page func() *accounts.Page[D, accounts.LoginFields]) func() *halogen.Panel[models.User] {
	return func() *halogen.Panel[models.User] {
		return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Login(page())
	}
}

func registrationPanel(page func() *accounts.Registration[models.User]) func() *halogen.Panel[models.User] {
	return func() *halogen.Panel[models.User] {
		return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Registration(page())
	}
}

func TestEachPreviewedAccountPageDrawsItsPreview(t *testing.T) {
	for id, sample := range accountScenes {
		t.Run(id, func(t *testing.T) {
			var scene struct {
				Form any `json:"form"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
				options.Packages = []laravel.Package{sample.panel()}
			}))
			visitor := client.Client.NewBrowser()
			if sample.prop == "page.form" {
				user := client.Create(factories.User)
				visitor = client.ActingAs(&user).Client
			}
			compare(t, "form", visitor.Get(sample.url).AssertOK().Prop[any](sample.prop), scene.Form)
		})
	}
}

func TestEachPreviewedAccountActionDrawsItsPreview(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	for id, build := range accountActionScenes {
		t.Run(id, func(t *testing.T) {
			var scene struct {
				Actions any `json:"actions"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			declared := halogentest.ResourceSchema(t, auth.WithUser(client.Context(), &admin), build())
			compare(t, "recordActions", declared.Table.RecordActions, scene.Actions)
		})
	}
}
