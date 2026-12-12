// Package admin is The Forge's admin panel, where the magazine's staff run
// its titles: the newsroom's posts, sections and tags, the meetups and their
// venues, the newsletter's readers and issues, and the staff, as far as
// Halogen's Go edition declares them. The coverage map in the module's README
// names what the Rust edition's panel has that this one doesn't yet, with the
// task that brings it.
package admin

import (
	_ "embed"

	"go.laravel.com/web"
	"golang.org/x/text/language"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"demo/models"
	"demo/policies"
)

// vi is the Vietnamese message of each of Halogen's, the same file as the
// Rust edition's resources/lang/halogen/vi.json.
//
//go:embed lang/halogen/vi.json
var vi []byte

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
// forgotten password from the login page, by a link mailed to them.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		DatabaseTransactions().
		PasswordReset().
		FormDefaults(halogen.NewFormDefaults().WithoutSeconds()).
		UserNameFunc(func(u *models.User) string { return u.Name + " (" + u.Role.Label() + ")" }).
		Tenant[models.Publication]().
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
		Translations("vi", vi).
		LocaleFunc(locale).
		UnsavedChangesAlerts().
		NavigationGroups(desks()...).
		NavigationItems(sidebarItems()...).
		UserMenuItems(userMenuLinks()...).
		DatabaseNotifications(Notifications).
		Broadcasting().
		Resources(newsroom()...).
		Pages(SettingsPage()).
		Profile(ProfilePage())
}

// newsroom returns the panel's resources in the sidebar's order, each at its
// desk: the posts first in the Newsroom, with the categories that file them
// under their item, the tags, which lead the sidebar, the meetups and their
// venues at Events, the subscribers and the newsletter's issues at Audience,
// and the staff in Administration.
func newsroom() []halogen.AnyResource {
	posts := Posts().NavigationIcon("newspaper").NavigationGroup(deskNewsroom).NavigationSort(1)

	return []halogen.AnyResource{
		posts,
		Categories().NavigationIcon("folder").NavigationGroup(deskNewsroom).NavigationSort(3).NavigationParentItem(posts),
		Tags().NavigationIcon("tags"),
		Meetups().NavigationIcon("calendar-days").NavigationGroup(deskEvents).NavigationSort(1),
		Venues().NavigationIcon("map-pin").NavigationGroup(deskEvents).NavigationSort(2),
		Subscribers().NavigationIcon("mail").NavigationGroup(deskAudience).NavigationSort(1),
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
