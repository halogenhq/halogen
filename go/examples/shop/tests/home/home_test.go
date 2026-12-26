// Package home runs the cases of a panel's own home, conformance/http/home,
// against Go Shop with three panels beside its own: an empty one, the floor's,
// which has a page alone, and the catalog's, whose tags only an admin may list.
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

func empty() *halogen.Panel[models.User] {
	return halogen.NewPanel("empty", policies.ViewPanel).Renderer(react.New()).Profile(stocktaking())
}

func floor() *halogen.Panel[models.User] {
	return halogen.NewPanel("floor", policies.ViewPanel).Renderer(react.New()).Pages(stocktaking())
}

func catalog() *halogen.Panel[models.User] {
	return halogen.NewPanel("catalog", policies.ViewPanel).
		Renderer(react.New()).
		Resources(admin.Categories(), admin.Tags()).
		AuthorizeFunc(func(_ context.Context, user *models.User, ability halogen.PolicyAbility) (*bool, error) {
			if ability.Name == "TagPolicy::view_any" && user.Role != models.RoleAdmin {
				return new(false), nil
			}
			return nil, nil
		})
}

func TestShopPassesTheHomeCases(t *testing.T) {
	all := conformance.ReadHTTPCases(t, cases)
	home := slices.DeleteFunc(all.Names(), func(name string) bool { return !strings.HasPrefix(name, "home/") })
	all.RunEach(t, home, nil, func(t *testing.T, env map[string]string) (*laraveltest.Client, conformance.ActAs) {
		client := tests.New(t, laraveltest.Env(env), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
			options.Packages = append(options.Packages, empty(), floor(), catalog())
		}))
		return client, conformance.ActAsFirst[models.User](t, client.Context(), "role")
	})
}
