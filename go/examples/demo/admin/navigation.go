package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// The magazine's desks, which group the panel's sidebar, each headed in the staff member's language.
var (
	deskNewsroom       = i18n.LabelOf("Newsroom")
	deskEvents         = i18n.LabelOf("Events")
	deskAudience       = i18n.LabelOf("Audience")
	deskAdministration = i18n.LabelOf("Administration")
)

// Website is what keeps the magazine's website working, under one item of
// the Administration desk and a sub-navigation, at /admin/{title}/website:
// the publication's settings, and the Redirects plugin's redirects and
// missing pages.
var Website = halogen.NewCluster("Website").NavigationIcon(schema.IconGlobe).NavigationGroup(deskAdministration)

// Operations is the work that the website and the newsletter do outside a
// request, under one item of the Administration desk and a sub-navigation, at
// /admin/{title}/operations: the Operations plugin's queues, failed and
// finished jobs, batches, workflows' runs, the schedule's tasks and the
// editors' own, the Feature flags plugin's page, and the Webhooks plugin's
// partners, deliveries and received calls.
var Operations = halogen.NewCluster("Operations").NavigationIcon(schema.IconServerCog).NavigationGroup(deskAdministration)

// Each role works at one or two desks, and most at the first ones, so Administration starts collapsed.
func desks() []*navigation.Group {
	return []*navigation.Group{
		navigation.NewGroup(deskNewsroom).Icon(schema.IconNewspaper).Collapsible(),
		navigation.NewGroup(deskEvents).Icon(schema.IconCalendarDays).Collapsible(),
		navigation.NewGroup(deskAudience).Icon(schema.IconMail).Collapsible(),
		navigation.NewGroup(deskAdministration).Icon(schema.IconSettings).Collapsed(),
	}
}

func sidebarItems(posts *Resource[models.Post]) []*navigation.Item {
	return []*navigation.Item{
		navigation.NewItem("New post").
			URLFunc(func(ctx context.Context, _ *models.User) (string, error) { return posts.CreateURL(ctx) }).
			Icon(schema.IconFilePlus).
			Group(deskNewsroom).
			Sort(1).
			VisibleFor(policies.CreatePost),
		navigation.NewItem("Analytics").
			URL("https://analytics.google.com/").
			OpenURLInNewTab().
			Icon(schema.IconChartLine).
			Group(deskAdministration).
			VisibleFor(policies.ViewAnalytics),
		activityItem(),
	}
}

// The contributors' portal opens as it is, on the staff member's session.
func userMenuLinks() []*navigation.MenuItem {
	return []*navigation.MenuItem{
		navigation.NewMenuItem("Style guide").
			URL("/style-guide").
			OpenURLInNewTab().
			Icon(schema.IconBookOpen).
			VisibleFor(policies.ViewStyleGuide),
		navigation.NewMenuItem("Contributor portal").
			URL("/write").
			Icon(schema.IconPenLine).
			VisibleFor(policies.ViewPortal),
	}
}
