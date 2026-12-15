package halogen_test

import (
	"context"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

// linkKeeper is what a plugin of these tests needs of the host's user, as a
// plugin's own resource takes the host's user type as its parameter. A
// method with a pointer receiver needs the form [U any, PU interface{ *U;
// CanKeepLinks() bool }] instead, since U's method set leaves it out.
type linkKeeper interface {
	auth.Authenticatable
	CanKeepLinks() bool
}

// keeper is the host's user, who keeps links.
type keeper struct{ member }

func (keeper) CanKeepLinks() bool { return true }

// keptLinks is the plugin's resource, for any host's user that keeps links.
func keptLinks[U linkKeeper]() *halogen.Resource[post, U] {
	keeps := func() auth.Ability[U] {
		return func(_ context.Context, user *U) error { return auth.Allow((*user).CanKeepLinks()) }
	}
	each := func(*post) auth.Ability[U] { return keeps() }

	return halogen.NewResource[post, U]().Slug("kept-links").
		Policy(halogen.Policy[post, U]{ViewAny: keeps, Create: keeps, Update: each, Delete: each}).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
}

func TestAPluginsResourceTakesTheHostsUserType(t *testing.T) {
	panel := halogen.NewPanel("admin", func() auth.Ability[keeper] { return func(context.Context, *keeper) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).Resources(keptLinks[keeper]())
	halogentest.AssertPanelBoots(t, panel)
	allowed, err := panel.Allows(context.Background(), &keeper{}, halogen.PanelAbility{Subject: "kept-links", PolicyAbility: halogen.PolicyAbility{Name: "postPolicy::view_any"}})
	if err != nil || allowed == nil || !*allowed {
		t.Errorf("the host's user may keep links: %v, %v", allowed, err)
	}
}
