package posts

import (
	"fmt"
	"html"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

const block = "/admin/forge/posts/fields/content/blocks/meetup-card"

func TestACardIsInsertedThroughItsFormWhichTheServerValidates(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := tests.As(t, client, models.RoleAuthor).WithHeader("Accept", "application/json")
	next := models.Meetup{Title: "Rust Hanoi", StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	past := models.Meetup{Title: "Rust Da Nang", StartsAt: time.Now().Add(-7 * 24 * time.Hour)}
	for _, meetup := range []*models.Meetup{&next, &past} {
		if err := model.Create(ctx, meetup); err != nil {
			t.Fatal(err)
		}
	}

	form := author.Get(block).AssertOK().JSON[struct {
		Heading string `json:"heading"`
		Form    struct {
			Components []struct {
				Name     string                `json:"name"`
				Required bool                  `json:"required"`
				Options  []schema.SelectOption `json:"options"`
			} `json:"components"`
		} `json:"form"`
	}]()
	if form.Heading != "Meetup card" || len(form.Form.Components) != 1 {
		t.Fatalf("the card's modal is %+v", form)
	}
	selected := form.Form.Components[0]
	offers := func(meetup models.Meetup) bool {
		for _, option := range selected.Options {
			if option == (schema.SelectOption{Value: strconv.FormatInt(meetup.ID, 10), Label: meetup.Title}) {
				return true
			}
		}
		return false
	}
	if selected.Name != "meetup_id" || !selected.Required || !offers(next) || offers(past) {
		t.Errorf("a card doesn't invite to the meetups to come alone: %+v", selected)
	}

	author.PostJSON(block, map[string]any{"meetup_id": past.ID}).AssertUnprocessable().AssertInvalid("meetup_id")
	card := author.PostJSON(block, map[string]any{"meetup_id": next.ID}).AssertOK().
		AssertJSONPath("config", map[string]any{"meetup_id": next.ID}).
		JSON[schema.RichEditorBlockPreview]()
	if !strings.Contains(card.Preview, "<h3>Rust Hanoi</h3>") || !strings.Contains(card.Preview, "Online") {
		t.Errorf("the card's preview is %s", card.Preview)
	}

	// A block that the editor doesn't declare has no form.
	author.Get("/admin/forge/posts/fields/content/blocks/poll").AssertNotFound()
}

func TestASavedCardKeepsItsPreviewOnceItsMeetupStartsIsCalledOffOrIsDeleted(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := tests.As(t, client, models.RoleAuthor).WithHeader("Accept", "application/json")
	meetup := models.Meetup{Title: "Rust Hanoi", StartsAt: time.Now().Add(-24 * time.Hour)}
	if err := model.Create(ctx, &meetup); err != nil {
		t.Fatal(err)
	}
	stored := func() string {
		return author.PostJSON(block+"/preview", map[string]any{"meetup_id": meetup.ID}).AssertOK().
			AssertJSONPath("config", map[string]any{"meetup_id": meetup.ID}).
			JSON[schema.RichEditorBlockPreview]().Preview
	}

	author.PostJSON(block, map[string]any{"meetup_id": meetup.ID}).AssertUnprocessable()
	if started := stored(); !strings.Contains(started, "<h3>Rust Hanoi</h3>") {
		t.Errorf("a card that the content holds isn't previewed once its meetup starts: %s", started)
	}

	if err := model.Update(ctx, &meetup, map[string]any{"cancelled_at": time.Now()}); err != nil {
		t.Fatal(err)
	}
	if cancelled := stored(); !strings.Contains(cancelled, "Called off") {
		t.Errorf("a called-off meetup's card is %s", cancelled)
	}

	if err := model.Delete(ctx, &meetup); err != nil {
		t.Fatal(err)
	}
	if deleted := stored(); deleted != "" {
		t.Errorf("a deleted meetup's card is %s, where the website renders nothing", deleted)
	}

	author.PostJSON(block+"/preview", map[string]any{"meetup_id": "soon"}).AssertUnprocessable()
	author.PostJSON("/admin/forge/posts/fields/content/blocks/poll/preview", map[string]any{}).AssertNotFound()
}

func TestTheWebsitesPreviewShowsThePostAsItsEditorDoes(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := tests.As(t, client, models.RoleAuthor)
	editor := tests.Staff(t, ctx, models.RoleEditor)
	meetup := models.Meetup{Title: "Rust Hanoi", StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	if err := model.Create(ctx, &meetup); err != nil {
		t.Fatal(err)
	}
	card := fmt.Sprintf(`<div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:%d}"></div>`, meetup.ID)
	mention := fmt.Sprintf(`<span data-type="mention" data-id="%d" data-label="%s" data-mention-suggestion-char="@">@%[2]s</span>`, editor.ID, editor.Name)
	author.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{
		"title":   "Rust Hanoi returns",
		"content": "<h2>See you there</h2>" + card + "<p>" + mention + ", can you check the date?</p>",
	}).AssertFound()
	post := titled(t, ctx, "Rust Hanoi returns")

	// What the editor shows: the stored content, with the card as the server
	// previews it.
	preview := author.PostJSON(block, map[string]any{"meetup_id": meetup.ID}).AssertOK().JSON[schema.RichEditorBlockPreview]().Preview
	if !strings.Contains(*post.Content, card) {
		t.Fatalf("the post stores %s", *post.Content)
	}
	shown := strings.Replace(*post.Content, card, preview, 1)

	link := author.Get("/admin/forge/posts/" + strconv.FormatInt(post.ID, 10) + "/edit").AssertOK().Prop[string]("actionStates.preview.url")
	if !strings.Contains(link, "signature=") || !strings.Contains(link, "expires=") {
		t.Fatalf("Preview opens %s", link)
	}
	guest := client.NewBrowser()
	guest.Get(link).AssertOK().AssertSee(shown).AssertSee("<h1>Rust Hanoi returns</h1>")
	guest.Get(strings.Replace(link, "signature=", "signature=x", 1)).AssertForbidden()
}

func TestTheWebsitesPreviewShowsAPostsPrivateImagesBySignedURLs(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := client.Find[models.Post](5)
	content := `<p>The room:</p><img data-id="posts/hanoi-meetup-room.jpg" alt="The room">`
	if err := model.Update(ctx, &post, map[string]any{"content": content}); err != nil {
		t.Fatal(err)
	}

	link := tests.As(t, client, models.RoleEditor).Get("/admin/forge/posts/5").AssertOK().Prop[string]("actionStates.preview.url")
	guest := client.NewBrowser()
	page := guest.Get(link).AssertOK().Body
	_, source, _ := strings.Cut(page, `alt="The room" src="`)
	source, _, _ = strings.Cut(source, `"`)
	if !strings.Contains(source, "signature=") {
		t.Fatalf("the website shows the private image as %s", page)
	}
	guest.Get(html.UnescapeString(source)).AssertOK()
}

func TestTheViewPageShowsTheCardAsTheWebsiteDoes(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	meetup := models.Meetup{Title: "Rust Hanoi", StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	if err := model.Create(ctx, &meetup); err != nil {
		t.Fatal(err)
	}
	post := client.Find[models.Post](5)
	card := fmt.Sprintf(`<div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:%d}"></div>`, meetup.ID)
	if err := model.Update(ctx, &post, map[string]any{"content": "<p>Join us.</p>" + card + "<p>Bring a laptop.</p>"}); err != nil {
		t.Fatal(err)
	}
	shown := func() string {
		return tests.As(t, client, models.RoleEditor).Get("/admin/forge/posts/5").AssertOK().Prop[string]("record.content")
	}

	article := shown()
	if !strings.HasPrefix(article, `<p>Join us.</p><aside class="meetup-card">`) || !strings.Contains(article, "<h3>Rust Hanoi</h3>") || !strings.Contains(article, "<p>Bring a laptop.</p>") {
		t.Errorf("the article shows as %s", article)
	}

	if err := model.Delete(ctx, &meetup); err != nil {
		t.Fatal(err)
	}
	if article := shown(); article != "<p>Join us.</p><p>Bring a laptop.</p>" {
		t.Errorf("the article without its meetup shows as %s", article)
	}
}

func TestAMentionFindsTheStaffThatTheWriterMaySee(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	mentions := func(role models.Role, search string) []schema.SelectOption {
		return tests.As(t, client, role).GetJSON("/admin/forge/posts/fields/content/mentions?search=" + search).AssertOK().JSON[[]schema.SelectOption]()
	}
	writer := tests.Staff(t, ctx, models.RoleAuthor)
	own := []schema.SelectOption{{Value: strconv.FormatInt(writer.ID, 10), Label: writer.Name}}

	// An editor finds colleagues by name or email, labelled by name.
	if found := mentions(models.RoleEditor, "pham"); !slices.Equal(found, own) {
		t.Errorf("an editor finds %v", found)
	}
	if found := mentions(models.RoleEditor, "author@"); !slices.Equal(found, own) {
		t.Errorf("an editor finds %v by email", found)
	}

	// A writer reaches only their own staff record, and a moderator has no staff list.
	if found := mentions(models.RoleAuthor, "linh"); len(found) != 0 {
		t.Errorf("a writer finds %v", found)
	}
	if found := mentions(models.RoleAuthor, "pham"); !slices.Equal(found, own) {
		t.Errorf("a writer finds %v of themselves", found)
	}
	tests.As(t, client, models.RoleModerator).GetJSON("/admin/forge/posts/fields/content/mentions?search=an").AssertForbidden()
}

func TestAnAIClientsCardShowsTheArticleAsTheViewPageDoes(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := client.Find[models.Post](5)
	if err := model.Update(ctx, &post, map[string]any{"content": `<p class="lead">Join us.</p>`}); err != nil {
		t.Fatal(err)
	}
	editor := tests.Staff(t, ctx, models.RoleEditor)
	agent := halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", editor).Capabilities(map[string]any{
		"extensions": map[string]any{"io.modelcontextprotocol/ui": map[string]any{"mimeTypes": []string{"text/html;profile=mcp-app"}}},
	})

	card := agent.Tool("show-screen", map[string]any{
		"title": "The post", "parts": []any{map[string]any{"type": "record", "resource": "posts", "key": post.ID}},
	}).AssertOK().Structured[struct {
		Parts []struct {
			Record struct {
				Attributes map[string]any `json:"attributes"`
			} `json:"record"`
		} `json:"parts"`
	}]()
	if article := card.Parts[0].Record.Attributes["content"]; article != "<p>Join us.</p>" {
		t.Errorf("the card shows the article as %v", article)
	}
}
