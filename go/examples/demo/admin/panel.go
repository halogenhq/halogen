// Package admin is The Forge's admin panel, where the magazine's staff run
// its titles: the newsroom's posts, sections and tags, the meetups and their
// venues, the newsletter's readers and issues, and the staff. The coverage
// map, examples/forge/coverage-map.md, says where each feature is and why.
package admin

import (
	"context"
	"net/http"
	"time"

	"go.laravel.com/lang"
	"go.laravel.com/middleware"
	"go.laravel.com/web"
	"golang.org/x/text/language"

	barcodes "github.com/halogenhq/halogen-barcodes/go"
	maps "github.com/halogenhq/halogen-maps/go"
	settings "github.com/halogenhq/halogen-settings/go"
	signature "github.com/halogenhq/halogen-signature/go"
	translatable "github.com/halogenhq/halogen-translatable/go"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/imports/xlsx"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/schema"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"demo/admin/widgets"
	"demo/models"
	headlinenotice "demo/plugins/headline-notice"
	"demo/policies"
	"demo/renderers"
	"demo/resources"
	"demo/themes/forge"
)

// panels declares what this package's panel shows its users.
var panels = halogen.For[models.User]()

// workflowInWords is what the assistant and the staff's AI clients read of how the newsroom works.
const workflowInWords = "A post goes from a writer's draft to review, where an editor takes it on, then to ready, and only an editor publishes it."

type (
	// Resource is a resource of the records M in this package's panel.
	Resource[M any] = halogen.Resource[M, models.User]
	// Policy is what the panel's users may do with the records M.
	Policy[M any] = halogen.Policy[M, models.User]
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
// desk, and each staff member's profile leads the user menu. Staff reset a
// forgotten password from the login page, by a link mailed to them, and
// confirm their address before they enter. The publication menu leads the admins
// to launch a title and to edit the current one's profile. A post's writer
// and editors talk it over in its review thread and write its article
// together, and the editors plan each newsletter issue in its own thread.
func Panel() *halogen.Panel[models.User] {
	script := NewScripted()
	comments := Comments()
	tags := Tags().NavigationIcon(schema.IconTags).WithoutNavigation()
	posts := Posts(comments, tags).NavigationIcon(schema.IconNewspaper).NavigationGroup(deskNewsroom).NavigationSort(1).
		HeaderWidgets(halogenwidgets.New(widgets.PostsPerWeek{}).On(halogenwidgets.PageIndex))
	meetups := Meetups().NavigationIcon(schema.IconCalendarDays).NavigationGroup(deskEvents).NavigationSort(1)
	subscribers := Subscribers().NavigationIcon(schema.IconMail).NavigationGroup(deskAudience).NavigationSort(1)
	subscribers.HeaderWidgets(
		halogenwidgets.New(widgets.AudienceGrowth{}).On(halogenwidgets.PageIndex),
		halogenwidgets.New(widgets.SubscribersByStatus{Subscribers: subscribers, Statuses: subscriberStatuses}).On(halogenwidgets.PageIndex),
		halogenwidgets.New(widgets.SignUps{}).On(halogenwidgets.PageIndex),
	)
	agenda := AgendaItems(meetups).HeaderWidgets(halogenwidgets.New(widgets.AgendaOverview{}).On(halogenwidgets.PageIndex))
	// A meetup's pages: its details, its logistics, and its programme, whose
	// slots are records of their own under the meetup.
	meetups.RecordSubNavigation(panels.NewSubNavigation[models.Meetup]().View().Edit().Resource(agenda))
	// The programme under the meetup's details on its View page, as the
	// Agenda page lists it, with that page's columns, actions and policy.
	// The edit form writes the slots itself, so the edit page leaves it out.
	// Beside it, the newsletter's issues that announce the meetup.
	meetups.RelationManagers(halogen.NewResourceRelationManager(agenda).HiddenOn(schema.OperationEdit), MeetupIssues())

	renderer := renderers.Chosen()

	panel := halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(renderer.Renderer).
		// The sections' swatches, as the theme's chart colors draw their series,
		// and the logo's color, which draws the meetups on their calendar.
		Colors(halogen.NewColors().Register("teal", "#1d9999").Register("orange", "#d27908").Register("chlorine", "#c9f31d")).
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
		ThemeColor(halogen.NewThemeColor("#fafaf9").Dark("#10110f")).
		// Staff tell a laptop's newsroom from the public one, which wears no badge.
		EnvironmentIndicator().
		// The way home in the sidebar wears the anvil of the magazine's
		// logo, in the line of the panel's other icons.
		Icons(map[schema.IconAlias]schema.Icon{schema.IconAliasDashboardNavigationItem: schema.IconAnvil}).
		DatabaseTransactions().
		// Browsers revalidate the panel's pages, and keep no copy of a
		// staff member's.
		Middleware(middleware.CacheHeaders{Private: true, NoCache: true}).
		AuthMiddleware(middleware.CacheHeaders{Private: true, NoStore: true}).
		// Staff reset their password, which is how an invitee sets theirs,
		// and verify their email before they use the panel.
		Login(staffLogin()).
		PasswordReset().
		EmailVerification().
		EmailChangeVerification().Impersonation().SocialLogin(accounts.NewProvider("github")).
		FormDefaults(halogen.NewFormDefaults().WithoutSeconds()).
		UserNameFunc(func(ctx context.Context, u *models.User) string {
			return u.Name + " (" + lang.Get(ctx, u.Role.Label()) + ")"
		}).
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
		// A notification to a staff member reads in their language, whoever
		// sends it.
		PreferredLocaleFunc(func(_ context.Context, u *models.User) string { return u.Locale }).
		// A writer's covers that wait for a save stay on the private disk,
		// and abandoned drafts can't fill the newsroom's disk.
		FilesDisk("local").
		MaxPendingUploadBytes(64*1024*1024).
		// The mailing service picks a workbook of readers' addresses up the
		// day it's exported, so the addresses leave the disk two days later
		// rather than after a week.
		ExportsRetention(48*time.Hour).
		// The meetups' organisers keep their sign-ups in Excel, and send the
		// workbook that it saves.
		WorkbookImports(xlsx.Reader{}).
		// The deploy sends traffic to a release once its tables are
		// migrated and its disk takes a write.
		ReadinessRoute().
		// An editor opens the posts from a link many times a day, so a
		// deploy that sets INERTIA_SSR sends the rows with the page.
		SSR(renderer.SSR).
		// A tenant is a publication, in English as in Vietnamese.
		Translations("en", resources.OverridesEn).
		Translations("vi", resources.OverridesVi).
		// The newsletter goes out in English and in Vietnamese, each
		// reader's in the language they took.
		ContentLocale("en", "English").
		ContentLocale("vi", "Vietnamese").
		LocaleFunc(locale).
		NavigationGroups(desks()...).
		NavigationItems(sidebarItems(posts)...).
		// A record's pages and the Website's sit in a row above the page,
		// which leaves an editor's form and its aside the window's width
		// beside the sidebar.
		SubNavigationPosition(schema.SubNavigationPositionTop).
		UserMenuItems(userMenuLinks()...).
		// Writers start their pitches over, apart from the links above, and
		// a public deployment's visitors start its data over.
		UserMenuItems(userMenuActions()...).
		// Writers attach photos straight from their cameras, which a save
		// over the server's 16 MB refuses.
		ErrorNotification(http.StatusRequestEntityTooLarge, "Too large to save", "Images must be under 16 MB: export a smaller one and try again").
		// The newsroom's log shows what the strict policy refused, as when a
		// plugin's update injects a style.
		ContentSecurityPolicyReportToPanel().
		DatabaseNotifications(Notifications).
		// A mention notifies only those who may read the post or the issue,
		// and says whom it didn't. It goes by email too, so that the editors
		// whom a contributor asks in a review thread hear of it away from the
		// desk; a reply stays in the bell.
		Discussions(Discussions).
		DiscussionMail(halogen.DiscussionReasonMention).
		DiscussionMutes(DiscussionMutes).
		// A draft that nobody touched for a month goes with halogen:prune.
		CollaborationDrafts(Drafts).
		SavedViews(SavedViews).
		DashboardLayouts(DashboardLayouts).
		AccessTokens(AccessTokens).
		// Staff connect Claude and ChatGPT to the newsroom's MCP server, which
		// acts as them within what they allow on the consent page, and revoke
		// a client from their account. An admin's agent purges the page cache
		// from Settings, once the admin confirms it.
		OAuth(OAuth).
		MCP(mcp.New().Instructions(workflowInWords).Action[PurgeCache]()).
		// The newsroom's scripts, the weekly digest and the moderators'
		// hourly sweep, call /admin/{publication}/api with a staff member's
		// personal access token. A client that a member connects with OAuth
		// asks again for the API, apart from the MCP server, and its token
		// works at the one that it asked for.
		API(api.New()).
		// The assistant answers with the provider that AI_PROVIDER names, which
		// hands a step that it can't take to the demo's script, else with the
		// script, which needs no provider's key. The public demo's visitors
		// share the staff's accounts, so each spends little a day.
		Conversations(Conversations).
		Screens(Screens).
		Assistant(assistant.New().ProviderFunc(func(ctx context.Context, user *models.User) (assistant.TextProvider, error) {
			if provider := assistant.EnvironmentProvider(ctx); provider != nil {
				return NewLive(provider, script.For(user)), nil
			}
			return script.For(user), nil
		}).Instructions(workflowInWords).
			SuggestionsFunc(script.QuestionsFor).ShareScreensFor(policies.ShareScreens).DailyTokenBudget(50_000).
			Widgets(halogenwidgets.New(widgets.PostsPerWeek{}), halogenwidgets.New(widgets.WriterFees{}).VisibleFor(policies.ViewFee))).
		ActivityLog(Activity).ActivityLogPage(policies.ViewActivity).ActivityLogExport(policies.ExportActivity).ActivityLogRetention(365*24*time.Hour).
		Broadcasting().
		Resources(newsroomResources(posts, comments, tags, meetups, agenda, subscribers)...).
		Dashboards(dashboards(posts, comments, subscribers, meetups)...).
		Pages(SettingsPage()).
		Profile(ProfilePage()).
		// The profile's section says why staff don't delete their own
		// accounts.
		AccountDeletionFor(policies.DeleteOwnAccount).
		// The asset module that Vite builds from examples/forge/frontend, and
		// the theme that Tailwind compiles from its components' utilities,
		// which the repository keeps built. The module lists what it
		// registers, and the boot fails on a component that it leaves out.
		AssetModules(halogen.NewAssetModule(renderer.Renderer, renderer.Extensions).
			Components("NextMeetup")).
		Theme(renderer.Theme).
		ThemePreset(forge.Theme()).
		// A post whose headline changes keeps its old address, in the Website
		// cluster beside the publication's settings, with the addresses that
		// readers missed. The writer of a headline reads that a better one
		// breaks no link, and the editors open Search Console from the
		// cluster's desk. The publication's settings, which the Settings page
		// edits and the website reads, are in the Settings plugin's table.
		// The admins' backups have an item of their own at the desk, so that
		// the sidebar counts a destination that missed its night's archive,
		// and the queued work is the Operations cluster's, with the webhooks
		// of the syndication partners, the newsletter provider's calls and the
		// flags that the editor-in-chief opens to the writers. The meetups'
		// topics in English and Vietnamese are the editors' to keep on a page
		// of the Events desk, and so are the photos that the community team
		// adds to the meetups. The community team words the email that
		// confirms a reader's address for each title at the Audience desk. The
		// venues are on OpenStreetMap, where the organisers pin them. The
		// editor-in-chief narrows what each persona may do on the Roles page,
		// beside the staff. The writers' fee statements that the admins opened
		// or sent are on the Documents page.
		Plugins(
			websiteRedirects(),
			headlinenotice.New(posts).NavigationGroup(deskAdministration),
			websiteHealth(),
			nightlyBackups(),
			queuedWork(),
			partnerWebhooks(),
			rollouts(),
			topicsPlugin(),
			photosPlugin(),
			emailsPlugin(),
			maps.New[models.User](),
			// The QR code on a meetup's page.
			barcodes.New[models.User](),
			// The venue's caretaker signs on the organiser's tablet that the room
			// is back in good order, and the picture stays on the private disk.
			signature.NewPlugin[models.User]().Disk("local").Owner[models.Meetup](),
			settings.New[models.User](),
			// The issues' preheaders go through Spatie's laravel-translatable-go,
			// as the rest of the newsroom's code reads them.
			translatable.New[models.User](),
			staffRoles(),
			statements(),
		).
		// The editor-in-chief's assistant and AI clients say who may do what.
		// Every other plugin's records stay closed to AI.
		ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
			if resource.Labels().Slug == "roles" {
				return additions.OpenToAI()
			}
			return additions
		})

	// The visitors of a public deployment share its account, where one
	// visitor's second factor would lock the others out, and whose profiles
	// would list each other's devices. The staff's own laptops log them out after
	// half an hour without work, since readers' addresses and drafts under embargo
	// are a tab away. A passkey also signs its staff member in without a password.
	if _, _, shared := models.SharedAccount(); shared {
		panel.WithoutDevices()
	} else {
		panel.IdleTimeout(30 * time.Minute).
			LoginLifetime(12 * time.Hour).
			MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
				App(accounts.NewAppAuthentication().Recoverable()).Email(accounts.NewEmailAuthentication()).Passkeys(accounts.NewPasskeyAuthentication()).
				RequiredFor(policies.RequiresMultiFactorAuthentication)).
			PasskeyLogin()
	}

	return panel
}

func avatar(u *models.User) *string {
	if u.Avatar == nil {
		return nil
	}

	return new("/storage/" + *u.Avatar)
}

// In the sidebar's order.
func newsroomResources(posts *Resource[models.Post], comments *Resource[models.Comment], tags *Resource[models.Tag], meetups *Resource[models.Meetup], agenda *Resource[models.AgendaItem], subscribers *Resource[models.Subscriber]) []halogen.PanelResource[models.User] {
	return []halogen.PanelResource[models.User]{
		posts,
		comments,
		Media(),
		archivedPosts(posts),
		withSectionComments(Categories(), comments).NavigationIcon(schema.IconFolder).NavigationGroup(deskNewsroom).NavigationSort(3).NavigationParentItem(posts),
		tags,
		meetups,
		agenda,
		Venues(meetups).NavigationIcon(schema.IconMapPin).NavigationGroup(deskEvents).NavigationSort(2).
			FooterWidgets(halogenwidgets.New(widgets.VenueActivity{Meetups: meetups}).On(halogenwidgets.PageView)),
		subscribers,
		Issues().NavigationIcon(schema.IconSend).NavigationGroup(deskAudience).NavigationSort(2).
			// The editor follows the send on the issue's page, where they
			// started it.
			HeaderWidgets(halogenwidgets.New(widgets.IssueReach{}).On(halogenwidgets.PageView).Eager().Live[models.Issue]()),
		Deliveries(),
		Staff(posts).NavigationIcon(schema.IconUsers).NavigationGroup(deskAdministration),
	}
}

// Halogen matches a browser's vi-VN to the vi messages.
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
