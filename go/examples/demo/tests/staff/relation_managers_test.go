// Package staff tests the managers under a staff record: a writer's Posts,
// created as theirs and paged without a count, and their Reviews, assigned,
// read in a modal and released. Each keeps to the posts resource's scope
// and policy, and authorizes the staff record as its page does.
package staff

import (
	"context"
	"fmt"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// member returns the seeded staff member who first took role.
func member(t *testing.T, client *laraveltest.Client, role models.Role) *models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return &user
}

// newcomer returns a new staff member of role at The Forge, with no posts.
func newcomer(t *testing.T, client *laraveltest.Client, role models.Role, email string) *models.User {
	t.Helper()
	ctx := client.Context()
	user := models.User{Name: "Minh Le", Email: email, Password: "unused", Role: role, Locale: "en", EmailVerifiedAt: new(time.Now())}
	if err := model.Create(ctx, &user); err != nil {
		t.Fatal(err)
	}
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Attach(ctx, &forge, "users", user.ID); err != nil {
		t.Fatal(err)
	}

	return &user
}

// as returns a browser of its own that sends its requests as user.
func as(client *laraveltest.Client, user *models.User) *webtest.Client {
	return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, user)
	})
}

// draft creates a draft of writer's at The Forge, which reviewer reviews
// unless it's nil.
func draft(t *testing.T, ctx context.Context, writer *models.User, reviewer *models.User, title string) models.Post {
	t.Helper()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post := models.Post{PublicationID: forge.ID, UserID: writer.ID, Title: title, Stage: models.StageDraft}
	if reviewer != nil {
		post.ReviewerID = &reviewer.ID
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	return post
}

// reviewerOf returns the reviewer of the post whose key is id.
func reviewerOf(t *testing.T, ctx context.Context, id int64) *int64 {
	t.Helper()
	post, err := model.Query[models.Post]().WhereEq("id", id).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post.ReviewerID
}

// staffURL returns the page of the staff member user.
func staffURL(user *models.User) string {
	return fmt.Sprintf("/admin/forge/staff/%d", user.ID)
}

func TestAManagersTableLoadsWhenItsTabAsksForIt(t *testing.T) {
	client := tests.New(t)
	author := member(t, client, models.RoleAuthor)
	browser := as(client, author)
	posts := halogentest.NewRelationManager(staffURL(author), "posts")

	// The first response lists the tabs, without their tables.
	page := browser.Get(staffURL(author) + "/edit").AssertOK()
	tabs := page.Prop[[]schema.RelationManagerTab]("relationManagers")
	if len(tabs) != 2 || tabs[0].Name != "posts" || tabs[1].Name != "reviewed_posts" || tabs[1].Label != "Reviews" {
		t.Fatalf("the edit page's tabs are %+v", tabs)
	}
	page.AssertPropMissing(posts.Prop()).AssertPropMissing("relationManager:reviewed_posts")

	// The tab asks for its table alone, which pages without counting.
	table := halogentest.ReadRelationManager(t, posts.Reload(browser), "posts").
		AssertCanSeeRecords(1, 5, 9).
		AssertCanNotSeeRecords(2, 3).
		AssertHeaderActionVisible("create").
		AssertHeaderActionHidden("associate")
	if table.Table.Resource.Slug != "posts" || table.Table.Records.Simple == nil {
		t.Fatalf("the Posts tab's table is %s's, paged as %+v", table.Table.Resource.Slug, table.Table.Records)
	}

	// A link to the open tab sends its table with the page, with its own
	// query string.
	searched := halogentest.ReadRelationManager(t, posts.Search("TypeScript").Page(browser).AssertOK(), "posts").
		AssertCanSeeRecords(5, 17, 29, 41, 53)
	if keys := searched.Keys(); len(keys) != 5 || searched.Table.Query.Search == nil || *searched.Table.Query.Search != "TypeScript" {
		t.Fatalf("the search found %v under %v", keys, searched.Table.Query.Search)
	}
}

func TestAWriterCreatesEditsAndDeletesTheirPosts(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := member(t, client, models.RoleAuthor)
	browser := as(client, author)
	posts := halogentest.NewRelationManager(staffURL(author), "posts")
	events := eventtest.New(client)

	posts.Store(browser.WithoutRedirects(), map[string]any{"title": "From the manager", "stage": "in_review"}).AssertFound()
	halogentest.AssertNotified(t, posts.Page(browser), schema.StatusSuccess, "Created.")
	created, err := model.Query[models.Post]().WhereEq("title", "From the manager").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if created.UserID != author.ID || created.Stage != models.StageInReview {
		t.Fatalf("the manager created %+v", created)
	}
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordCreated) bool { return e.Resource == "posts" })

	modal := posts.Edit(browser, created.ID).AssertOK()
	modal.AssertJSONPath("record.title", "From the manager")
	version := modal.JSON[struct {
		Record struct {
			Version any `json:"version"`
		} `json:"record"`
	}]().Record.Version
	posts.Update(browser.WithoutRedirects(), created.ID, map[string]any{"title": "Renamed", "stage": "draft", "version": version}).AssertFound()
	renamed, err := model.Query[models.Post]().WhereEq("id", created.ID).First(ctx)
	if err != nil || renamed.Title != "Renamed" || renamed.Stage != models.StageDraft {
		t.Fatalf("the save left %+v, %v", renamed, err)
	}

	posts.CallAction(browser.WithoutRedirects(), created.ID, "delete", nil).AssertFound()
	if count, err := model.Query[models.Post]().WhereEq("id", created.ID).Count(ctx); err != nil || count != 0 {
		t.Fatalf("the delete left %d posts, %v", count, err)
	}
}

func TestAPostWrittenUnderAStaffRecordNeverTakesAnotherPostsAddress(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := member(t, client, models.RoleAuthor)
	browser := as(client, author)
	posts := halogentest.NewRelationManager(staffURL(author), "posts")
	draft(t, ctx, author, nil, "Taken")
	refused := `Another post already has the address "taken". Choose another title.`

	posts.Store(browser.WithoutRedirects(), map[string]any{"title": "Taken", "stage": "draft"}).AssertFound()
	halogentest.AssertNotified(t, posts.Page(browser), schema.StatusDanger, refused)
	if taken, err := model.Query[models.Post]().WhereEq("slug", "taken").Count(ctx); err != nil || taken != 1 {
		t.Fatalf("%d posts have the address taken (%v), not the first alone", taken, err)
	}

	kept := draft(t, ctx, author, nil, "Kept")
	version := posts.Edit(browser, kept.ID).AssertOK().JSON[struct {
		Record struct {
			Version any `json:"version"`
		} `json:"record"`
	}]().Record.Version
	posts.Update(browser.WithoutRedirects(), kept.ID, map[string]any{"title": "Taken", "stage": "draft", "version": version}).AssertFound()
	halogentest.AssertNotified(t, posts.Page(browser), schema.StatusDanger, refused)
	if post, err := model.Query[models.Post]().WhereEq("id", kept.ID).First(ctx); err != nil || post.Slug != "kept" {
		t.Fatalf("the refused save moved the post to the address %s (%v)", post.Slug, err)
	}
}

func TestAStaffRecordTheUserCantUpdateIsForbidden(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := as(client, member(t, client, models.RoleEditor))
	admin := member(t, client, models.RoleAdmin)
	theirs := draft(t, ctx, admin, nil, "The admin's")
	posts := halogentest.NewRelationManager(staffURL(admin), "posts")

	posts.Page(editor).AssertForbidden()
	posts.Store(editor, map[string]any{"title": "Sneaky"}).AssertForbidden()
	posts.Edit(editor, theirs.ID).AssertForbidden()
	posts.CallAction(editor, theirs.ID, "delete", nil).AssertForbidden()
	if count, _ := model.Query[models.Post]().WhereEq("title", "Sneaky").Count(ctx); count != 0 {
		t.Fatal("the editor created a post under the admin's record")
	}
}

func TestAPostOutsideThePostResourcesScopeIsInvisible(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// Authors reach only their own posts through the posts resource, and
	// only their own staff record.
	author := member(t, client, models.RoleAuthor)
	contributor := member(t, client, models.RoleContributor)
	own := draft(t, ctx, author, author, "Own draft")
	foreign := draft(t, ctx, contributor, author, "Bao's draft")
	draft(t, ctx, author, nil, "Unreviewed")
	browser := as(client, author)
	reviews := halogentest.NewRelationManager(staffURL(author), "reviewed_posts")

	read := halogentest.ReadRelationManager(t, reviews.Page(browser).AssertOK(), "reviewed_posts")
	if keys := read.Keys(); !slices.Equal(keys, []string{fmt.Sprint(own.ID)}) {
		t.Fatalf("the Reviews tab lists %v", keys)
	}
	read.AssertRecordActionVisible(own.ID, "view").AssertRecordActionHidden(own.ID, "edit")
	// The Reviews tab lists no Edit, so it edits nothing; its Dissociate
	// reaches only the posts in scope, and finds no other.
	reviews.Edit(browser, own.ID).AssertForbidden()
	reviews.CallAction(browser.WithoutRedirects(), foreign.ID, "dissociate", nil).AssertFound()
	halogentest.AssertNotified(t, reviews.Page(browser), schema.StatusDanger, "The record no longer exists, so nothing was saved.")
	if reviewer := reviewerOf(t, ctx, foreign.ID); reviewer == nil || *reviewer != author.ID {
		t.Fatalf("the dissociate released a post out of scope to %v", reviewer)
	}

	// Associating offers the posts of the scope that the user doesn't
	// review yet.
	options := reviews.Linkable(browser, "associate", "").AssertOK().JSON[[]schema.SelectOption]()
	var labels []string
	for _, option := range options {
		labels = append(labels, option.Label)
	}
	if !slices.Contains(labels, "Unreviewed") || slices.Contains(labels, "Own draft") || slices.Contains(labels, "Bao's draft") {
		t.Fatalf("Associate offers %v", labels)
	}
	unrelated := draft(t, ctx, contributor, nil, "Bao's other draft")
	reviews.Link(browser, "associate", unrelated.ID).AssertUnprocessable()
	if reviewer := reviewerOf(t, ctx, unrelated.ID); reviewer != nil {
		t.Fatalf("the associate linked a post out of scope to %d", *reviewer)
	}
}

func TestOnlyAnEditorAssignsAndReleasesReviews(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// An author edits their own staff record and their own posts, but an
	// editor chooses reviewers.
	author := member(t, client, models.RoleAuthor)
	own := draft(t, ctx, author, author, "Own draft")
	unreviewed := draft(t, ctx, author, nil, "Unreviewed")
	writer, editor := as(client, author), as(client, member(t, client, models.RoleEditor))
	reviews := halogentest.NewRelationManager(staffURL(author), "reviewed_posts")
	events := eventtest.New(client)

	reviews.Link(writer.WithoutRedirects(), "associate", unreviewed.ID).AssertFound()
	halogentest.AssertActionHalted(t, reviews.Page(writer))
	reviews.CallAction(writer.WithoutRedirects(), own.ID, "dissociate", nil).AssertFound()
	halogentest.AssertNotified(t, reviews.Page(writer), schema.StatusDanger, "An editor chooses the reviewer.")
	if reviewerOf(t, ctx, unreviewed.ID) != nil || reviewerOf(t, ctx, own.ID) == nil {
		t.Fatal("an author changed a post's reviewer")
	}

	reviews.Link(editor.WithoutRedirects(), "associate", unreviewed.ID).AssertFound()
	halogentest.AssertNotified(t, reviews.Page(editor), schema.StatusSuccess, "Đã liên kết.")
	if reviewer := reviewerOf(t, ctx, unreviewed.ID); reviewer == nil || *reviewer != author.ID {
		t.Fatalf("the editor's associate left the reviewer %v", reviewer)
	}
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Action == "associate" && e.Key == fmt.Sprint(unreviewed.ID)
	})
	reviews.CallAction(editor.WithoutRedirects(), own.ID, "dissociate", nil).AssertFound()
	if reviewerOf(t, ctx, own.ID) != nil {
		t.Fatal("the editor's dissociate kept the reviewer")
	}
}

func TestTheViewPagesManagersAreReadOnly(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	viewer := as(client, member(t, client, models.RoleViewer))
	writer := member(t, client, models.RoleAuthor)
	post := draft(t, ctx, writer, nil, "Read only")
	posts := halogentest.NewRelationManager(staffURL(writer), "posts")

	view := viewer.Get(posts.Search("Read only").ViewPageURL()).AssertOK().AssertInertia("Halogen/Resources/View")
	halogentest.ReadRelationManager(t, view, "posts").
		AssertCanSeeRecords(post.ID).
		AssertHeaderActionHidden("create").
		AssertRecordActionHidden(post.ID, "delete")

	// The viewer may view the staff member but not update them, so the
	// manager's writes are forbidden.
	posts.CallAction(viewer, post.ID, "delete", nil).AssertForbidden()
}

func TestTheTabsCountWhatAwaitsAfterThePageShows(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := member(t, client, models.RoleAuthor)
	draft(t, ctx, author, author, "Awaiting")
	page := as(client, author).Get(staffURL(author) + "/edit").AssertOK().AssertDeferred("relationManagerBadges")
	badges := page.LoadDeferredProps().Prop[map[string]schema.NavigationBadge]("relationManagerBadges")
	if badge := badges["reviewed_posts"]; badge.Label != "1" || badge.Color != schema.ColorWarning || badge.Tooltip == nil || *badge.Tooltip != "Awaiting review" {
		t.Fatalf("the Reviews tab's badge is %+v", badge)
	}
	if badge, ok := badges["posts"]; !ok || badge.Label == "0" {
		t.Fatalf("the Posts tab's badge is %+v", badge)
	}
}

func TestAnAdminExportsOneWritersPostsWithTheirFees(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin, editor := member(t, client, models.RoleAdmin), member(t, client, models.RoleEditor)
	writer := newcomer(t, client, models.RoleAuthor, "writer@forge.test")
	other := newcomer(t, client, models.RoleAuthor, "other@forge.test")
	paid := draft(t, ctx, writer, nil, "Paid feature")
	paid.Fee = new(int64(1_500_000))
	if err := model.Save(ctx, &paid); err != nil {
		t.Fatal(err)
	}
	draft(t, ctx, writer, nil, "Short note")
	draft(t, ctx, other, nil, "Someone else's")
	posts := staffURL(writer) + "/relations/posts"

	// The header offers the export beside Create.
	tab := halogentest.NewRelationManager(staffURL(writer), "posts")
	halogentest.ReadRelationManager(t, tab.Page(as(client, admin)).AssertOK(), "posts").
		AssertHeaderActionVisible("create").
		AssertHeaderActionVisible("export")

	// cells returns each row's cells under header, by the row's title.
	cells := func(rows [][]string, header string) map[string]string {
		column := slices.IndexFunc(rows[0], func(cell string) bool { return strings.HasPrefix(cell, header) })
		byTitle := map[string]string{}
		for _, row := range rows[1:] {
			if column >= 0 {
				byTitle[row[0]] = row[column]
			} else {
				byTitle[row[0]] = ""
			}
		}
		return byTitle
	}

	// The file holds the writer's posts alone, searched as the table is,
	// with the fee of each.
	rows := halogentest.ExportRows(t, as(client, admin), posts, halogentest.ExportChoice{})
	if fees := cells(rows, "Fee"); len(fees) != 2 || fees["Paid feature"] != "1500000" || fees["Short note"] != "0" {
		t.Errorf("the admin's file holds %q", rows)
	}
	rows = halogentest.ExportRows(t, as(client, admin), posts, halogentest.ExportChoice{Query: "posts[search]=Paid"})
	if titles := cells(rows, "Title"); len(titles) != 1 || titles["Paid feature"] == "" {
		t.Errorf("the search's file holds %q", rows)
	}

	// An editor's file leaves the fees out, which the table doesn't show
	// them.
	rows = halogentest.ExportRows(t, as(client, editor), posts, halogentest.ExportChoice{})
	if slices.ContainsFunc(rows[0], func(cell string) bool { return strings.HasPrefix(cell, "Fee") }) || len(rows) != 3 {
		t.Errorf("the editor's file holds %q", rows)
	}

	// Another writer's record exports their posts, never this one's.
	rows = halogentest.ExportRows(t, as(client, admin), staffURL(other)+"/relations/posts", halogentest.ExportChoice{})
	if titles := cells(rows, "Title"); len(titles) != 1 || titles["Someone else's"] == "" {
		t.Errorf("the other writer's file holds %q", rows)
	}

	// A writer exports nothing from a colleague's record, which is outside
	// the writer's scope.
	colleague := newcomer(t, client, models.RoleAuthor, "colleague@forge.test")
	halogentest.Export(as(client, colleague), posts, halogentest.ExportChoice{}).AssertNotFound()
}
