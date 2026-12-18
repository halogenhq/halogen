// Package admin is Shop's admin panel, where its team takes and ships the
// orders, looks after the customers and keeps the catalog.
package admin

//#region panels/index/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/savedviews"
	"halogenhq.dev/halogen/schema"

	"shop/admin/plugins"
	"shop/models"
	"shop/policies"
)

// panels declares what this package's panel shows its users.
var panels = halogen.For[models.User]()

type (
	// Resource is a resource of the records M in this package's panel.
	Resource[M any] = halogen.Resource[M, models.User]
	// Policy is what the panel's users may do with the records M.
	Policy[M any] = halogen.Policy[M, models.User]
)

// Panel returns the admin panel at /admin, which the whole team enters: its
// home is how the shop did over the last month, with the orders and the
// customers under Sales, the catalog's products, categories and tags under
// Catalog, the orders' lines, which the team reaches under their order, and
// the store's settings, which an admin changes. It wears the shop's logo,
// favicon and blue from the public directory. A member resets a forgotten
// password from the login page, keeps their name and password on their
// profile, where they turn on a second factor, codes from an authenticator
// app with recovery codes, codes by email or a passkey, and finds what waits
// for them, such as a product that runs low, behind the bell. Its pickers
// leave out the seconds, since orders are placed and shipped to the minute.
// Their AI clients read the shop through its MCP server, with a token from
// the profile or their consent.
// The Stock alerts plugin tells the admins at the end of the sidebar how
// many products run low, and downloads their list.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		BrandName("Shop").
		Renderer(react.New()).
		BrandLogo("/logo.svg").
		DarkModeBrandLogo("/logo-dark.svg").
		BrandLogoHeight("1.75rem").
		Favicon("/favicon.svg").
		NavigationGroups(
			navigation.NewGroup(sales).Icon(schema.IconShoppingCart),
			navigation.NewGroup(catalog).Icon(schema.IconStore),
		).
		PasswordReset().
		Profile(ProfilePage()).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
			App(accounts.NewAppAuthentication().Recoverable()).
			Email(accounts.NewEmailAuthentication()).
			Passkeys(accounts.NewPasskeyAuthentication())).
		FormDefaults(halogen.NewFormDefaults().WithoutSeconds()).
		//#region forms/translatable-fields/panel
		// The store sells in English and Vietnamese, whatever language the team reads.
		ContentLocale("en", "English").
		ContentLocale("vi", "Vietnamese").
		TranslationDriver(translations{}).
		//#endregion forms/translatable-fields/panel
		DatabaseNotifications(Notifications).
		SavedViews(savedviews.New("saved_views")).
		AccessTokens(AccessTokens).
		OAuth(OAuth).
		MCP(mcp.New()).
		// The team asks about the orders and the catalog in its own words, from
		// every page, once the environment names a provider.
		Conversations(Conversations).
		Screens(Screens).
		Assistant(assistant.New()).
		Dashboards(ShopDashboard()).
		Resources(Orders(), Customers(), Products(), Categories(), OrderItems(), Tags()).
		Pages(SettingsPage().Cluster(halogen.NewCluster("Store").NavigationIcon(schema.IconSettings))).
		Plugins(plugins.New())
}

//#endregion panels/index/1
