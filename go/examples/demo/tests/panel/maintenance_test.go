package panel

import (
	"regexp"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"demo/models"
	"demo/tests"
)

// Maintenance mode, which a deploy turns on around a release's migrations:
// halogen:down answers the panel's requests with its maintenance page until
// halogen:up, the secret's URL lets the person who checks the release in, and
// the readiness route and the servers of programs hold traffic back.

func withSharedCache(t *testing.T) *laraveltest.Client {
	t.Helper()

	return tests.New(t, laraveltest.Env(map[string]string{"CACHE_STORE": "database"}))
}

func TestADeployHoldsThePanelInMaintenanceUntilItIsUp(t *testing.T) {
	client := withSharedCache(t)
	author := client.Client.NewBrowser().WithoutRedirects()
	author.PostJSON("/admin/login", map[string]string{"email": "author@example.com", "password": "password"}).AssertRedirect("/admin")
	client.Command("halogen:down --secret=deploy-4f1c --retry=60 --refresh=15").
		AssertSuccessful().
		AssertOutputContains("/admin/deploy-4f1c")

	// The release's migration has the users' table, while the cache and the sessions answer.
	rename := func(from, to string) {
		t.Helper()
		if _, err := db.Exec(client.Context(), "ALTER TABLE "+from+" RENAME TO "+to); err != nil {
			t.Fatal(err)
		}
	}
	rename("users", "users_migrating")
	author.Get("/admin/forge").
		AssertServiceUnavailable().
		AssertHeader("Retry-After", "60").
		AssertHeader("Refresh", "15").
		AssertInertia("Halogen/Error").
		AssertProp("error.status", 503).
		AssertProp("auth.user", nil)
	author.GetJSON("/admin/forge/posts").
		AssertServiceUnavailable().
		AssertHeader("Retry-After", "60").
		AssertJSONPath("message", "Temporarily unavailable")
	rename("users_migrating", "users")

	// A save gets the page rather than a 419 or the login page.
	author.PostJSON("/admin/logout", nil).AssertServiceUnavailable()
	for _, path := range []string{"/admin/ready", "/admin/forge/api/posts"} {
		client.Client.NewBrowser().Get(path).AssertServiceUnavailable().AssertHeader("Retry-After", "60")
	}
	client.Client.NewBrowser().PostJSON("/admin/mcp", map[string]any{}).AssertServiceUnavailable()

	author.Get("/admin/deploy-0000").AssertServiceUnavailable()
	author.Get("/admin/deploy-4f1c").AssertRedirect("/admin")
	author.Get("/admin/forge").AssertOK()
	// Another secret stops the browsers that the first one let in.
	client.Command("halogen:down --secret=deploy-9a2e").AssertSuccessful()
	author.Get("/admin/forge").AssertServiceUnavailable()
	author.Get("/admin/deploy-9a2e").AssertRedirect("/admin")
	author.Get("/admin/forge").AssertOK()

	client.Command("halogen:up").AssertSuccessful()
	tests.As(t, client, models.RoleAuthor).Get("/admin/forge").AssertOK()
	client.Get("/admin/ready").AssertNoContent()
}

func TestTheSecretsCookieLastsTwelveHours(t *testing.T) {
	client := withSharedCache(t)
	down := client.Command("halogen:down --with-secret").AssertSuccessful()
	found := regexp.MustCompile("`(/admin/[A-Za-z0-9]{32})`").FindStringSubmatch(down.Stdout)
	if found == nil {
		t.Fatalf("the command prints no secret: %s", down.Stdout)
	}
	guest := client.Client.NewBrowser().WithoutRedirects()
	guest.Get(found[1]).AssertRedirect("/admin")
	guest.Get("/admin/login").AssertOK()
	client.Travel(13 * time.Hour)
	guest.Get("/admin/login").AssertServiceUnavailable()
}

func TestTheMaintenanceCommandRefusesWhatCantWork(t *testing.T) {
	client := withSharedCache(t)
	client.Command("halogen:down --with-secret --secret=deploy-4f1c").AssertExitCode(2).AssertErrorOutputContains("--secret")
	client.Command("halogen:down --secret=a/b").AssertExitCode(1).AssertErrorOutputContains("letters, digits")
	memory := tests.New(t, laraveltest.Env(map[string]string{"CACHE_STORE": "memory"}))
	memory.Command("halogen:down").AssertExitCode(1).AssertErrorOutputContains("`memory`")
	memory.Get("/admin/login").AssertOK()
}
