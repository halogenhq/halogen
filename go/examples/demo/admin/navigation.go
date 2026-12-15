package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// The magazine's desks, which group the panel's sidebar.
const (
	deskNewsroom       = "Newsroom"
	deskEvents         = "Events"
	deskAudience       = "Audience"
	deskAdministration = "Administration"
)

// Website is what keeps the magazine's website working, under one item of
// the Administration desk and a sub-navigation, at /admin/{title}/website:
// the publication's settings, and the Redirects plugin's redirects and
// Check a link.
var Website = halogen.NewCluster("Website").NavigationIcon(schema.IconGlobe).NavigationGroup(deskAdministration)

// Each role works at one or two desks, and most at the first ones, so Administration starts collapsed.
func desks() []*navigation.Group {
	return []*navigation.Group{
		navigation.NewGroup(deskNewsroom).Icon(schema.IconNewspaper).Collapsible(),
		navigation.NewGroup(deskEvents).Icon(schema.IconCalendarDays).Collapsible(),
		navigation.NewGroup(deskAudience).Icon(schema.IconMail).Collapsible(),
		navigation.NewGroup(deskAdministration).Icon(schema.IconSettings).Collapsed(),
	}
}

func sidebarItems(posts *halogen.Resource[models.Post, models.User]) []*navigation.Item[models.User] {
	return []*navigation.Item[models.User]{
		navigation.NewItem[models.User]("New post").
			URLFunc(func(ctx context.Context, _ *models.User) (string, error) { return posts.CreateURL(ctx) }).
			Icon(schema.IconFilePlus).
			Group(deskNewsroom).
			Sort(1).
			VisibleFor(policies.CreatePost),
		navigation.NewItem[models.User]("Analytics").
			URL("https://analytics.theforge.example").
			OpenURLInNewTab().
			Icon(schema.IconChartLine).
			Group(deskAdministration).
			VisibleFor(policies.ViewAnalytics),
		activityItem(),
	}
}

// The contributors' portal opens as it is, on the staff member's session.
func userMenuLinks() []*navigation.MenuItem[models.User] {
	return []*navigation.MenuItem[models.User]{
		navigation.NewMenuItem[models.User]("Style guide").
			URL("https://theforge.example/style-guide").
			OpenURLInNewTab().
			Icon(schema.IconBookOpen).
			VisibleFor(policies.ViewStyleGuide),
		navigation.NewMenuItem[models.User]("Contributor portal").
			URL("/write").
			Icon(schema.IconPenLine).
			VisibleFor(policies.ViewPortal),
	}
}
