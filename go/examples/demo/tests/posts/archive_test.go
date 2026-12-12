package posts

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestTheArchiveHasItsOwnHeadingAndDoesNotCreate(t *testing.T) {
	client := tests.New(t)
	admin := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "admin")
	const archive = "/admin/forge/archived-posts"
	admin.Get("/admin/forge/posts").AssertOK().AssertProp("heading.subheading", "Every post of the title, from pitch to publication.")
	admin.Get(archive).AssertOK().AssertProp("heading.subheading", "Posts published more than 90 days ago, for corrections and search updates.")
	admin.Get(archive + "/create").AssertNotFound()
	admin.PostJSON(archive, map[string]any{}).AssertNotFound()
}
