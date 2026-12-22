package posts

import (
	"context"
	"fmt"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The review desk through The Forge's MCP server. An editor's agent lists
// unclaimed posts and publishes a post once she confirms it. A change since
// she read it blocks the publish even after confirmation. Without the version
// that she read, the agent never asks her to confirm.

const forgeMCP = "/admin/forge/mcp"

func agentOf(t *testing.T, client *laraveltest.Client, role models.Role) *halogentest.MCP {
	t.Helper()

	return halogentest.NewMCP(t, client, "admin", forgeMCP, tests.Staff(t, client.Context(), role))
}

// drafted stores a draft of The Forge's called title, by its first author.
func drafted(t *testing.T, ctx context.Context, title string) models.Post {
	t.Helper()
	post := models.Post{
		PublicationID: tests.Forge(t, ctx).ID, UserID: tests.Staff(t, ctx, models.RoleAuthor).ID, Title: title, Slug: models.Slug(title),
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	return post
}

// The version of post that get-record gives mcp's client.
func versionFor(t *testing.T, mcp *halogentest.MCP, post models.Post) any {
	t.Helper()
	read := mcp.Tool("get-record", map[string]any{"resource": "posts", "key": post.ID}).AssertOK().Structured[map[string]any]()
	if read["version"] == nil {
		t.Fatalf("the post has no version: %v", read)
	}

	return read["version"]
}

func isPublished(client *laraveltest.Client, post models.Post) bool {
	return client.Find[models.Post](post.ID).Published
}

func TestNeedsReviewListsOnlyPostsInReviewWithoutAReviewer(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	mcp := agentOf(t, client, models.RoleEditor)
	type page struct {
		Count   int `json:"count"`
		Records []struct {
			Key   string `json:"key"`
			Title string `json:"title"`
		} `json:"records"`
	}
	listed := func() page {
		return mcp.Tool("list-records", map[string]any{"resource": "posts", "read": "needs_review", "per_page": 50}).AssertOK().Structured[page]()
	}
	before := listed()

	post := drafted(t, ctx, "Async Rust in production")
	post.Stage = models.StageInReview
	if err := model.Save(ctx, &post); err != nil {
		t.Fatal(err)
	}
	after := listed()
	if after.Count != before.Count+1 || len(after.Records) != len(before.Records)+1 {
		t.Fatalf("the queue holds %d posts after %d", after.Count, before.Count)
	}
	key := strconv.FormatInt(post.ID, 10)
	found := 0
	for _, record := range after.Records {
		if record.Key == key && record.Title == post.Title {
			found++
		}
	}
	if found != 1 {
		t.Errorf("the queue lists %+v", after.Records)
	}
}

func TestAnEditorsAgentListsThePostsThatHaveWaitedInReviewForAWeek(t *testing.T) {
	client := tests.New(t)
	submit := func(title string) models.Post {
		t.Helper()
		post := drafted(t, client.Context(), title)
		if err := model.Update(client.Context(), &post, db.Values{"stage": models.StageInReview}); err != nil {
			t.Fatal(err)
		}
		return post
	}
	waiting := submit("Pinning, a year on")
	client.Travel(8 * 24 * time.Hour)
	submit("Async traits in practice")

	weekAgo := date.TodayIn(client.Context(), time.UTC).AddDays(-7)
	listed := agentOf(t, client, models.RoleEditor).Tool("list-records", map[string]any{
		"resource": "posts", "read": "needs_review", "filters": map[string]any{"submitted_at": ".." + weekAgo.String()},
	}).AssertOK().Structured[struct {
		Records []struct {
			Title string `json:"title"`
		} `json:"records"`
	}]().Records
	if len(listed) != 1 || listed[0].Title != waiting.Title {
		t.Errorf("the desk's old posts are %+v", listed)
	}

	// A save of a post in review leaves its date, and one sent back to its
	// writer is dated again.
	submitted := waiting.SubmittedAt
	change := func(values db.Values) time.Time {
		t.Helper()
		if err := model.Update(client.Context(), &waiting, values); err != nil {
			t.Fatal(err)
		}
		return *client.Find[models.Post](waiting.ID).SubmittedAt
	}
	if kept := change(db.Values{"title": "Pinning, two years on"}); !kept.Equal(*submitted) {
		t.Errorf("a save dates the review %s again, after %s", kept, submitted)
	}
	change(db.Values{"stage": models.StageDraft})
	if again := change(db.Values{"stage": models.StageInReview}); !again.After(*submitted) {
		t.Errorf("a second review is of %s, and the first of %s", again, submitted)
	}
}

func TestAnEditorsAgentPublishesAPostOnceSheConfirmsIt(t *testing.T) {
	client := tests.New(t)
	post := drafted(t, client.Context(), "Async traits, a year on")
	mcp := agentOf(t, client, models.RoleEditor).Scopes(ai.ScopeRead, ai.ScopeActions)

	mcp.Tools().AssertListed("run-action")
	asked := mcp.Tool("run-action", map[string]any{"resource": "posts", "action": "publish", "keys": []int64{post.ID}, "version": versionFor(t, mcp, post)})
	if message := asked.AssertInputRequired(); message != "Xuất bản “Async traits, a year on”?" {
		t.Errorf("the client asks %q", message)
	}
	if isPublished(client, post) {
		t.Error("the post is published before she answers")
	}

	mcp.Accept(asked).AssertOK().AssertStructured(map[string]any{
		"resource": "posts",
		"action":   "publish",
		"outcomes": []any{map[string]any{"key": strconv.FormatInt(post.ID, 10), "title": "Async traits, a year on", "outcome": "succeeded"}},
	})
	if !isPublished(client, post) {
		t.Error("the post isn't published")
	}
}

func TestAnAgentReadsWhatPublishDoesInTheNewsroomsWords(t *testing.T) {
	client := tests.New(t)
	mcp := agentOf(t, client, models.RoleEditor).Scopes(ai.ScopeRead, ai.ScopeActions)

	mcp.Tool("describe-resources", map[string]any{"resource": "posts"}).AssertOK().AssertStructured(map[string]any{
		"resources": []any{map[string]any{
			"actions": []any{map[string]any{
				"name":        "publish",
				"description": "Publishes the post for readers: now, or at `published_at` when the editor gives a time.",
				"input":       map[string]any{"properties": map[string]any{"published_at": map[string]any{"format": "date-time"}}},
			}},
		}},
	})
}

// tagged are the keys of post's tags.
func tagged(t *testing.T, ctx context.Context, post models.Post) []int64 {
	t.Helper()
	tags, err := model.Related[models.Tag](&post, "tags").Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	keys := []int64{}
	for _, tag := range tags {
		keys = append(keys, tag.ID)
	}

	return keys
}

// The Forge's Rust tag, which the seed gives no post that drafted stores.
func rustTag(t *testing.T, ctx context.Context) models.Tag {
	t.Helper()
	tag, err := model.Query[models.Tag]().WhereEq("publication_id", tests.Forge(t, ctx).ID).WhereEq("handle", "rust").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return tag
}

func TestAnEditorsAgentTagsAPostAndTakesATagOffOnceSheConfirmsIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := drafted(t, ctx, "Async traits, a year on")
	rust := rustTag(t, ctx)
	mcp := agentOf(t, client, models.RoleEditor).Scopes(ai.ScopeRead, ai.ScopeWrite)

	mcp.Tool("describe-resources", map[string]any{"resource": "posts"}).AssertOK().AssertStructured(map[string]any{
		"resources": []any{map[string]any{
			"relationships": []any{map[string]any{"name": "tags", "relatedResource": "tags", "actions": []any{"attach", "detach"}, "input": nil}},
		}},
	})
	change := func(action string) map[string]any {
		return map[string]any{"resource": "posts", "relationship": "tags", "record": post.ID, "action": action, "keys": []int64{rust.ID}}
	}
	mcp.Tool("run-action", change("attach")).AssertOK().AssertStructured(map[string]any{
		"resource": "posts",
		"action":   "attach",
		"outcomes": []any{map[string]any{"key": strconv.FormatInt(rust.ID, 10), "outcome": "succeeded"}},
	})
	if keys := tagged(t, ctx, post); fmt.Sprint(keys) != fmt.Sprint([]int64{rust.ID}) {
		t.Fatalf("the post's tags are %v", keys)
	}

	asked := mcp.Tool("run-action", change("detach"))
	if message := asked.AssertInputRequired(); message != "Gỡ “Rust” (Bài viết “Async traits, a year on”, Thẻ)?" {
		t.Errorf("the client asks %q", message)
	}
	if keys := tagged(t, ctx, post); len(keys) != 1 {
		t.Error("the tag comes off before she answers")
	}
	mcp.Accept(asked).AssertOK()
	if keys := tagged(t, ctx, post); len(keys) != 0 {
		t.Errorf("the post keeps the tags %v", keys)
	}
	if found, err := model.Find[models.Tag](ctx, rust.ID); err != nil || found.Name != "Rust" {
		t.Errorf("the tag itself is gone: %v", err)
	}
}

func TestAReadTokenTagsNothing(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := drafted(t, ctx, "Async traits, a year on")
	rust := rustTag(t, ctx)

	refused := agentOf(t, client, models.RoleEditor).Scopes(ai.ScopeRead).Tool("run-action", map[string]any{
		"resource": "posts", "relationship": "tags", "record": post.ID, "action": "attach", "keys": []int64{rust.ID},
	})
	refused.AssertForbidden()
	if challenge := refused.Header.Get("WWW-Authenticate"); !strings.Contains(challenge, `error="insufficient_scope"`) || !strings.Contains(challenge, "write") {
		t.Errorf("the challenge is %q", challenge)
	}
	if keys := tagged(t, ctx, post); len(keys) != 0 {
		t.Errorf("the post is tagged %v", keys)
	}
}

func TestAPostChangedSinceItsVersionWasReadPublishesNothing(t *testing.T) {
	client := tests.New(t)
	post := drafted(t, client.Context(), "Pinning in practice")
	mcp := agentOf(t, client, models.RoleEditor).Scopes(ai.ScopeRead, ai.ScopeActions)
	read := versionFor(t, mcp, post)
	arguments := map[string]any{"resource": "posts", "action": "publish", "keys": []int64{post.ID}, "version": read}

	// The editor confirmed the publish of the post as she read it, then its
	// writer saved it again.
	asked := mcp.Tool("run-action", arguments)
	asked.AssertInputRequired()
	agentOf(t, client, models.RoleAuthor).Scopes(ai.ScopeRead, ai.ScopeWrite).
		Tool("update-record", map[string]any{"resource": "posts", "key": post.ID, "version": read, "values": map[string]any{"title": "Pinning, in practice"}}).
		AssertOK().AssertStructured(map[string]any{"title": "Pinning, in practice"})
	refused := mcp.Accept(asked).AssertToolError("stale").Structured[struct {
		Message string `json:"message"`
	}]()
	// The refusal names the post by its title as it is now.
	if !strings.Contains(refused.Message, "Pinning, in practice") {
		t.Errorf("the refusal names no changed post: %q", refused.Message)
	}
	if isPublished(client, post) {
		t.Error("the stale publish ran")
	}

	// Asked again with the stale version, the agent learns at once, before the
	// editor is asked.
	mcp.Tool("run-action", arguments).AssertToolError("stale")
}

func TestAPublishWithoutThePostsVersionAsksTheEditorNothing(t *testing.T) {
	client := tests.New(t)
	post := drafted(t, client.Context(), "Error handling, revisited")
	mcp := agentOf(t, client, models.RoleEditor).Scopes(ai.ScopeRead, ai.ScopeActions)

	for _, arguments := range []map[string]any{
		{"resource": "posts", "action": "publish", "keys": []int64{post.ID}},
		{"resource": "posts", "action": "publish", "keys": []int64{post.ID}, "version": nil},
	} {
		refused := mcp.Tool("run-action", arguments).AssertToolError("invalid")
		if !strings.Contains(refused.Text(), "`version`") {
			t.Errorf("the refusal reads %s", refused.Text())
		}
	}
	if isPublished(client, post) {
		t.Error("the post is published")
	}
}

func TestAClientThatOpensURLsAloneConfirmsThePublishInThePanel(t *testing.T) {
	client := tests.New(t)
	post := drafted(t, client.Context(), "Arenas without tears")
	mcp := agentOf(t, client, models.RoleEditor).Scopes(ai.ScopeRead, ai.ScopeActions).
		Capabilities(map[string]any{"elicitation": map[string]any{"url": map[string]any{}}})

	version := versionFor(t, mcp, post)
	asked := mcp.Tool("run-action", map[string]any{"resource": "posts", "action": "publish", "keys": []int64{post.ID}, "version": version})
	asked.AssertInputRequiredAt(fmt.Sprintf("http://example.com/admin/forge/posts?action=publish&record=%d&version=%v", post.ID, version))
	mcp.Accept(asked).AssertToolError("confirm_in_panel")
	if isPublished(client, post) {
		t.Error("the client published what the panel's modal asks")
	}
}

func TestAnAdminsAgentReadsTheDeskByStageAndSumsNoFee(t *testing.T) {
	client := tests.New(t)
	mcp := agentOf(t, client, models.RoleAdmin)
	type label struct {
		Name  string `json:"name"`
		Label string `json:"label"`
	}

	resources := mcp.Tool("describe-resources", map[string]any{"resource": "posts"}).AssertOK().Structured[struct {
		Resources []struct {
			Description string  `json:"description"`
			Groups      []label `json:"groups"`
			Fields      []label `json:"fields"`
		} `json:"resources"`
	}]().Resources
	if len(resources) != 1 || fmt.Sprint(resources[0].Groups) != fmt.Sprint([]label{{"stage", "Stage"}, {"category__name", "Section"}}) {
		t.Fatalf("the posts are described as %+v", resources)
	}
	if !strings.HasPrefix(resources[0].Description, "The magazine's articles") {
		t.Errorf("the posts are %q", resources[0].Description)
	}
	for _, field := range resources[0].Fields {
		if field.Name == "fee" {
			t.Error("the description names the fee")
		}
	}

	listed := mcp.Tool("list-records", map[string]any{"resource": "posts", "group": "stage", "summaries": true}).AssertOK()
	page := listed.Structured[struct {
		Groups    []any          `json:"groups"`
		Summaries map[string]any `json:"summaries"`
	}]()
	if len(page.Groups) == 0 {
		t.Error("the page has no groups")
	}
	// The fee is the list's one sum, and no AI client reads it, an admin's
	// included.
	if summaries := fmt.Sprint(page.Summaries); strings.Contains(summaries, "fee") {
		t.Errorf("the page sums the fee: %s", summaries)
	}
	mcp.Tool("list-records", map[string]any{"resource": "posts", "group": "fee"}).AssertToolError("invalid")
	mcp.Tool("list-records", map[string]any{"resource": "posts", "sort": "fee"}).AssertToolError("invalid")
}

func TestAnAgentsUpdateIsCheckedAsTheFormsIs(t *testing.T) {
	client := tests.New(t)
	post := drafted(t, client.Context(), "Lifetimes, explained")
	mcp := agentOf(t, client, models.RoleEditor).Scopes(ai.ScopeRead, ai.ScopeWrite)
	update := func(version any, values map[string]any) *halogentest.MCPToolResult {
		return mcp.Tool("update-record", map[string]any{"resource": "posts", "key": post.ID, "version": version, "values": values})
	}
	version := versionFor(t, mcp, post)

	type refusal struct {
		Fields map[string][]string `json:"fields"`
	}
	for field, values := range map[string]map[string]any{
		"seo_title": {"seo_title": strings.Repeat("x", 256)},
		"fee":       {"fee": 1},
	} {
		refused := update(version, values).AssertToolError("invalid")
		if fields := refused.Structured[refusal]().Fields; len(fields[field]) == 0 {
			t.Errorf("the refusal of %s names %v", field, fields)
		}
	}
	update(nil, map[string]any{"seo_title": "Never"}).AssertToolError("invalid")

	update(version, map[string]any{"seo_title": "Lifetimes in five minutes"}).AssertOK()
	stale := update(version, map[string]any{"seo_title": "Something else"}).AssertToolError("stale").Structured[struct {
		Current map[string]any `json:"current"`
		Version any            `json:"version"`
	}]()
	if stale.Current["seo_title"] != "Lifetimes in five minutes" || stale.Version == nil || stale.Version == version {
		t.Errorf("the stale update answers %+v", stale)
	}
	if _, ok := stale.Current["fee"]; ok {
		t.Error("the stale update tells the fee")
	}
	if got := client.Find[models.Post](post.ID).SEOTitle; got == nil || *got != "Lifetimes in five minutes" {
		t.Errorf("the post's SEO title is %v", got)
	}

	// A read token writes nothing, whatever its user may do in the panel.
	agentOf(t, client, models.RoleEditor).
		Tool("update-record", map[string]any{"resource": "posts", "key": post.ID, "version": stale.Version, "values": map[string]any{"seo_title": "Nope"}}).
		AssertForbidden()
}
