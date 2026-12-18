package posts

import (
	"slices"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestTheArchiveHasItsOwnHeadingAndDoesNotCreate(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	const archive = "/admin/forge/archived-posts"
	admin.Get("/admin/forge/posts").AssertOK().AssertProp("heading.subheading", "Every post of the title, from pitch to publication.")
	admin.Get(archive).AssertOK().AssertProp("heading.subheading", "Posts published more than 90 days ago, for corrections and search updates.")
	admin.Get(archive + "/create").AssertNotFound()
	admin.PostJSON(archive, map[string]any{}).AssertNotFound()
}

// No tab of the whole shelf matches a post published 90 days ago, and the
// partners' feed and spreadsheet add new posts, so the archive's list offers
// neither.
func TestTheArchiveHasNoTabsAndNoFeed(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	read := func(path string) (tabs, actions, empty []string) {
		props := halogentest.ReadPage[schema.ResourcesIndexProps](t, editor.Get(path).AssertOK())
		for _, tab := range props.Resource.Table.Tabs {
			tabs = append(tabs, tab.Name)
		}
		for _, item := range props.HeaderActions {
			if item.Action != nil {
				actions = append(actions, item.Action.Name)
			}
		}

		return tabs, actions, props.Resource.Table.EmptyStateActions
	}
	tabs, actions, empty := read("/admin/forge/posts")
	if !slices.Equal(tabs, []string{"all", "needs_review", "scheduled"}) || !slices.Contains(actions, "sync-partner-feed") || !slices.Contains(empty, "sync-partner-feed") {
		t.Errorf("the posts list has the tabs %v, the header actions %v and the empty state's %v", tabs, actions, empty)
	}
	tabs, actions, empty = read("/admin/forge/archived-posts")
	if len(tabs) != 0 || len(actions) != 0 || len(empty) != 0 {
		t.Errorf("the archive has the tabs %v, the header actions %v and the empty state's %v", tabs, actions, empty)
	}
}
