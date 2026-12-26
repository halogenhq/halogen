package halogen

import (
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

func TestANilFunctionLeavesItsSettingOut(t *testing.T) {
	everyone := func() auth.Ability[storyUser] { return nil }
	panel := NewPanel("admin", everyone).UserNameFunc(nil).NavigationFunc(nil).HomeURLFunc(nil).engine
	page := NewPage[story]("Stories", everyone).
		HeadingFunc(nil).SubheadingFunc(nil).SubmitLabelFunc(nil).MountFunc(nil).SubmitFunc(nil).RedirectFunc(nil).NavigationBadgeFunc(nil).engine
	account := accounts.NewLogin[story]().AuthenticateFunc(nil).BindPage[accounts.LoginFields]()
	custom := (&CustomPage[storyUser]{engine: &customPage{}}).NavigationBadgeFunc(nil).engine
	item := navigation.NewItem("Docs").URLFunc[storyUser](nil).BadgeFunc[storyUser](nil).BindItem()
	for setter, set := range map[string]bool{
		"Panel.UserNameFunc":                 panel.userName != nil,
		"Panel.NavigationFunc":               panel.shell.build != nil,
		"Panel.HomeURLFunc":                  panel.home.build != nil,
		"Page.HeadingFunc":                   page.heading != nil,
		"Page.SubheadingFunc":                page.subheadingFunc != nil,
		"Page.SubmitLabelFunc":               page.submitLabelFunc != nil,
		"Page.MountFunc":                     page.mount != nil,
		"Page.SubmitFunc":                    page.submit != nil,
		"Page.RedirectFunc":                  page.redirect != nil,
		"Page.NavigationBadgeFunc":           page.badge != nil,
		"accounts.Page.AuthenticateFunc":     account.Authenticate != nil,
		"CustomPage.NavigationBadgeFunc":     custom.badge != nil,
		"Resource.NavigationBadgeFunc":       For[storyUser]().NewResource[story]().NavigationBadgeFunc(nil).engine.badge != nil,
		"RenderHook.PropsFunc":               For[storyUser]().NewRenderHook(schema.RenderHookSidebarNavEnd, "Notice").PropsFunc(nil).engine.props != nil,
		"Item.URLFunc":                       item.URLFunc != nil,
		"Item.BadgeFunc":                     item.Badge != nil,
		"MenuItem.URLFunc":                   navigation.NewMenuItem("Docs").URLFunc[storyUser](nil).BindMenuItem().URLFunc != nil,
		"MultiFactorAuthentication.Required": accounts.NewMultiFactorAuthentication().RequiredFor[storyUser, func() auth.Ability[storyUser]](nil).BindMultiFactorAuthentication().Required != nil,
	} {
		if set {
			t.Errorf("%s sets a function for nil", setter)
		}
	}
	_, err := action.NewResourceURLAction("Pending").URLFunc[storyUser](nil).BindAction(bind.ActionTarget{User: users.Of[storyUser]().Type()})
	if want := "the pending action has no URL: set it with URLFunc"; err == nil || !strings.HasSuffix(err.Error(), want) {
		t.Errorf("an action without a URL binds with %v", err)
	}
}
