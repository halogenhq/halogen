package posts

import (
	"testing"

	"demo/models"
	"demo/tests"
)

func TestTheArchiveHasItsOwnHeadingAndDoesNotCreate(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	const archive = "/admin/forge/archived-posts"
	admin.Get("/admin/forge/posts").AssertOK().AssertPropMissing("heading.subheading")
	admin.Get(archive).AssertOK().AssertProp("heading.subheading", "Published more than 90 days ago")
	admin.Get(archive + "/create").AssertNotFound()
	admin.PostJSON(archive, map[string]any{}).AssertNotFound()
}
