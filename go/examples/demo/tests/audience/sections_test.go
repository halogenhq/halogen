package audience

import (
	"maps"
	"net/url"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func issue(sections ...any) map[string]any {
	return map[string]any{"number": 999, "subject": "Rust in production", "status": "draft", "track_opens": false, "sections": sections}
}

func story(title string) map[string]any {
	return map[string]any{"type": "story", "data": map[string]any{"title": title, "summary": "How a team shipped it.", "url": "https://forge.test/rust"}}
}

func sponsor(name string) map[string]any {
	return map[string]any{"type": "sponsor", "data": map[string]any{"name": name, "url": "https://sponsor.test", "blurb": "Hosting for Rust."}}
}

func errorNames(t *testing.T, response *webtest.Response) ([]string, map[string][]string) {
	t.Helper()
	response.AssertUnprocessable()
	errors := response.JSON[struct {
		Errors map[string][]string `json:"errors"`
	}]().Errors

	return slices.Sorted(maps.Keys(errors)), errors
}

func TestAnIssuesSectionsAreWrittenInOrderEachBlockWithItsOwnData(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	tests.As(t, client, models.RoleEditor).WithoutRedirects().PostJSON("/admin/forge/issues", issue(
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
	invalid := tests.As(t, client, models.RoleEditor).PostJSON("/admin/forge/issues", issue(
		story("Rust in practice"),
		map[string]any{"type": "story", "data": map[string]any{"title": "", "summary": "Why.", "url": "not a link"}},
		map[string]any{"type": "poll", "data": map[string]any{}},
	))
	names, errors := errorNames(t, invalid)
	if !slices.Equal(names, []string{"sections.1.data.title", "sections.1.data.url", "sections.2"}) {
		t.Errorf("the errors name %v", names)
	}
	if got := errors["sections.1.data.title"]; !slices.Equal(got, []string{"Trường tiêu đề là bắt buộc."}) {
		t.Errorf("the second story's title fails %v", got)
	}

	// An issue pays for itself with one sponsor at most.
	names, errors = errorNames(t, tests.As(t, client, models.RoleEditor).PostJSON("/admin/forge/issues", issue(sponsor("Forge Cloud"), story("Rust"), sponsor("Anvil Hosting"))))
	if !slices.Equal(names, []string{"sections"}) {
		t.Errorf("a second sponsor fails %v: %v", names, errors)
	}
	if count, err := model.Query[models.Issue]().WhereEq("number", 999).Count(ctx); err != nil || count != 0 {
		t.Errorf("an invalid issue was written (%d, %v)", count, err)
	}
}

func TestAnIssueCarriesOneSponsorAtMostWithItsLogo(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer := tests.As(t, client, models.RoleEditor)
	sponsored := func(logo any) map[string]any {
		block := sponsor("Ferris Hosting")
		block["data"].(map[string]any)["logo"] = logo
		return block
	}

	names, errors := errorNames(t, writer.PostJSON("/admin/forge/issues", issue(sponsored(nil), sponsored(nil))))
	if !slices.Equal(names, []string{"sections"}) || !slices.Equal(errors["sections"], []string{"Trường các mục chỉ chứa tối đa 1 khối Nhà tài trợ."}) {
		t.Errorf("two sponsors fail %v", errors)
	}

	logo := writer.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads?"+url.Values{"resource": {"issues"}, "field": {"sections.sponsor.logo"}}.Encode(), nil, webtest.FakeImage("file", "ferris.png", 120, 40)).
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

func TestAStoryFillsInFromThePostItPicks(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	staff := tests.Staff(t, ctx, models.RoleEditor)
	post := models.Post{
		PublicationID: tests.Forge(t, ctx).ID, UserID: staff.ID, Title: "Async Rust in production", Slug: "async-rust-in-production",
		Excerpt: new("What a year of Tokio taught one team."), CanonicalURL: new("https://partners.example/async-rust"),
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	anvil, err := model.Query[models.Publication]().WhereEq("slug", "anvil").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	theirs := models.Post{PublicationID: anvil.ID, UserID: staff.ID, Title: "The Anvil's lead", Slug: "the-anvils-lead"}
	if err := model.Create(ctx, &theirs); err != nil {
		t.Fatal(err)
	}
	before, err := model.Query[models.Issue]().Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	draft := func() *halogentest.FormState {
		return halogentest.ResourceAt("/admin/forge/issues").FormState(issue(
			map[string]any{"type": "heading", "data": map[string]any{"content": "This week"}},
			map[string]any{"type": "story", "data": map[string]any{"post_id": nil, "title": "", "summary": "", "url": ""}},
		))
	}

	draft().Set("sections.1.data.post_id", post.ID).Send(t, editor).
		AssertSet("sections.1.data.title", "Async Rust in production").
		AssertSet("sections.1.data.summary", "What a year of Tokio taught one team.").
		AssertSet("sections.1.data.url", "https://partners.example/async-rust")
	if after, err := model.Query[models.Issue]().Count(ctx); err != nil || after != before {
		t.Errorf("a live change wrote an issue: %d then %d, %v", before, after, err)
	}

	// Another title's post fills nothing, and a path that names no live
	// field of the item finds none.
	if patch := draft().Set("sections.1.data.post_id", theirs.ID).Send(t, editor).Patch(); len(patch.State) != 0 {
		t.Errorf("another title's post fills %v", patch.State)
	}
	draft().Set("sections.0.data.post_id", post.ID).Send(t, editor).Response.AssertNotFound()
	draft().Set("sections.1.data.title", "Async Rust").Send(t, editor).Response.AssertNotFound()
}
