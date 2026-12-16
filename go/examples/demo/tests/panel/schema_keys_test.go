package panel

import (
	"encoding/json/v2"
	"fmt"
	"net/http"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"demo/models"
	"demo/tests"
)

// The schemas that the browser keeps, by their keys.
type keptSchemas map[string]string

// Read fails t when page's schema differs from another that its key stands for. It returns the key, or none for a page
// that the member may not open.
func (k keptSchemas) read(t *testing.T, browser *webtest.Client, url, member string) string {
	t.Helper()
	page := browser.Get(url)
	if page.Status != http.StatusOK {
		return ""
	}
	_, keys := onceProps(t, page)
	key := keys["resource"]
	if key == "" {
		t.Fatalf("%s: the browser doesn't keep the schema of %s", member, url)
	}
	read, err := json.Marshal(page.Prop[map[string]any]("resource"), json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	if kept, ok := k[key]; ok && kept != string(read) {
		t.Errorf("%s: %s stands for two schemas at %s:\n%s\n%s", member, key, url, kept, read)
	}
	k[key] = string(read)

	return key
}

func (k keptSchemas) of(resource string) int {
	count := 0
	for key := range k {
		if strings.HasPrefix(key, "halogen.schema."+resource+".") {
			count++
		}
	}

	return count
}

// A shared key would show one member another's schema.
func TestTwoSchemasThatDifferNeverShareAKey(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	posts, err := model.Query[models.Post]().OrderBy("id").Limit(3).Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	issues, err := model.Query[models.Issue]().OrderBy("id").Limit(3).Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	pages := []string{"/write/forge/drafts", "/write/forge/drafts/create", "/admin/anvil/posts"}
	for _, resource := range []string{"posts", "comments", "categories", "tags", "meetups", "venues", "subscribers", "issues", "staff"} {
		pages = append(pages, "/admin/forge/"+resource, "/admin/forge/"+resource+"/create")
	}
	for _, post := range posts {
		pages = append(pages, fmt.Sprintf("/admin/forge/posts/%d", post.ID), fmt.Sprintf("/admin/forge/posts/%d/edit", post.ID))
	}
	// A sent issue's form is locked.
	for _, issue := range issues {
		pages = append(pages, fmt.Sprintf("/admin/forge/issues/%d/edit", issue.ID))
	}

	kept := keptSchemas{}
	for _, role := range []models.Role{models.RoleAdmin, models.RoleEditor, models.RoleAuthor, models.RoleContributor, models.RoleModerator, models.RoleViewer} {
		for _, locale := range []string{"en", "vi"} {
			staff := tests.Staff(t, ctx, role)
			if err := model.Update(ctx, staff, db.Values{"locale": locale, "portal_locale": locale}); err != nil {
				t.Fatal(err)
			}
			browser := tests.AsUser(client, tests.Staff(t, ctx, role)).WithoutRedirects()
			member := fmt.Sprintf("%s in %s", role, locale)
			for _, url := range pages {
				kept.read(t, browser, url, member)
			}
			if first, second := kept.read(t, browser, "/admin/forge/posts", member), kept.read(t, browser, "/admin/forge/posts", member); first == "" || first != second {
				t.Errorf("%s: the posts' schema is kept under %q, then under %q", member, first, second)
			}
		}
	}
	// An admin's posts show their fee, an editor's don't, and each language words its own.
	if posts := kept.of("posts"); posts < 4 {
		t.Errorf("the posts have %d schemas over the roles and the languages", posts)
	}
}
