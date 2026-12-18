package halogen_test

import (
	"context"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

// A method with a pointer receiver needs the form [U any, PU interface{ *U; CanKeepLinks() bool }] instead, since U's
// method set leaves it out.
type linkKeeper interface {
	auth.Authenticatable
	CanKeepLinks() bool
}

type keeper struct{ member }

func (keeper) CanKeepLinks() bool { return true }

func keepsLinks[U linkKeeper]() auth.Ability[U] {
	return func(_ context.Context, user *U) error { return auth.Allow((*user).CanKeepLinks()) }
}

func keepsLink[U linkKeeper](*post) auth.Ability[U] { return keepsLinks[U]() }

func keptLinks[U linkKeeper]() *halogen.Resource[post, U] {
	return halogen.For[U]().NewResource[post]().Slug("kept-links").
		Policy(halogen.Policy[post, U]{ViewAny: keepsLinks[U], Create: keepsLinks[U], Update: keepsLink[U], Delete: keepsLink[U]}).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
}

func TestAPluginsResourceTakesTheHostsUserType(t *testing.T) {
	panel := halogen.NewPanel("admin", func() auth.Ability[keeper] { return func(context.Context, *keeper) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).Resources(keptLinks[keeper]())
	halogentest.AssertPanelBoots(t, panel)
	allowed, err := panel.Allows(context.Background(), &keeper{}, halogen.PanelAbility{Subject: halogen.AbilitySubjectResource, Slug: "kept-links", PolicyAbility: halogen.PolicyAbility{Name: "PostPolicy::view_any"}})
	if err != nil || allowed == nil || !*allowed {
		t.Errorf("the host's user may keep links: %v, %v", allowed, err)
	}
}
