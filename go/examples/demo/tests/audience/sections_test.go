package audience

import (
	"context"
	"maps"
	"net/url"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// issue returns the input of issue 999 with sections.
func issue(sections ...any) map[string]any {
	return map[string]any{"number": 999, "subject": "Rust in production", "status": "draft", "track_opens": false, "sections": sections}
}

func story(title string) map[string]any {
	return map[string]any{"type": "story", "data": map[string]any{"title": title, "summary": "How a team shipped it.", "url": "https://forge.test/rust"}}
}

func sponsor(name string) map[string]any {
	return map[string]any{"type": "sponsor", "data": map[string]any{"name": name, "url": "https://sponsor.test", "blurb": "Hosting for Rust."}}
}

// errorNames returns the fields of a 422's errors, sorted, and their
// messages.
func errorNames(t *testing.T, response *webtest.Response) ([]string, map[string][]string) {
	t.Helper()
	response.AssertUnprocessable()
	errors := response.JSON[struct {
		Errors map[string][]string `json:"errors"`
	}]().Errors

	return slices.Sorted(maps.Keys(errors)), errors
}

func editor(t *testing.T, client *laraveltest.Client) *webtest.Client {
	return halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")
}

func TestAnIssuesSectionsAreWrittenInOrderEachBlockWithItsOwnData(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor(t, client).WithoutRedirects().PostJSON("/admin/forge/issues", issue(
		map[string]any{"type": "heading", "data": map[string]any{"content": "This week"}},
		story("Rust in practice"),
		sponsor("Forge Cloud"),
	)).AssertFound()
	saved, err := model.Query[models.Issue]().WhereEq("number", 999).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	var types []string
	for _, section := range saved.Sections.V {
		types = append(types, section.Type)
	}
	if !slices.Equal(types, []string{"heading", "story", "sponsor"}) {
		t.Errorf("the issue's sections are %v", types)
	}
	if data, _ := saved.Sections.V[1].Data.(map[string]any); data["title"] != "Rust in practice" || data["post_id"] != nil {
		t.Errorf("the story holds %v", saved.Sections.V[1].Data)
	}
}

func TestEachBlockIsValidatedByItsOwnFormUnderItsData(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	invalid := editor(t, client).PostJSON("/admin/forge/issues", issue(
		story("Rust in practice"),
		map[string]any{"type": "story", "data": map[string]any{"title": "", "summary": "Why.", "url": "not a link"}},
		map[string]any{"type": "poll", "data": map[string]any{}},
	))
	names, errors := errorNames(t, invalid)
	if !slices.Equal(names, []string{"sections.1.data.title", "sections.1.data.url", "sections.2"}) {
		t.Errorf("the errors name %v", names)
	}
	if got := errors["sections.1.data.title"]; !slices.Equal(got, []string{"The title field is required."}) {
		t.Errorf("the second story's title fails %v", got)
	}

	// An issue pays for itself with one sponsor at most.
	names, errors = errorNames(t, editor(t, client).PostJSON("/admin/forge/issues", issue(sponsor("Forge Cloud"), story("Rust"), sponsor("Anvil Hosting"))))
	if !slices.Equal(names, []string{"sections"}) {
		t.Errorf("a second sponsor fails %v: %v", names, errors)
	}
	if count, err := model.Query[models.Issue]().WhereEq("number", 999).Count(ctx); err != nil || count != 0 {
		t.Errorf("an invalid issue was written (%d, %v)", count, err)
	}
}

func TestTheEditorsWriteTheNewsletterThatTheStaffRead(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	staff := func(role models.Role) *models.User {
		user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return &user
	}
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	number := int32(900)
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Issues(), staff(models.RoleEditor), func(ctx context.Context) (*models.Issue, error) {
		number++
		issue := models.Issue{PublicationID: forge.ID, Number: number, Subject: "Smoke"}
		return &issue, model.Create(ctx, &issue)
	}, staff(models.RoleModerator), staff(models.RoleViewer))
}

func TestAnIssueCarriesOneSponsorAtMostWithItsLogo(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer := editor(t, client)
	sponsored := func(logo any) map[string]any {
		block := sponsor("Ferris Hosting")
		block["data"].(map[string]any)["logo"] = logo
		return block
	}

	names, errors := errorNames(t, writer.PostJSON("/admin/forge/issues", issue(sponsored(nil), sponsored(nil))))
	if !slices.Equal(names, []string{"sections"}) || !slices.Equal(errors["sections"], []string{"The sections field holds at most 1 Sponsor block."}) {
		t.Errorf("two sponsors fail %v", errors)
	}

	logo := writer.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads", url.Values{"resource": {"issues"}, "field": {"sections.sponsor.logo"}}, webtest.FakeImage("file", "ferris.png", 120, 40)).
		AssertOK().
		JSON[map[string]string]()["token"]
	heading := map[string]any{"type": "heading", "data": map[string]any{"content": "This week"}}
	writer.WithoutRedirects().PostJSON("/admin/forge/issues", issue(heading, sponsored(logo))).AssertFound()

	saved, err := model.Query[models.Issue]().WhereEq("number", 999).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	data, _ := saved.Sections.V[1].Data.(map[string]any)
	path, _ := data["logo"].(string)
	if !strings.HasPrefix(path, "sponsors/") || !strings.HasSuffix(path, ".png") {
		t.Fatalf("the sponsor's logo is %v", data["logo"])
	}
	client.Disk("public").AssertExists(path)
}
