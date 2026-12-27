// Package home runs the cases of a panel's own home, conformance/http/home,
// against Go Shop with panels of its own beside Shop's.
package home

import (
	"context"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// Read where they live.
var cases = filepath.Join("..", "..", "..", "..", "..", "conformance", "http")

func stocktaking() *halogen.Page[struct{}, models.User] {
	return halogen.NewPage[struct{}]("Stocktaking", policies.ViewPanel)
}

func panel(id string) *halogen.Panel[models.User] {
	return halogen.NewPanel(id, policies.ViewPanel).Renderer(react.New()).AuthorizeFunc(mayCreateUnlistedTags)
}

// The staff may create a category and a tag, and list the categories alone.
func mayCreateUnlistedTags(_ context.Context, user *models.User, ability halogen.PolicyAbility) (*bool, error) {
	switch {
	case user.Role == models.RoleAdmin:
		return nil, nil
	case ability.Name == "TagPolicy::view_any":
		return new(false), nil
	case ability.Name == "TagPolicy::create", ability.Name == "CategoryPolicy::create":
		return new(true), nil
	}

	return nil, nil
}

func panels() []laravel.Package {
	categories := admin.Categories()

	return []laravel.Package{
		panel("empty").Profile(stocktaking()),
		panel("floor").Pages(stocktaking()),
		panel("office").Pages(halogen.NewPage[struct{}]("Payroll", policies.UpdateSettings)),
		panel("catalog").Resources(admin.Categories(), admin.Tags()),
		panel("labels").Resources(admin.Tags()),
		panel("counter").Resources(categories, admin.Tags()).NavigationFunc(func(*models.User) *navigation.Builder {
			return navigation.NewBuilder().Items(navigation.NewResourceItem(categories))
		}),
		halogen.NewPanel("safe", policies.UpdateSettings).Renderer(react.New()),
	}
}

func TestShopPassesTheHomeCases(t *testing.T) {
	all := conformance.ReadHTTPCases(t, cases)
	home := slices.DeleteFunc(all.Names(), func(name string) bool { return !strings.HasPrefix(name, "home/") })
	all.RunEach(t, home, nil, func(t *testing.T, env map[string]string) (*laraveltest.Client, conformance.ActAs) {
		client := tests.New(t, laraveltest.Env(env), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
			options.Packages = append(options.Packages, panels()...)
		}))
		return client, conformance.ActAsFirst[models.User](t, client.Context(), "role")
	})
}
