package tenancy

import (
	"slices"
	"strconv"
	"testing"

	"go.laravel.com/model"
	dbschema "go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// An editor of The Forge reaches nothing of The Anvil's through any request
// of the staff's panel, for each of the records that a title owns: its
// posts, sections, tags, newsletter issues and readers, and the comments on
// its posts. A create under The Forge saves a record of The Forge, whatever
// title the request names, and refuses a section, a parent section, a post
// or an issue's story of The Anvil.

func TestTheAnvilsPostsStayOutOfTheForgesReach(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil, editor := title(t, ctx, "forge"), title(t, ctx, "anvil"), tests.Staff(t, ctx, models.RoleEditor)
	post := create(t, ctx, &models.Post{PublicationID: anvil.ID, UserID: editor.ID, Title: "Rust on the RP2350", Slug: "rust-on-the-rp2350"})
	section := create(t, ctx, &models.Category{PublicationID: anvil.ID, Name: "Microcontrollers", Slug: "microcontrollers"})

	halogentest.AssertTenantIsolation(t, client, "admin", admin.Posts(admin.Comments(), admin.Tags()), editor, forge, post)
	halogentest.AssertTenantOwns(t, client, "admin", admin.Posts(admin.Comments(), admin.Tags()), editor, forge,
		map[string]any{"title": "Async closures in practice", "publication_id": anvil.ID},
		map[string]any{"title": "Embassy on the RP2350", "category_id": section.ID},
	)
}

func TestTheAnvilsSectionsStayOutOfTheForgesReach(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil, editor := title(t, ctx, "forge"), title(t, ctx, "anvil"), tests.Staff(t, ctx, models.RoleEditor)
	section := create(t, ctx, &models.Category{PublicationID: anvil.ID, Name: "Microcontrollers", Slug: "microcontrollers"})

	halogentest.AssertTenantIsolation(t, client, "admin", admin.Categories(), editor, forge, section)
	halogentest.AssertTenantOwns(t, client, "admin", admin.Categories(), editor, forge,
		map[string]any{"name": "Compilers", "slug": "compilers", "publication_id": anvil.ID},
		map[string]any{"name": "Boards", "slug": "boards", "parent_id": section.ID},
	)
}

func TestTheAnvilsTagsStayOutOfTheForgesReach(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil, editor := title(t, ctx, "forge"), title(t, ctx, "anvil"), tests.Staff(t, ctx, models.RoleEditor)
	tag := create(t, ctx, &models.Tag{PublicationID: anvil.ID, Name: "Soldering", Handle: "soldering"})

	halogentest.AssertTenantIsolation(t, client, "admin", admin.Tags(), editor, forge, tag)
	halogentest.AssertTenantOwns(t, client, "admin", admin.Tags(), editor, forge,
		map[string]any{"name": "Lifetimes", "handle": "lifetimes", "publication_id": anvil.ID},
	)
}

func TestAnIndexOverEveryTitleTellsNothingOfTheAnvilsTag(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil := title(t, ctx, "forge"), title(t, ctx, "anvil")
	if _, err := model.Query[models.Tag]().Delete(ctx); err != nil {
		t.Fatal(err)
	}
	create(t, ctx, &models.Tag{PublicationID: anvil.ID, Name: "Soldering", Handle: "soldering"})
	own := create(t, ctx, &models.Tag{PublicationID: forge.ID, Name: "Lifetimes", Handle: "lifetimes"})
	if err := dbschema.Alter(ctx, "post_tags", func(table *dbschema.Blueprint) { table.Unique("handle") }); err != nil {
		t.Fatal(err)
	}
	editor := tests.AsUser(client, tests.Hire(t, ctx, models.RoleEditor, "lan@example.com"))
	list, theirs := "/admin/forge/tags", map[string]any{"name": "Boards", "handle": "soldering"}

	for _, send := range []func(*webtest.Client) *webtest.Response{
		func(browser *webtest.Client) *webtest.Response { return browser.PostJSON(list, theirs) },
		func(browser *webtest.Client) *webtest.Response {
			return browser.WithHeader("If-Match", "*").PatchJSON(list+"/"+strconv.FormatInt(own.ID, 10), theirs)
		},
	} {
		send(editor.From(list).WithoutRedirects()).AssertFound()
		halogentest.AssertNotified(t, editor.Get(list).AssertOK(), schema.StatusDanger, "These values can't be saved")
	}
	if handles, err := model.Query[models.Tag]().OrderBy("id").Pluck[string](ctx, "handle"); err != nil || !slices.Equal(handles, []string{"soldering", "lifetimes"}) {
		t.Errorf("after the refused saves, the handles are %v, %v", handles, err)
	}
}

func TestTheAnvilsIssuesStayOutOfTheForgesReach(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil, editor := title(t, ctx, "forge"), title(t, ctx, "anvil"), tests.Staff(t, ctx, models.RoleEditor)
	issue := create(t, ctx, &models.Issue{PublicationID: anvil.ID, Number: 7, Subject: "Boards of the month"})
	ours := create(t, ctx, &models.Post{PublicationID: forge.ID, UserID: editor.ID, Title: "Rust on the Pico", Slug: "rust-on-the-pico"})
	theirs := create(t, ctx, &models.Post{PublicationID: anvil.ID, UserID: editor.ID, Title: "Rust on the RP2350", Slug: "rust-on-the-rp2350"})
	story := func(post *models.Post) []any {
		return []any{map[string]any{"type": models.IssueSectionStory, "data": map[string]any{
			"post_id": post.ID, "title": post.Title, "summary": "Two cores, and a driver for each.",
			"url": "https://theforge.example/posts/" + post.Slug,
		}}}
	}

	halogentest.AssertTenantIsolation(t, client, "admin", admin.Issues(), editor, forge, issue)
	halogentest.AssertTenantOwns(t, client, "admin", admin.Issues(), editor, forge,
		map[string]any{"number": 7, "subject": "Rust 1.92 lands", "status": models.IssueStatusDraft, "publication_id": anvil.ID, "sections": story(ours)},
		map[string]any{"number": 8, "subject": "Rust 1.93 lands", "status": models.IssueStatusDraft, "sections": story(theirs)},
	)
	saved, err := model.Query[models.Issue]().WhereEq("publication_id", forge.ID).WhereEq("number", 7).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	browser := tests.As(t, client, models.RoleEditor)
	options := []map[string]string{{"value": strconv.FormatInt(ours.ID, 10), "label": ours.Title}}
	browser.GetJSON("/admin/forge/issues/fields/sections.story.post_id/options?search=Rust+on+the+Pico").AssertOK().AssertExactJSON(options)
	browser.GetJSON("/admin/forge/issues/fields/sections.story.post_id/options?search=RP2350").AssertOK().AssertExactJSON([]any{})
	browser.Get("/admin/forge/issues/"+strconv.FormatInt(saved.ID, 10)+"/edit").AssertOK().
		AssertProp("record.sections.0.data.post_id", ours.ID).
		AssertProp("optionLabels", map[string]any{"sections.story.post_id": options})
}

func TestTheAnvilsReadersStayOutOfTheForgesReach(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil, editor := title(t, ctx, "forge"), title(t, ctx, "anvil"), tests.Staff(t, ctx, models.RoleEditor)
	reader := create(t, ctx, &models.Subscriber{PublicationID: anvil.ID, Email: "mai@example.com", FirstName: "Mai"})

	halogentest.AssertTenantIsolation(t, client, "admin", admin.Subscribers(), editor, forge, reader)
	// The list opens on the confirmed readers, and a new reader hasn't
	// confirmed: the kit counts the list without its filters.
	halogentest.AssertTenantOwns(t, client, "admin", admin.Subscribers(), editor, forge,
		map[string]any{"email": "an@example.com", "first_name": "An", "status": models.SubscriberStatusPending, "publication_id": anvil.ID},
	)
}

func TestTheCommentsOnTheAnvilsPostsStayOutOfTheForgesReach(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil, editor := title(t, ctx, "forge"), title(t, ctx, "anvil"), tests.Staff(t, ctx, models.RoleEditor)
	ours := create(t, ctx, &models.Post{PublicationID: forge.ID, UserID: editor.ID, Title: "Async closures in practice", Slug: "async-closures-in-practice"})
	theirs := create(t, ctx, &models.Post{PublicationID: anvil.ID, UserID: editor.ID, Title: "Rust on the RP2350", Slug: "rust-on-the-rp2350"})
	comment := create(t, ctx, &models.Comment{PostID: theirs.ID, AuthorName: "Quang", AuthorEmail: "quang@example.com", Body: "Which board?"})
	commentOn := func(post *models.Post) map[string]any {
		return map[string]any{"post_id": post.ID, "author_name": "Hoa", "author_email": "hoa@example.com", "body": "Which probe do you flash it with?", "status": models.CommentStatusPending}
	}

	halogentest.AssertTenantIsolation(t, client, "admin", admin.Comments(), editor, forge, comment)
	// A comment's title is its post's, so a comment on The Forge's own post
	// is the create that must save.
	halogentest.AssertTenantOwns(t, client, "admin", admin.Comments(), editor, forge, commentOn(ours), commentOn(theirs))
}
