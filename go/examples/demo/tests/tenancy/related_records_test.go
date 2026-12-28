package tenancy

import (
	"context"
	"encoding/json/v2"
	"net/url"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The Forge's one list that its titles share, the staff's, relates totals alone.
type (
	letter struct {
		model.Model

		ID         int64        `json:"id"`
		AuthorName string       `json:"author_name"`
		Post       *models.Post `json:"post,omitzero" model:"belongs_to"`
		PostID     int64        `json:"post_id"`
	}
	columnist struct {
		model.Model

		ID    int64         `json:"id"`
		Name  string        `json:"name"`
		Posts []models.Post `json:"posts,omitzero" model:"has_many,foreign_key=user_id"`
	}
)

func (letter) TableName() string { return "comments" }

func (columnist) TableName() string { return "users" }

func anyRecord[M any](*M) auth.Ability[models.User] { return anyone() }

func sharedLettersDesk() *halogen.Panel[models.User] {
	letters := halogen.For[models.User]().NewResource[letter]().WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[letter, models.User]{ViewAny: anyone, Create: anyone, Update: anyRecord[letter], Delete: anyRecord[letter]}).
		Scope(func(query *model.Builder[letter]) *model.Builder[letter] {
			return query.WhereIn("author_name", []string{"Anh", "Binh", "Chi", "Khanh"})
		}).
		RecordTitleAttribute(func(l *letter) *string { return &l.AuthorName }).
		GloballySearchableAttributes(func(l *letter) []any { return []any{&l.AuthorName, &l.Post.Title} }).
		RankGlobalSearchResults().
		AI(func(*letter) *ai.Access { return ai.NewReadAccess() }).
		API(func(*letter) *api.Access { return api.NewReadAccess() }).
		Table(func(l *letter) *table.Table {
			return table.New(table.NewTextColumn(&l.AuthorName).Searchable().Sortable().Summarize(table.NewCount()), table.NewTextColumn(&l.Post.Title).Searchable().Sortable()).
				Groups(table.NewGroup(&l.Post.Title)).
				Filters(table.NewQueryBuilder().Constraints(table.NewRelationshipConstraint(&l.Post)))
		}).
		Export(func(l *letter) *export.Exporter {
			return export.New(export.NewColumn(&l.AuthorName), export.NewColumn(&l.Post.Title))
		}).
		ToolbarActions(action.NewExportAction())
	columnists := halogen.For[models.User]().NewResource[columnist]().WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[columnist, models.User]{ViewAny: anyone, Create: anyone, Update: anyRecord[columnist], Delete: anyRecord[columnist]}).
		Table(func(c *columnist) *table.Table {
			titles := func(p *models.Post) *string { return &p.Title }

			return table.New(table.NewTextColumn(&c.Name), table.NewRelationshipTextColumn(&c.Posts, titles)).
				Searchable(table.NewRelatedSearch(&c.Posts, titles)).
				Filters(table.NewQueryBuilder().Constraints(table.NewRelationshipConstraint(&c.Posts)))
		})

	return halogen.NewPanel("press", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		AccessTokens(admin.AccessTokens).
		API(api.New().Search()).
		MCP(mcp.New()).
		Resources(letters, columnists, titlePosts())
}

// Anh and Khanh write to a post of The Forge, Binh and Chi to two of The Anvil.
func writeLetters(t *testing.T, ctx context.Context, writer *models.User) {
	t.Helper()
	posts := map[string]*models.Post{}
	for _, post := range []struct{ publication, title string }{{"forge", "Quenching steel"}, {"anvil", "Nhom annealing"}, {"anvil", "Zinc at home"}} {
		posts[post.title] = create(t, ctx, &models.Post{PublicationID: title(t, ctx, post.publication).ID, UserID: writer.ID, Title: post.title, Slug: strings.ToLower(strings.ReplaceAll(post.title, " ", "-"))})
	}
	for _, sent := range []struct{ name, to string }{{"Anh", "Quenching steel"}, {"Binh", "Nhom annealing"}, {"Chi", "Zinc at home"}, {"Khanh", "Quenching steel"}} {
		create(t, ctx, &models.Comment{PostID: posts[sent.to].ID, AuthorName: sent.name, AuthorEmail: "letters@example.test", Body: "Thank you."})
	}
}

func TestAListThatTitlesShareShowsTheRelatedRecordsOfTheOpenOne(t *testing.T) {
	client := tests.New(t, withPanel(sharedLettersDesk()))
	ctx := client.Context()
	writer := create(t, ctx, &models.User{Name: "Mai Tran", Email: "mai.tran@example.test", Password: "unused", Role: models.RoleAuthor})
	writeLetters(t, ctx, writer)
	editor := tests.As(t, client, models.RoleEditor)
	named := func(query string) []string {
		t.Helper()
		var names []string
		for _, row := range editor.Get("/press/forge/letters?" + query).AssertOK().Prop[[]map[string]any]("records.data") {
			names = append(names, row["author_name"].(string))
			want := any("Quenching steel")
			if row["author_name"] == "Binh" || row["author_name"] == "Chi" {
				want = nil
			}
			if row["post__title"] != want {
				t.Errorf("the letter of %v shows the post %v", row["author_name"], row["post__title"])
			}
		}

		return names
	}
	expect := func(what string, got []string, want ...string) {
		t.Helper()
		if !slices.Equal(got, want) {
			t.Errorf("%s finds %v, not %v", what, got, want)
		}
	}

	expect("the search of a shown post", named("search=Quenching&sort=author_name"), "Anh", "Khanh")
	expect("the search of another title's post", named("search=Annealing"))
	builder := func(operator string) string {
		return url.Values{"filter[builder][0][constraint]": {"post"}, "filter[builder][0][operator]": {operator}, "sort": {"author_name"}}.Encode()
	}
	expect("the filter by a post", named(builder("is_filled")), "Anh", "Khanh")
	expect("the filter without a post", named(builder("is_filled.inverse")), "Binh", "Chi")
	expect("the sort by the post", named("sort=post__title,-author_name"), "Khanh", "Anh", "Chi", "Binh")
	expect("the group by the post", named("group=post__title&sort=author_name"), "Anh", "Khanh", "Binh", "Chi")
	if groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(editor, "/press/forge", "Annealing")); len(groups) != 0 {
		t.Errorf("the palette finds %+v", groups)
	}
	if groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(editor, "/press/forge", "Quenching")); len(groups) != 1 || len(groups[0].Results) != 2 {
		t.Errorf("the palette finds %+v", groups)
	}
	// Binh's own post begins with the search.
	var ranked []string
	for _, group := range halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(editor, "/press/forge", "nh")) {
		for _, result := range group.Results {
			ranked = append(ranked, result.Title)
		}
	}
	expect("the palette's ranking", ranked, "Khanh", "Binh", "Anh")

	groups := editor.Get("/press/forge/letters?group=post__title&sort=author_name").AssertOK().Prop[[]map[string]any]("groups")
	if len(groups) != 2 || groups[0]["title"] != "Quenching steel" || groups[1]["key"] != nil || groups[1]["title"] != nil {
		t.Fatalf("the groups are %v", groups)
	}
	for _, group := range groups {
		if count := group["summaries"].(map[string]any)["author_name"].(map[string]any)["count"]; group["count"] != 2.0 || count != 2.0 {
			t.Errorf("the group %v counts %v letters", group["title"], count)
		}
	}
	file := halogentest.ExportRows(t, editor, "/press/forge/letters", halogentest.ExportChoice{Query: "sort=author_name"})
	if want := [][]string{{"Anh", "Quenching steel"}, {"Binh", ""}, {"Chi", ""}, {"Khanh", "Quenching steel"}}; !slices.EqualFunc(file[1:], want, slices.Equal) {
		t.Errorf("the export holds %v", file)
	}
}

func TestAListThatTitlesShareLooksInTheRelatedRecordsOfTheOpenOne(t *testing.T) {
	client := tests.New(t, withPanel(sharedLettersDesk()))
	ctx := client.Context()
	writer := create(t, ctx, &models.User{Name: "Mai Tran", Email: "mai.tran@example.test", Password: "unused", Role: models.RoleAuthor})
	writeLetters(t, ctx, writer)
	elsewhere := create(t, ctx, &models.User{Name: "Lan Pham", Email: "lan.pham@example.test", Password: "unused", Role: models.RoleAuthor})
	create(t, ctx, &models.Post{PublicationID: title(t, ctx, "anvil").ID, UserID: elsewhere.ID, Title: "Bronze casting", Slug: "bronze-casting"})
	editor := tests.As(t, client, models.RoleEditor)
	rows := func(query string) map[any]any {
		t.Helper()
		found := map[any]any{}
		for _, row := range editor.Get("/press/forge/columnists?per_page=100&" + query).AssertOK().Prop[[]map[string]any]("records.data") {
			found[row["name"]] = row["posts__title"]
		}

		return found
	}

	if titles, _ := rows("")["Mai Tran"].([]any); !slices.Equal(titles, []any{"Quenching steel"}) {
		t.Errorf("the columnist shows %v", titles)
	}
	if found := rows("search=Annealing"); len(found) != 0 {
		t.Errorf("the search of another title's post finds %v", found)
	}
	if found := rows("search=Quenching"); len(found) != 1 {
		t.Errorf("the search of a shown post finds %v", found)
	}
	filled := rows("filter[builder][0][constraint]=posts&filter[builder][0][operator]=is_filled")
	if _, ok := filled["Lan Pham"]; ok || len(filled) == 0 {
		t.Errorf("the filter by posts finds %v", filled)
	}
	if _, ok := rows("filter[builder][0][constraint]=posts&filter[builder][0][operator]=is_filled.inverse")["Lan Pham"]; !ok {
		t.Error("the filter without posts misses the columnist of The Anvil alone")
	}
}

func TestAProgramReadsTheRelatedRecordsOfItsTitleInASharedList(t *testing.T) {
	client := tests.New(t, withPanel(sharedLettersDesk()))
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	writeLetters(t, ctx, editor)
	script := halogentest.NewAPI(t, client, "press", "/press/forge/api", editor).Scopes(ai.ScopeRead)
	agent := halogentest.NewMCP(t, client, "press", "/press/forge/mcp", editor).Scopes(ai.ScopeRead)

	for what, page := range map[string]string{
		"the API": script.Index("letters").AssertOK().Body,
		"MCP":     agent.Tool("list-records", map[string]any{"resource": "letters"}).AssertOK().Text(),
	} {
		if !strings.Contains(page, "Quenching steel") || strings.Contains(page, "Nhom annealing") || strings.Contains(page, "Zinc at home") {
			t.Errorf("%s lists %s", what, page)
		}
	}
	var found []any
	if err := json.Unmarshal([]byte(script.Search("Annealing").AssertOK().Body), &found); err != nil || len(found) != 0 {
		t.Errorf("the API's search finds %v, %v", found, err)
	}
	if page := agent.Tool("list-records", map[string]any{"resource": "letters", "search": "Annealing"}).AssertOK().Text(); strings.Contains(page, "Binh") {
		t.Errorf("the agent's search finds %s", page)
	}
}
