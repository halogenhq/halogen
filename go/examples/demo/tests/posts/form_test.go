// Package posts tests the posts of The Forge in Go: the post form's layout,
// its fields' defaults and rules, its tags and what each role may change.
package posts

import (
	"context"
	"encoding/json/v2"
	"net/url"
	"reflect"
	"slices"
	"strconv"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// components returns every component of a page's form, the layouts and the
// fields inside them, in the form's order.
func components(t *testing.T, page *webtest.Response) []map[string]any {
	t.Helper()
	var found []map[string]any
	var walk func(children []any)
	walk = func(children []any) {
		for _, child := range children {
			component := child.(map[string]any)
			found = append(found, component)
			if nested, ok := component["children"].([]any); ok {
				walk(nested)
			}
		}
	}
	walk(page.Prop[[]any]("resource.form.components"))

	return found
}

// formField returns the field of a page's form named name.
func formField(t *testing.T, page *webtest.Response, name string) map[string]any {
	t.Helper()
	for _, component := range components(t, page) {
		if component["name"] == name {
			return component
		}
	}
	t.Fatalf("the form has no %s field", name)

	return nil
}

// layout returns the first layout of a page's form whose component is
// component and, unless it is "", whose heading is heading.
func layout(t *testing.T, page *webtest.Response, component, heading string) map[string]any {
	t.Helper()
	for _, found := range components(t, page) {
		if found["component"] == component && (heading == "" || found["heading"] == heading) {
			return found
		}
	}
	t.Fatalf("the form has no %s %s", component, heading)

	return nil
}

// names returns the names of a layout's fields.
func names(layout map[string]any) []any {
	var fields []any
	for _, child := range layout["children"].([]any) {
		fields = append(fields, child.(map[string]any)["name"])
	}

	return fields
}

// is reports whether a prop that the page sent equals want, as JSON.
func is(t *testing.T, got any, want string) bool {
	t.Helper()
	var wanted any
	if err := json.Unmarshal([]byte(want), &wanted); err != nil {
		t.Fatal(err)
	}

	return reflect.DeepEqual(got, wanted)
}

// stored returns the post titled title.
func stored(t *testing.T, ctx context.Context, title string) models.Post {
	t.Helper()
	post, err := model.Query[models.Post]().WhereEq("title", title).First(ctx)
	if err != nil {
		t.Fatalf("no post is titled %s: %v", title, err)
	}

	return post
}

func TestAContributorsFormLeavesOutWhatTheirAbilitiesHideAndLocksWhatTheyMayNotChange(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	fields := func(role string) (map[string]bool, map[string]any) {
		page := actAs(client.Client.NewBrowser(), role).Get("/admin/forge/posts/2/edit").AssertInertia("Halogen/Resources/Edit")
		readOnly := map[string]bool{}
		for _, component := range components(t, page) {
			if name, ok := component["name"].(string); ok {
				locked, _ := component["readOnly"].(bool)
				readOnly[name] = readOnly[name] || locked
			}
		}
		return readOnly, page.Prop[map[string]any]("record")
	}

	contributor, record := fields("contributor")
	for _, hidden := range []string{"fee", "featured"} {
		if _, shown := contributor[hidden]; shown {
			t.Errorf("the contributor's form shows %s", hidden)
		}
		if _, sent := record[hidden]; sent {
			t.Errorf("the contributor's record holds %s", hidden)
		}
	}
	for _, locked := range []string{"published", "published_at", "category_id", "subcategory_id"} {
		if !contributor[locked] {
			t.Errorf("the contributor may change %s", locked)
		}
	}

	admin, record := fields("admin")
	for _, name := range []string{"fee", "featured", "published", "category_id"} {
		if locked, shown := admin[name]; !shown || locked {
			t.Errorf("the admin's form shows %s %v, read-only %v", name, shown, locked)
		}
	}
	if record["fee"] != float64(2000000) {
		t.Errorf("the admin's record holds the fee %v", record["fee"])
	}
}

func TestTheContentSitsBesideThePublishingAside(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")
	page := editor.Get("/admin/forge/posts/create").AssertOK().AssertProp("resource.form.tableOfContents", true)

	row := layout(t, page, "Flex", "")
	children := row["children"].([]any)
	if row["from"] != "3xl" || children[0].(map[string]any)["heading"] != "Content" || children[1].(map[string]any)["grow"] != false {
		t.Errorf("the content doesn't sit beside an aside that keeps its width from 3xl: %v", row)
	}
	publishing := layout(t, page, "Section", "Publishing")
	if publishing["description"] != "When and to whom readers see the post." || publishing["collapsible"] != true || publishing["compact"] != true {
		t.Errorf("the Publishing section is %v", publishing)
	}
	if want := []any{"published", "published_at", "expires_on", "visibility", "comments_enabled", "featured"}; !slices.Equal(names(publishing), want) {
		t.Errorf("the Publishing section holds %v", names(publishing))
	}
	search := layout(t, page, "Section", "Search engines")
	if search["collapsed"] != true || !slices.Equal(names(search), []any{"seo_title", "canonical_url"}) {
		t.Errorf("the Search engines section is %v", search)
	}
	grid := layout(t, page, "Grid", "")
	if !is(t, grid["columns"], `{"default": 1, "md": 2}`) || !slices.Equal(names(grid), []any{"stage", "tags"}) {
		t.Errorf("the first grid is %v", grid)
	}

	// The fields inside layouts are validated and written like the form's
	// own.
	editor.WithoutRedirects().
		PostJSON("/admin/forge/posts", map[string]any{"title": "Laid out", "stage": "in_review", "visibility": "members", "published": true}).
		AssertFound()
	post := stored(t, client.Context(), "Laid out")
	if post.Stage != models.StageInReview || post.Visibility != models.VisibilityMembers || !post.Published {
		t.Errorf("the post is %s and %s, published %v", post.Stage, post.Visibility, post.Published)
	}
	editor.PostJSON("/admin/forge/posts", map[string]any{"title": "Archived", "stage": "archived", "visibility": "secret", "published": "maybe"}).
		AssertUnprocessable().
		AssertInvalid("stage", "visibility", "published")
}

func TestTheCreatePageStartsWithTheValuesThatItsURLFills(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	key := tagKeys(t, ctx)

	query := url.Values{
		"fill[title]":        {"Rust 2027"},
		"fill[reading_time]": {"12"},
		"fill[tags][]":       {key["Rust"], key["Laravel"]},
		"fill[featured]":     {"maybe"},
		"fill[user_id]":      {"1"},
	}
	page := editor.Get("/admin/forge/posts/create?" + query.Encode()).AssertOK()
	if title := formField(t, page, "title"); title["default"] != "Rust 2027" {
		t.Errorf("the title starts as %v", title["default"])
	}
	if readingTime := formField(t, page, "reading_time"); readingTime["default"] != float64(12) {
		t.Errorf("the reading time starts as %v", readingTime["default"])
	}
	if tags := formField(t, page, "tags"); !is(t, tags["default"], `["`+key["Rust"]+`","`+key["Laravel"]+`"]`) {
		t.Errorf("the tags start as %v", tags["default"])
	}
	// A value that isn't the field's, and a field that the create fills
	// itself, keep their own defaults.
	if featured := formField(t, page, "featured"); featured["default"] != false {
		t.Errorf("the featured toggle starts as %v", featured["default"])
	}
	for _, component := range components(t, page) {
		if component["name"] == "user_id" && component["default"] != nil {
			t.Errorf("the author starts as %v", component["default"])
		}
	}
}

func TestThePostsPagesUseTheWholeWindowWithTheirFormsButtonsInABar(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	editor.Get("/admin/forge/posts/create").
		AssertProp("resource.maxContentWidth", "full").
		AssertProp("resource.formActionsAreSticky", true)
}

func TestANewPostIsAPublicDraftOpenToComments(t *testing.T) {
	client := tests.New(t)
	author := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "author")
	page := author.Get("/admin/forge/posts/create").AssertOK()

	stage := formField(t, page, "stage")
	if stage["component"] != "ToggleButtons" || stage["default"] != "draft" || stage["grouped"] != true {
		t.Errorf("the stage is %v", stage)
	}
	// One enum gives the buttons their labels, colors and icons.
	if !is(t, stage["colors"], `{"pitch": "gray", "draft": "gray", "in_review": "warning", "ready": "success"}`) ||
		!is(t, stage["icons"], `{"pitch": "lightbulb", "draft": "pencil-line", "in_review": "scan-eye", "ready": "circle-check"}`) {
		t.Errorf("the stage's buttons are colored %v with icons %v", stage["colors"], stage["icons"])
	}
	visibility := formField(t, page, "visibility")
	if visibility["component"] != "Radio" || visibility["default"] != "public" || visibility["inline"] != true ||
		!is(t, visibility["descriptions"], `{"public": "Anyone on the website.", "members": "Readers who are signed in.", "private": "Only the staff."}`) {
		t.Errorf("the visibility is %v", visibility)
	}
	comments := formField(t, page, "comments_enabled")
	if comments["component"] != "Radio" || comments["boolean"] != true || comments["default"] != true || comments["label"] != "Comments" {
		t.Errorf("the comments' radio is %v", comments)
	}

	author.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Defaults"}).AssertFound()
	post := stored(t, client.Context(), "Defaults")
	if post.Stage != models.StageDraft || post.Visibility != models.VisibilityPublic || post.CommentsEnabled == nil || !*post.CommentsEnabled {
		t.Errorf("a new post is %s and %s, comments %v", post.Stage, post.Visibility, post.CommentsEnabled)
	}
	author.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Closed", "comments_enabled": false}).AssertFound()
	if closed := stored(t, client.Context(), "Closed"); closed.CommentsEnabled == nil || *closed.CommentsEnabled {
		t.Errorf("a post closed to comments is open to them: %v", closed.CommentsEnabled)
	}
}

func TestAReadyPostNeedsItsTeaser(t *testing.T) {
	client := tests.New(t)
	author := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "author")
	page := author.Get("/admin/forge/posts/create").AssertOK()

	excerpt := formField(t, page, "excerpt")
	if excerpt["component"] != "Textarea" || excerpt["rows"] != float64(3) || excerpt["autosize"] != true || excerpt["maxLength"] != float64(500) {
		t.Errorf("the excerpt is %v", excerpt)
	}
	// It counts toward its 500, across the section's width.
	if !is(t, excerpt["belowContent"], `[{"type": "characterCount"}]`) || !is(t, excerpt["columnSpan"], `{"default": "full"}`) {
		t.Errorf("the excerpt shows %v below it, spanning %v", excerpt["belowContent"], excerpt["columnSpan"])
	}
	if !is(t, excerpt["requiredWhen"], `{"op": "eq", "field": "stage", "value": "ready"}`) {
		t.Errorf("the excerpt is required when %v", excerpt["requiredWhen"])
	}

	author.PostJSON("/admin/forge/posts", map[string]any{"title": "Ready", "stage": "ready"}).
		AssertUnprocessable().
		AssertInvalid("excerpt")
	author.WithoutRedirects().
		PostJSON("/admin/forge/posts", map[string]any{"title": "Teased", "stage": "ready", "excerpt": "First line\nSecond line"}).
		AssertFound()
	if post := stored(t, client.Context(), "Teased"); post.Excerpt == nil || *post.Excerpt != "First line\nSecond line" {
		t.Errorf("the ready post's excerpt is %v", post.Excerpt)
	}
}

func TestTheTagsSelectSyncsTheChosenTagsThroughTheJoinTable(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	editor := actAs(client.Client.NewBrowser(), "editor")
	key := tagKeys(t, ctx)

	field := formField(t, editor.Get("/admin/forge/posts/create").AssertOK(), "tags")
	if field["component"] != "Select" || field["multiple"] != true || !is(t, field["relationship"], `{"titleAttribute": "name"}`) {
		t.Errorf("the tags select is %v", field)
	}
	if _, listed := field["options"]; listed {
		t.Error("the tags select lists its options in the page, rather than from the endpoint")
	}
	var labels []string
	for _, option := range editor.Get("/admin/forge/posts/fields/tags/options?search=r").AssertOK().JSON[[]map[string]string]() {
		labels = append(labels, option["label"])
	}
	if !slices.Contains(labels, "Rust") || !slices.Contains(labels, "React") || slices.Contains(labels, "Testing") {
		t.Errorf("a search for r finds %v", labels)
	}

	editor.WithoutRedirects().
		PostJSON("/admin/forge/posts", map[string]any{"title": "Tagged", "tags": []string{key["Rust"], key["React"]}}).
		AssertFound()
	post := stored(t, ctx, "Tagged")
	edit := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	assertTags(t, ctx, &post, "React", "Rust")
	editor.Get(edit+"/edit").AssertOK().AssertProp("record.tags", []any{key["Rust"], key["React"]})

	// A save links exactly the chosen records, and one that leaves the
	// field out keeps them.
	editor.WithoutRedirects().PatchJSON(edit, map[string]any{"title": "Tagged", "tags": []string{key["Laravel"], key["Rust"]}}).AssertFound()
	assertTags(t, ctx, &post, "Laravel", "Rust")
	editor.WithoutRedirects().PatchJSON(edit, map[string]any{"title": "Tagged"}).AssertFound()
	assertTags(t, ctx, &post, "Laravel", "Rust")
	editor.PatchJSON(edit, map[string]any{"title": "Tagged", "tags": []string{key["Rust"], "999999"}}).
		AssertUnprocessable().
		AssertInvalid("tags")
	assertTags(t, ctx, &post, "Laravel", "Rust")
	editor.WithoutRedirects().PatchJSON(edit, map[string]any{"title": "Tagged", "tags": []string{}}).AssertFound()
	assertTags(t, ctx, &post)
}

func TestAContributorWhoListsNoTagsKeepsTheOnesAnEditorChose(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	contributor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "contributor")
	key := tagKeys(t, ctx)
	contributor.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Mine"}).AssertFound()
	post := stored(t, ctx, "Mine")
	if err := model.Attach(ctx, &post, "tags", key["Rust"]); err != nil {
		t.Fatal(err)
	}
	edit := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)

	contributor.Get("/admin/forge/posts/fields/tags/options").AssertForbidden()
	contributor.PatchJSON(edit, map[string]any{"title": "Mine", "tags": []string{key["Laravel"]}}).
		AssertUnprocessable().
		AssertInvalid("tags")
	contributor.WithoutRedirects().PatchJSON(edit, map[string]any{"title": "Mine", "tags": []string{key["Rust"]}}).AssertFound()
	assertTags(t, ctx, &post, "Rust")
	// Removing a tag needs no listing.
	contributor.WithoutRedirects().PatchJSON(edit, map[string]any{"title": "Mine", "tags": []string{}}).AssertFound()
	assertTags(t, ctx, &post)
}

// tagKeys returns the keys of The Forge's tags, as the form sends them, by
// name.
func tagKeys(t *testing.T, ctx context.Context) map[string]string {
	t.Helper()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	tags, err := model.Query[models.Tag]().WhereEq("publication_id", forge.ID).Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	keys := map[string]string{}
	for _, tag := range tags {
		keys[tag.Name] = strconv.FormatInt(tag.ID, 10)
	}

	return keys
}

// assertTags fails t unless post links the tags of names, in their order.
func assertTags(t *testing.T, ctx context.Context, post *models.Post, names ...string) {
	t.Helper()
	tags, err := model.Related[models.Tag](post, "tags").OrderBy("name").Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	linked := []string{}
	for _, tag := range tags {
		linked = append(linked, tag.Name)
	}
	if !slices.Equal(linked, append([]string{}, names...)) {
		t.Errorf("the post links %v, not %v", linked, names)
	}
}
