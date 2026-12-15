// Package admin is The Forge's admin panel, where the magazine's staff run
// its titles: the newsroom's posts, sections and tags, the meetups and their
// venues, the newsletter's readers and issues, and the staff, as far as
// Halogen's Go edition declares them. The coverage map in the module's README
// names what the Rust edition's panel has that this one doesn't yet, with the
// task that brings it.
package admin

import (
	"net/http"
	"os"
	"time"

	"go.laravel.com/middleware"
	"go.laravel.com/web"
	"golang.org/x/text/language"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"demo/admin/widgets"
	"demo/models"
	"demo/policies"
	"demo/resources"
	"redirects"
)

// Panel returns the admin panel at /admin, which every staff member enters,
// named after the application, APP_NAME. Each title's pages are under its
// slug, as /admin/forge, and a staff member opens the titles they work for
// alone. The panel names each staff member with their role, which tells a
// section editor from a writer in the user menu. The newsroom is in Hanoi:
// the panel speaks the staff member's language, or else the browser's, and
// shows times on Hanoi's clock, or on that of a staff member who works away
// from it. Every write commits whole, with its hooks and its events, or not
// at all. Posts are scheduled to the minute, so its pickers leave out the
// seconds. The publication's settings are a page of the Administration
// desk, and each staff member's profile leads the user menu. The login page
// tells whoever lands on it that the panel is the staff's. Staff reset a
// forgotten password from the login page, by a link mailed to them, and
// confirm their address before they enter. The Calendar shows the month's
// posts and meetups at the Events desk. The publication menu leads the admins
// to launch a title and to edit the current one's profile. A post's writer
// and editors talk it over in its review thread and write its article
// together, and the editors plan each newsletter issue in its own thread.
func Panel() *halogen.Panel[models.User] {
	posts := Posts().NavigationIcon("newspaper").NavigationGroup(deskNewsroom).NavigationSort(1).
		HeaderWidgets(halogenwidgets.New(widgets.PostsPerWeek{}).On(halogenwidgets.PageIndex))
	meetups := Meetups().NavigationIcon("calendar-days").NavigationGroup(deskEvents).NavigationSort(1)
	agenda := AgendaItems(meetups)
	// A meetup's pages: its details, its logistics, and its programme, whose
	// slots are records of their own under the meetup.
	meetups.RecordSubNavigation(halogen.NewSubNavigation[models.Meetup, models.User]().View().Edit().Resource(agenda))

	renderer := react.New()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(renderer).
		BrandLogo("/logo.svg").
		DarkModeBrandLogo("/logo-dark.svg").
		BrandLogoHeight("2rem").
		// The anvil alone, where the sidebar collapsed to its icons has no
		// room for the wordmark.
		BrandLogoCollapsed("/logo-mark.svg").
		Favicon("/favicon.ico").
		// Staff add the panel to their phones' home screens, where it opens
		// as an app in the page's colors.
		TouchIcon("/apple-touch-icon.png").
		Manifest().
		ThemeColor(halogen.NewThemeColor("#f8f9fb").Dark("#0d0e11")).
		// The blue of the anvil in the magazine's logo, from which the panel
		// derives its accent's shades.
		Colors(halogen.NewColors().Primary("#1447e6")).
		// The way home in the sidebar wears the anvil of the magazine's
		// logo, in the line of the panel's other icons.
		Icons(map[schema.IconAlias]schema.Icon{schema.IconAliasDashboardNavigationItem: "anvil"}).
		DatabaseTransactions().
		// Browsers revalidate the panel's pages, and keep no copy of a
		// staff member's.
		Middleware(middleware.CacheHeaders{Private: true, NoCache: true}).
		AuthMiddleware(middleware.CacheHeaders{Private: true, NoStore: true}).
		// Staff reset their password, which is how an invitee sets theirs,
		// and verify their email before they use the panel.
		PasswordReset().
		EmailVerification().
		EmailChangeVerification().Impersonation().SocialLogin(accounts.NewProvider("github")).
		Login(StaffLogin()).
		FormDefaults(halogen.NewFormDefaults().WithoutSeconds()).
		UserNameFunc(func(u *models.User) string { return u.Name + " (" + u.Role.Label() + ")" }).
		UserAvatarFunc(avatar).
		Tenant[models.Publication]().
		TenantRegistration(RegisterPublication()).
		TenantProfile(EditPublicationProfile()).
		Timezone("Asia/Ho_Chi_Minh").
		TimezoneFunc(func(u *models.User) string {
			if u.Timezone == nil {
				return ""
			}
			return *u.Timezone
		}).
		// A writer's covers that wait for a save stay on the private disk,
		// and abandoned drafts can't fill the newsroom's disk.
		FilesDisk("local").
		MaxPendingUploadBytes(64*1024*1024).
		// The mailing service picks a workbook of readers' addresses up the
		// day it's exported, so the addresses leave the disk two days later
		// rather than after a week.
		ExportsRetention(48*time.Hour).
		// The deploy sends traffic to a release once its tables and its
		// queue pass the checks of halogen:doctor.
		ReadinessRoute().
		Translations("vi", resources.Vietnamese).
		Catalog(newsroomCatalog).
		LocaleFunc(locale).
		UnsavedChangesAlerts().
		NavigationGroups(desks()...).
		NavigationItems(sidebarItems(posts)...).
		// A record's pages and the Website's sit in a row above the page,
		// which leaves an editor's form and its aside the window's width
		// beside the sidebar.
		SubNavigationPosition(schema.SubNavigationPositionTop).
		UserMenuItems(userMenuLinks()...).
		// Writers start their pitches over, apart from the links above.
		UserMenuItems(userMenuActions()...).
		// Writers attach photos straight from their cameras, which a save
		// over the server's 16 MB refuses.
		ErrorNotification(http.StatusRequestEntityTooLarge, "Too large to save", "Images must be under 16 MB: export a smaller one and try again.").
		// The newsroom's log shows what the strict policy refused, as when a
		// plugin's update injects a style. The venues' maps draw
		// OpenStreetMap's tiles.
		ContentSecurityPolicy(func(csp *halogen.ContentSecurityPolicy) *halogen.ContentSecurityPolicy {
			return csp.ReportToPanel().Add(halogen.DirectiveImgSrc, "https://tile.openstreetmap.org")
		}).
		DatabaseNotifications(Notifications).
		// A mention notifies only those who may read the post or the issue,
		// and says whom it didn't. It goes by email too, so that the editors
		// whom a contributor asks in a review thread hear of it away from the
		// desk; a reply stays in the bell.
		Discussions(Discussions).
		DiscussionMail(halogen.DiscussionReasonMention).
		// A draft that nobody touched for a month goes with halogen:prune.
		CollaborationDrafts(Drafts).
		SavedViews(SavedViews).
		ActivityLog(Activity).ActivityLogPage(viewActivity).ActivityLogRetention(365 * 24 * time.Hour).
		Broadcasting().
		Resources(newsroom(posts, meetups, agenda)...).
		Dashboards(dashboards(meetups)...).
		Pages(SettingsPage()).
		Profile(ProfilePage()).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication[models.User]().
			App(accounts.NewAppAuthentication().Recoverable()).Email(accounts.NewEmailAuthentication()).
			RequiredFor(func(u *models.User) bool { return u.Role.CanEdit() })).
		CustomPages(Calendar(posts, meetups)).
		// The asset module that the Rust edition's Vite config builds from
		// resources/js/halogen, and the theme that Tailwind compiles from its
		// components' utilities, which the repository keeps built. The module
		// lists what it registers, and the boot fails on a component that it
		// leaves out.
		AssetModules(halogen.NewAssetModule(renderer, "/build/halogen-extensions/extensions.js").
			Components("MapPicker", "LocationColumn", "LocationEntry", "NextMeetup").
			Pages("Calendar")).
		Theme("/build/halogen/theme.css").
		// The plugin keeps the old links of the posts, which it lists with
		// its Check a link page in the Website cluster, beside the
		// publication's settings, and its link to Search Console under the
		// cluster's desk.
		Plugins(redirects.New[models.User](posts, postLinks{}).Cluster(Website))
}

// avatar returns the URL of a staff member's portrait on the public disk,
// or none for their initials.
func avatar(u *models.User) *string {
	if u.Avatar == nil {
		return nil
	}
	url := "/storage/" + *u.Avatar

	return &url
}

// newsroom returns the panel's resources in the sidebar's order, each at its
// desk: the posts first in the Newsroom, with the categories that file them
// under their item, the tags, which editors reach through posts, the meetups, with
// their agenda under each meetup, and their venues at Events, the subscribers and the newsletter's issues at Audience,
// and the staff in Administration.
func newsroom(posts *halogen.Resource[models.Post, models.User], meetups *halogen.Resource[models.Meetup, models.User], agenda *halogen.Resource[models.AgendaItem, models.User]) []halogen.PanelResource[models.User] {
	return []halogen.PanelResource[models.User]{
		posts,
		Comments(),
		Media(),
		archivedPosts(posts),
		Categories().NavigationIcon("folder").NavigationGroup(deskNewsroom).NavigationSort(3).NavigationParentItem(posts),
		Tags().NavigationIcon("tags").WithoutNavigation(),
		meetups,
		agenda,
		Venues().NavigationIcon("map-pin").NavigationGroup(deskEvents).NavigationSort(2).
			FooterWidgets(halogenwidgets.New(widgets.VenueActivity{Meetups: meetups}).On(halogenwidgets.PageView)),
		Subscribers().NavigationIcon("mail").NavigationGroup(deskAudience).NavigationSort(1).
			HeaderWidgets(
				halogenwidgets.New(widgets.AudienceGrowth{}),
				halogenwidgets.New(widgets.SubscribersByStatus{Statuses: subscriberStatuses}),
			),
		Issues().NavigationIcon("send").NavigationGroup(deskAudience).NavigationSort(2),
		Staff(posts).NavigationIcon("users").NavigationGroup(deskAdministration),
	}
}

// locale returns the staff member's language, or else a guest's browser's
// first, such as vi-VN, which Halogen matches to the vi messages.
func locale(r *web.Request, user *models.User) (string, error) {
	if user != nil {
		return user.Locale, nil
	}
	languages, _, err := language.ParseAcceptLanguage(r.Header.Get("Accept-Language"))
	if err != nil || len(languages) == 0 {
		return "", nil
	}

	return languages[0].String(), nil
}

// StaffLogin is the panel's login page: the login form under a notice that
// the panel is for the magazine's staff, which reminds a new colleague that
// their invitation sets their password. A public deployment of the demo
// sets DEMO_NOTICE, which tells its visitors what sharing it means, such as
// when its data resets, in a line as plain as the staff's.
func StaffLogin() *halogen.AccountPage[struct{}] {
	notice := os.Getenv("DEMO_NOTICE")

	return halogen.NewAccountPage[struct{}]().Form(func(*struct{}) *form.Form {
		var components []form.Component
		if notice != "" {
			components = append(components, form.NewText(notice))
		}

		return form.New(append(components, form.NewText("For The Forge's staff: new colleagues set their password from the link in their invitation."))...)
	})
}
