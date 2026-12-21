// Package tests holds the examples for docs/test-and-deploy/test-resources.md.
package tests

//#region test-and-deploy/test-resources/pages-and-widgets-2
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
		AssertRedirectBackWithErrors("name")
	halogentest.ReadFormPage(t, refused).AssertHasFormErrors("name")
	halogentest.AssertNotNotified(t, refused)
}

//#endregion test-and-deploy/test-resources/pages-and-widgets-2
