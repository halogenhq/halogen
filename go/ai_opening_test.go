package halogen

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func everyStoryUser() auth.Ability[storyUser] {
	return func(context.Context, *storyUser) error { return nil }
}

func storiesAt(slug string) *Resource[story, storyUser] {
	each := func(*story) auth.Ability[storyUser] { return everyStoryUser() }

	return For[storyUser]().NewResource[story]().Slug(slug).
		Policy(Policy[story, storyUser]{ViewAny: everyStoryUser, Create: everyStoryUser, Update: each, Delete: each}).
		Form(func(s *story) *form.Form { return form.New(form.NewTextInput(&s.Title)) }).
		Table(func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title)) })
}

func opened(t *testing.T, panel *Panel[storyUser]) *panel {
	t.Helper()
	p := panel.engine
	booted := map[*resource]bool{}
	for _, resource := range p.resources {
		if err := resource.boot(); err != nil {
			t.Fatal(err)
		}
		booted[resource] = true
	}
	if problems := p.bindAdditions(booted); len(problems) > 0 {
		t.Fatal(problems)
	}

	return p
}

func (p *panel) opensAt(slug string, kind bind.OperationKind) bool {
	for _, resource := range p.resources {
		if resource.labels.Slug == slug {
			return resource.exposure(p, bind.InterfaceAI).Allows(bind.Operation{Kind: kind})
		}
	}

	return false
}

func TestAResourceOpensNothingToAIUntilItSaysSo(t *testing.T) {
	p := opened(t, NewPanel("admin", everyStoryUser).Resources(
		storiesAt("drafts"),
		storiesAt("stories").AI(func(*story) *ai.Access { return ai.NewReadAccess() }),
		storiesAt("ledger").AI(func(*story) *ai.Access { return ai.NewAccess() }),
	))
	if p.opensAt("drafts", bind.OperationRead) || p.opensAt("ledger", bind.OperationRead) || !p.opensAt("stories", bind.OperationRead) {
		t.Errorf("the panel opens drafts: %t, ledger: %t, stories: %t", p.opensAt("drafts", bind.OperationRead), p.opensAt("ledger", bind.OperationRead), p.opensAt("stories", bind.OperationRead))
	}
}

func TestTheHostOpensEveryResourceButTheClosedOnes(t *testing.T) {
	drafts := storiesAt("drafts")
	p := opened(t, NewPanel("admin", everyStoryUser).Resources(
		drafts,
		storiesAt("stories").AI(func(*story) *ai.Access { return ai.NewReadAccess().Update() }),
		storiesAt("ledger").AI(func(*story) *ai.Access { return ai.NewAccess() }),
	).ResourcesFunc(func(_ PanelResource[storyUser], additions *ResourceAdditions[storyUser]) *ResourceAdditions[storyUser] {
		return additions.OpenToAI()
	}))
	if !p.opensAt("drafts", bind.OperationRead) || p.opensAt("drafts", bind.OperationUpdate) {
		t.Error("the host opens more or less than the reads of a resource that declares no access")
	}
	if !p.opensAt("stories", bind.OperationUpdate) || p.opensAt("ledger", bind.OperationRead) {
		t.Error("the host opens a resource otherwise than its own AI says")
	}
	// Another panel that lists the same resource opens nothing of it.
	if write := opened(t, NewPanel("write", everyStoryUser).Resources(drafts)); write.opensAt("drafts", bind.OperationRead) {
		t.Error("a panel opens a resource that only another one opens")
	}
}

func TestAMessageSharesNothingOfAClosedResource(t *testing.T) {
	p := opened(t, NewPanel("admin", everyStoryUser).Resources(
		storiesAt("drafts"), storiesAt("stories").AI(func(*story) *ai.Access { return ai.NewReadAccess() }),
	))
	key := schema.IntKey(1)
	shared := func(slug string) []schema.SharedContext {
		return []schema.SharedContext{
			{Record: &schema.SharedRecord{Resource: slug, Key: key}},
			{List: &schema.SharedList{Resource: slug, Query: "search=kept"}},
			{Selection: &schema.SharedSelection{Resource: slug, Selection: schema.BulkSelection{All: true}}},
			{Form: &schema.SharedForm{Resource: slug, Key: &key}},
			{Form: &schema.SharedForm{Resource: slug}},
		}
	}
	if kept := p.openedContext(append(shared("drafts"), schema.SharedContext{Screen: &schema.SharedScreen{ID: "screen"}})); len(kept) != 1 || kept[0].Screen == nil {
		t.Errorf("the message keeps %+v", kept)
	}
	if kept := p.openedContext(shared("stories")); len(kept) != 5 {
		t.Errorf("the message keeps %d of the 5 things that it shares of an open resource", len(kept))
	}
	if kept := p.openedContext(shared("unknown")); len(kept) != 0 {
		t.Errorf("the message keeps %+v of a resource that the panel doesn't have", kept)
	}
}

func TestTheDoctorNamesAPanelWhoseResourcesAreAllClosed(t *testing.T) {
	served := func() *Panel[storyUser] {
		return NewPanel("admin", everyStoryUser).MCP(mcp.New()).Resources(storiesAt("drafts"))
	}
	if !opened(t, served()).isClosedToAI() {
		t.Error("a panel that opens no resource isn't closed")
	}
	if opened(t, served().ResourcesFunc(func(_ PanelResource[storyUser], additions *ResourceAdditions[storyUser]) *ResourceAdditions[storyUser] {
		return additions.OpenToAI()
	})).isClosedToAI() {
		t.Error("a panel that opens its resources is closed")
	}
	if opened(t, NewPanel("admin", everyStoryUser).Resources(storiesAt("drafts"))).isClosedToAI() {
		t.Error("a panel without an assistant and an MCP server is closed")
	}
}

type archivePlugin struct{ opens bool }

func (archivePlugin) ID() string  { return "archive" }
func (archivePlugin) Schema() int { return schema.VersionNumber }
func (a archivePlugin) Register(panel *Panel[storyUser]) {
	panel.Resources(storiesAt("archived").AI(func(*story) *ai.Access { return ai.NewReadAccess().Update() }))
	if a.opens {
		panel.ResourcesFunc(func(_ PanelResource[storyUser], additions *ResourceAdditions[storyUser]) *ResourceAdditions[storyUser] {
			return additions.OpenToAI()
		})
	}
}

func TestAPluginsResourceStaysClosedUntilTheHostOpensIt(t *testing.T) {
	if p := opened(t, NewPanel("admin", everyStoryUser).Plugins(archivePlugin{})); p.opensAt("archived", bind.OperationRead) {
		t.Error("a plugin opens its own resource")
	}
	p := opened(t, NewPanel("admin", everyStoryUser).Resources(storiesAt("drafts")).Plugins(archivePlugin{}).
		ResourcesFunc(func(resource PanelResource[storyUser], additions *ResourceAdditions[storyUser]) *ResourceAdditions[storyUser] {
			if resource.Labels().Slug == "archived" {
				return additions.OpenToAI()
			}
			return additions
		}))
	if !p.opensAt("archived", bind.OperationUpdate) || p.opensAt("drafts", bind.OperationRead) {
		t.Error("the host opens otherwise than the plugin offers")
	}
}

func TestAPluginThatOpensTheResourcesStopsTheBoot(t *testing.T) {
	err := NewPanel("admin", everyStoryUser).Resources(storiesAt("drafts")).Plugins(archivePlugin{opens: true}).Check()
	if want := "halogen: the admin panel: the archive plugin: its ResourcesFunc calls OpenToAI, which only the host may"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot doesn't say %q: %v", want, err)
	}
}
