package posts

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// What each role may see of the posts' form and list, kept in
// testdata/snapshots/posts.<role>.json: a change to what one role sees, such
// as the writer's fee that only admins see, shows in that role's file alone.

// assertSnapshot asserts the snapshot of the posts' schema as the seeded
// staff member who first took role sees it.
func assertSnapshot(t *testing.T, role models.Role) {
	client := tests.New(t)
	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Posts(), firstWith(t, client, role), role)
}

func TestAnAdminSeesTheWholePost(t *testing.T) {
	assertSnapshot(t, models.RoleAdmin)
}

func TestAnEditorSeesThePostWithoutItsFee(t *testing.T) {
	assertSnapshot(t, models.RoleEditor)
}

func TestAnAuthorSeesTheirOwnPosts(t *testing.T) {
	assertSnapshot(t, models.RoleAuthor)
}

func TestAContributorSeesTheirOwnPosts(t *testing.T) {
	assertSnapshot(t, models.RoleContributor)
}

func TestAModeratorSeesThePosts(t *testing.T) {
	assertSnapshot(t, models.RoleModerator)
}
