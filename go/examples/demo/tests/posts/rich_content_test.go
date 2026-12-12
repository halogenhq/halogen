package posts

import (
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
	author := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author").WithHeader("Accept", "application/json")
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
	author := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author").WithHeader("Accept", "application/json")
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

func TestAMentionFindsTheStaffThatTheWriterMaySee(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	as := halogentest.ActAsFirst[models.User](t, ctx, "role")
	mentions := func(role, search string) []schema.SelectOption {
		return as(client.Client.NewBrowser(), role).GetJSON("/admin/forge/posts/fields/content/mentions?search=" + search).AssertOK().JSON[[]schema.SelectOption]()
	}
	writer, err := model.Query[models.User]().WhereEq("email", "author@example.com").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	own := []schema.SelectOption{{Value: strconv.FormatInt(writer.ID, 10), Label: writer.Name}}

	// An editor finds colleagues by name or email, labelled by name.
	if found := mentions("editor", "pham"); !slices.Equal(found, own) {
		t.Errorf("an editor finds %v", found)
	}
	if found := mentions("editor", "author@"); !slices.Equal(found, own) {
		t.Errorf("an editor finds %v by email", found)
	}

	// A writer reaches only their own staff record, and a moderator has no staff list.
	if found := mentions("author", "linh"); len(found) != 0 {
		t.Errorf("a writer finds %v", found)
	}
	if found := mentions("author", "pham"); !slices.Equal(found, own) {
		t.Errorf("a writer finds %v of themselves", found)
	}
	as(client.Client.NewBrowser(), "moderator").GetJSON("/admin/forge/posts/fields/content/mentions?search=an").AssertForbidden()
}
