package halogen_test

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
)

type closeAccount struct{}

func (closeAccount) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.RequiresPasswordConfirmation()
}

func (closeAccount) Authorize(context.Context, *staffer) error { return nil }

func (closeAccount) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	return action.Success("Closed."), nil
}

func texted[U auth.Authenticatable](name string, user *U) *halogen.Panel[U] {
	sms := halogentest.NewFakeMultiFactorAuthenticationProvider[U]("sms")
	sms.Enable(user)

	return halogen.NewPanel(name, letIn[U]).
		Profile(halogen.NewPage[address]("Profile", letIn[U]).
			Form(func(p *address) *form.Form { return form.New(form.NewTextInput(&p.Email)) }).
			MountFunc(func(context.Context, *U) (*address, error) { return &address{}, nil }).
			SubmitFunc(func(context.Context, *U, address) (*halogen.Notification, error) { return nil, nil })).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().Provider(sms))
}

// A browser that is logged in to two panels of two user types has one
// session, in which a user of each may have the same ID.
func TestAUserOfAnotherTypePassesTheirOwnChecks(t *testing.T) {
	admin, customer := &member{ID: 7}, &staffer{ID: 7}
	renderer := halogentest.NewFixtureRenderer()
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{
		texted("admin", admin).Renderer(renderer).
			UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(closeDesk{}))),
		texted("portal", customer).Renderer(renderer).
			UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(closeAccount{}))),
	}})
	browser := client.Client.NewBrowser().WithoutRedirects()
	as := func(user func(context.Context) context.Context) *webtest.Client { return browser.WithContext(user) }
	staff := as(func(ctx context.Context) context.Context { return auth.WithUser(ctx, admin) })
	portal := as(func(ctx context.Context) context.Context { return auth.WithUser(ctx, customer) })
	const challenge, code = "/multi-factor-authentication/challenge", "123456"

	staff.PostJSON("/admin"+challenge, map[string]string{"provider": "sms", "code": code}).AssertRedirect("/admin")
	staff.Get("/admin/profile").AssertOK()
	portal.Get("/portal/profile").AssertRedirect("/portal" + challenge)

	staff.PostJSON("/admin/confirm-password", map[string]string{"provider": "sms", "code": code}).AssertRedirect("/admin")
	past := as(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, customer)
	})
	past.Get("/portal/profile").AssertOK()
	past.PostJSON("/portal/user-menu/actions/close-account", map[string]any{}).AssertStatus(423)
	past.PostJSON("/portal/confirm-password", map[string]string{"provider": "sms", "code": code}).AssertRedirect("/portal")
	if closed := past.PostJSON("/portal/user-menu/actions/close-account", map[string]any{}); closed.Status == 423 {
		t.Error("the customer's own confirmation doesn't count")
	}

	// The customer's checks take the place of none of the staff's.
	portal.PostJSON("/portal"+challenge, map[string]string{"provider": "sms", "code": code}).AssertRedirect("/portal/profile")
	staff.Get("/admin/profile").AssertOK()
	portal.Get("/portal/profile").AssertOK()
	if closed := staff.PostJSON("/admin/user-menu/actions/close-desk", map[string]any{}); closed.Status != 302 {
		t.Errorf("the staff's own confirmation answers %d once the customer confirmed", closed.Status)
	}
}

type closeDesk struct{}

func (closeDesk) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.RequiresPasswordConfirmation()
}

func (closeDesk) Authorize(context.Context, *member) error { return nil }

func (closeDesk) Handle(context.Context, *member, struct{}) (*action.Result, error) {
	return action.Success("Closed."), nil
}
