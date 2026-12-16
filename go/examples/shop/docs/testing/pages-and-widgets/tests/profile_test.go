// Package tests holds the profile's test of the Go edition's page "Test
// pages, dashboards and widgets" (docs/go/testing/pages-and-widgets.md).
package tests

//#region testing/pages-and-widgets/2
import (
	"net/url"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAnEmptyNameGoesBackToItsField(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	const profile = "/admin/profile"

	refused := client.ActingAs(&staff).From(profile).
		Patch(profile, url.Values{"name": {""}}).
		AssertRedirectBackWithErrors("name").
		AssertInertia("Halogen/Pages/Show")
	halogentest.ReadFormPage(t, refused).AssertHasFormErrors("name")
	halogentest.AssertNotNotified(t, refused)
}

//#endregion testing/pages-and-widgets/2
