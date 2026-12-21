// Package write is the contributors' portal at /write, beside the staff's
// panel: where the magazine's writers, staff and freelance, pitch and draft
// their posts for the publications they write for, in Vietnamese, and where
// a new freelance writer signs up.
package write

import (
	"context"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/middleware"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/resources"
	"demo/themes/forge"
)

// panels declares what this package's panel shows its users.
var panels = halogen.For[models.User]()

type (
	// Resource is a resource of the records M in this package's panel.
	Resource[M any] = halogen.Resource[M, models.User]
	// Policy is what the panel's users may do with the records M.
	Policy[M any] = halogen.Policy[M, models.User]
)

// Path is where the portal answers, which the staff panel's user menu links
// writers to.
const Path = "/write"

// Panel returns the portal, in Vietnamese, or in English for a writer who
// chooses it in the user menu, which keeps the choice on their account, with
// its own words from the Portal catalog. It has no login page of its own:
// writers log in on the magazine's login page, /login, which links new
// freelance writers to the portal's sign-up, whose own link to log in leads
// back there. A writer works under each publication they write for and
// starts on their drafts, as /write/forge/drafts, and a freelance writer
// whom no editor added to one yet reads that they wait for an editor. The
// portal's few pages fit in a row of the top bar, with the staff's Calendar
// in the portal's words, whose meetups writers pitch around. A writer's AI
// client reads their drafts through the portal's MCP server, with a token
// from their portal profile that the newsroom refuses.
func Panel() *halogen.Panel[models.User] {
	renderer := react.New()
	drafts := Drafts()

	return halogen.NewPanel("write", policies.ViewPortal).
		Path(Path).
		Renderer(renderer).
		Favicon("/favicon.ico").
		// A staff writer works in both panels, and tells the portal by its
		// blue.
		Colors(halogen.NewColors().Primary("#1447e6")).
		WithoutLogin().
		Registration(accounts.NewRegistration(signUpForm, registerContributor)).
		EmailVerification().
		// A writer keeps their byline and their AI access on their portal
		// profile, where a freelance writer deletes their account.
		Profile(ProfilePage()).
		AccountDeletionFor(policies.DeleteOwnPortalAccount).
		OnAccountDeletion(func(ctx context.Context, user *models.User) error { return user.HandOverPosts(ctx) }).
		Tenant[models.Publication]().
		// The portal has no dashboard: a writer comes to write.
		HomeURLFunc(func(ctx context.Context, _ *models.User) (string, error) { return drafts.IndexURL(ctx) }).
		Locale("vi").
		Locales("vi", "en").
		// A tenant is a publication, in English as in Vietnamese.
		Translations("en", resources.OverridesEn).
		Translations("vi", resources.OverridesVi).
		LocaleFunc(locale).
		OnLocaleChanged(saveLocale).
		Catalog(Words).
		Timezone("Asia/Ho_Chi_Minh").
		TopNavigation().
		// Browsers revalidate the portal's pages, and keep no copy of a
		// writer's.
		Middleware(middleware.CacheHeaders{Private: true, NoCache: true}).
		AuthMiddleware(middleware.CacheHeaders{Private: true, NoStore: true}).
		DatabaseTransactions().
		// A writer who lets an AI client such as Claude Code read their
		// drafts, and nothing else of the magazine, connects it to the
		// portal's MCP server with a token from their portal profile. The
		// tokens share the newsroom's table, and each panel accepts its own
		// alone: a staff writer keeps one for each.
		AccessTokens(admin.AccessTokens).
		MCP(mcp.New()).
		Resources(drafts).
		CustomPages(halogen.NewCustomPage(admin.CalendarPage{}).
			Title(Words.Label(PortalMeetupCalendar)).
			NavigationLabel(Words.Label(PortalMeetups)).
			NavigationIcon(schema.IconCalendar).
			NavigationBadgeFunc(admin.WeekBadge(Words.Label(PortalMeetupsThisWeek)))).
		AssetModules(halogen.NewAssetModule(renderer, "/build/halogen-extensions/extensions.js").Pages("Calendar")).
		Theme("/build/halogen/theme.css").
		ThemePreset(forge.Theme())
}

// A writer's own choice, apart from the staff panel's language.
func locale(r *web.Request, user *models.User) (string, error) {
	if user != nil && user.PortalLocale != nil {
		return *user.PortalLocale, nil
	}

	return i18n.ChosenLocale(r), nil
}

func saveLocale(ctx context.Context, user *models.User, locale string) error {
	return model.Update(ctx, user, db.Values{"portal_locale": locale})
}

// Beside the password that the panel asks for.
type byline struct {
	Name  string `json:"name"`
	Email string `json:"email"`
}

func signUpForm(p *byline) *form.Form {
	return form.New(
		form.NewCallout(Words.Label(PortalSignUpHeading)).Description(Words.Label(PortalSignUpNotice)).Status(schema.StatusInfo),
		form.NewTextInput(&p.Name).Label("Họ và tên").Required().MaxLength(255).Autocomplete(schema.AutocompleteName).Autofocus().HelperText(Words.Label(PortalSignUpByline)),
		form.NewTextInput(&p.Email).Label("Địa chỉ email").Email().Required().MaxLength(255).Autocomplete(schema.AutocompleteUsername),
	).Columns(1)
}

// A contributor of no publication, whom an editor adds to the titles they write for. An address opens one account,
// whatever its case.
func registerContributor(ctx context.Context, data byline, password string) (*models.User, error) {
	email := strings.ToLower(strings.TrimSpace(data.Email))
	if err := admin.AvailableAddress(ctx, email); err != nil {
		return nil, err
	}
	digest, err := hash.Make(ctx, password)
	if err != nil {
		return nil, err
	}
	user := &models.User{Name: data.Name, Email: email, Password: digest, Locale: "vi", Role: models.RoleContributor}
	if err := model.Create(ctx, user); err != nil {
		return nil, err
	}

	return user, nil
}
