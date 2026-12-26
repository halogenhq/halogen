package comments

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

// Where the user of an AI client that takes no form confirms a run: the link
// to the page of the panel that shows the action, whose address opens its
// modal. The Forge's agents confirm in a form, but for a publish and a delete,
// so a fixture panel shows an action in each other place.

var errUnconfirmed = errors.New("it ran before the user confirmed")

type onTag struct{}

func (onTag) Definition(d *action.Definition[models.Tag, struct{}]) *action.Definition[models.Tag, struct{}] {
	return d.Destructive()
}

func (onTag) Authorize(context.Context, *models.User, *models.Tag) error { return nil }

func (onTag) Handle(context.Context, *models.Tag, *models.User, struct{}) (*action.Result, error) {
	return nil, errUnconfirmed
}

type (
	Shred struct{ onTag }
	Sign  struct{ onTag }
	Stamp struct{ onTag }
)

type ShredSelected struct{}

func (ShredSelected) Definition(d *action.Definition[models.Tag, struct{}]) *action.Definition[models.Tag, struct{}] {
	return d.Destructive()
}

func (ShredSelected) Authorize(context.Context, *models.User, *models.Tag) error { return nil }

func (ShredSelected) Handle(context.Context, *models.Tag, *models.User, struct{}) error {
	return errUnconfirmed
}

type onNone struct{}

func (onNone) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Destructive()
}

func (onNone) Authorize(context.Context, *models.User) error { return nil }

func (onNone) Handle(context.Context, *models.User, struct{}) (*action.Result, error) {
	return nil, errUnconfirmed
}

type (
	Recount struct{ onNone }
	Reset   struct{ onNone }
	Tidy    struct{ onNone }
	// Rebuild is the panel's own, which no page shows.
	Rebuild struct{ onNone }
)

func linkedTags() *halogen.Resource[models.Tag, models.User] {
	return halogen.For[models.User]().NewResource[models.Tag]().Policy(open[models.Tag]()).
		Form(func(tag *models.Tag) *form.Form { return form.New(form.NewTextInput(&tag.Name).Required()) }).
		Table(func(tag *models.Tag) *table.Table { return table.New(table.NewTextColumn(&tag.Name)) }).
		RecordActions(action.NewRecordAction(Shred{})).
		ToolbarActions(action.NewBulkAction(ShredSelected{})).
		IndexHeaderActions(action.NewResourceAction(Recount{})).
		CreateHeaderActions(action.NewResourceAction(Reset{})).
		EditHeaderActions(action.NewRecordAction(Sign{}), action.NewDeleteAction()).
		ViewHeaderActions(action.NewRecordAction(Stamp{})).
		AI(func(*models.Tag) *ai.Access {
			return ai.NewReadAccess().Delete().Action[Shred]().Action[Sign]().Action[Stamp]().Action[Recount]().Action[Reset]().BulkAction[ShredSelected]()
		})
}

func linkedDesk() *halogen.Panel[models.User] {
	return halogen.NewPanel("desk", everyone).AccessTokens(ai.NewAccessTokens("halogen_access_tokens"))
}

// It declares that it opens URLs alone.
func linkedAgent(t *testing.T, client *laraveltest.Client) *halogentest.MCP {
	t.Helper()

	return halogentest.NewMCP(t, client, "desk", "/desk/mcp", tests.Staff(t, client.Context(), models.RoleEditor)).
		Scopes(ai.ScopeRead, ai.ScopeActions, ai.ScopeDelete).
		Capabilities(map[string]any{"elicitation": map[string]any{"url": map[string]any{}}})
}

func TestEachActionOpensWhereThePanelShowsIt(t *testing.T) {
	client := serve(t, linkedDesk().Resources(linkedTags()).
		Pages(halogen.NewPage[struct{}]("Desk notes", everyone).
			Form(func(*struct{}) *form.Form { return form.New() }).
			HeaderActions(action.NewPageAction(Tidy{}))).
		Actions(action.NewPanelAction(Rebuild{})).
		MCP(mcp.New().Action[Tidy]().Action[Rebuild]()))
	tags, err := model.Query[models.Tag]().OrderBy("id").Pluck[int64](client.Context(), "id")
	if err != nil || len(tags) < 2 {
		t.Fatalf("the tags are %v, %v", tags, err)
	}
	one, two := tags[0], tags[1]
	agent := linkedAgent(t, client)

	for name, run := range map[string]struct {
		keys []int64
		link string
	}{
		"shred":          {[]int64{one}, fmt.Sprintf("tags?action=shred&record=%d", one)},
		"sign":           {[]int64{one}, fmt.Sprintf("tags/%d/edit?action=sign&record=%d", one, one)},
		"stamp":          {[]int64{one}, fmt.Sprintf("tags/%d?action=stamp&record=%d", one, one)},
		"shred-selected": {[]int64{one, two}, fmt.Sprintf("tags?action=shred-selected&records%%5B%%5D=%d&records%%5B%%5D=%d", one, two)},
		"recount":        {[]int64{}, "tags?action=recount"},
		"reset":          {[]int64{}, "tags/create?action=reset"},
	} {
		agent.Tool("run-action", map[string]any{"resource": "tags", "action": name, "keys": run.keys}).
			AssertInputRequiredAt("http://example.com/desk/" + run.link)
	}
	agent.Tool("run-action", map[string]any{"action": "tidy"}).AssertInputRequiredAt("http://example.com/desk/desk-notes?action=tidy")
	agent.Tool("run-action", map[string]any{"action": "rebuild"}).AssertToolError("confirmation_unavailable")
	agent.Tool("delete-record", map[string]any{"resource": "tags", "key": one}).
		AssertInputRequiredAt(fmt.Sprintf("http://example.com/desk/tags/%d/edit?action=delete&record=%d", one, one))
}

func TestAnActionOfNoRecordRefusesACallThatSelectsSome(t *testing.T) {
	client := serve(t, linkedDesk().MCP(mcp.New()).API(api.New()).
		Resources(linkedTags().API(func(*models.Tag) *api.Access { return api.NewReadAccess().Action[Recount]() })))
	script := halogentest.NewAPI(t, client, "desk", "/desk/api", tests.Staff(t, client.Context(), models.RoleEditor)).Scopes(ai.ScopeActions)

	for _, selection := range []map[string]any{{"keys": []string{"1"}}, {"keys": []string{"1", "2"}}, {"all": true}} {
		halogentest.AssertProblem(t, script.Action[Recount](map[string]any{"selection": selection}), http.StatusUnprocessableEntity, "/selection")
	}
	linkedAgent(t, client).Tool("run-action", map[string]any{"resource": "tags", "action": "recount", "selection": map[string]any{"keys": []string{}}}).
		AssertToolError("invalid")
}

func TestALinkNamesUpToAHundredRecords(t *testing.T) {
	client := serve(t, linkedDesk().Resources(linkedTags()).MCP(mcp.New()))
	ctx := client.Context()
	publication := tests.Forge(t, ctx).ID
	tags := make([]models.Tag, 101)
	for i := range tags {
		tags[i] = models.Tag{PublicationID: publication, Name: fmt.Sprintf("Link %d", i), Handle: fmt.Sprintf("link%d", i)}
		if err := model.Create(ctx, &tags[i]); err != nil {
			t.Fatal(err)
		}
	}
	keys := make([]int64, len(tags))
	var records strings.Builder
	for i, tag := range tags {
		keys[i] = tag.ID
		if i < 100 {
			fmt.Fprintf(&records, "&records%%5B%%5D=%d", tag.ID)
		}
	}
	agent := linkedAgent(t, client)
	shred := func(keys []int64) *halogentest.MCPToolResult {
		return agent.Tool("run-action", map[string]any{"resource": "tags", "action": "shred-selected", "keys": keys})
	}

	shred(keys[:100]).AssertInputRequiredAt("http://example.com/desk/tags?action=shred-selected" + records.String())
	shred(keys).AssertToolError("confirmation_unavailable")
}

func TestAPanelWithoutPagesLinksToNone(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, linkedDesk().WithoutUI().Resources(linkedTags()).MCP(mcp.New()))
	}))
	tag, err := model.Query[models.Tag]().First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	linkedAgent(t, client).Tool("run-action", map[string]any{"resource": "tags", "action": "shred", "keys": []int64{tag.ID}}).
		AssertToolError("confirmation_unavailable")
}
