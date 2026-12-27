// Package tests holds the test of the page "Tree" (docs/tables/tree.md).
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	tree "shop/docs/tables/tree/admin"
	"shop/policies"
	"shop/tests"
)

// New boots Shop with the categories in a tree of two levels.
func New(t testing.TB) *laraveltest.Client {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Resources(tree.Categories().Table(tree.TwoLevelsTable))
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{panel}
	}))
}

func TestTheMenuKeepsTwoLevels(t *testing.T) {
	client := New(t)
	admin := client.Create(factories.User)
	const list = "/admin/categories"
	headphones, coffee := categoryNamed(t, client, "Headphones"), categoryNamed(t, client, "Coffee")

	halogentest.Move(client.ActingAs(&admin).Client.From(list), list, coffee.ID, headphones.ID, nil)

	if moved := categoryNamed(t, client, "Coffee"); *moved.ParentID != *coffee.ParentID {
		t.Fatal("Coffee moved to a third level")
	}
}
